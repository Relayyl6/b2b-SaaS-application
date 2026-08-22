use crate::models::{AnalyticsEvent, Event};
use actix_web::web;
use platform::streams;
use serde_json::Value;
use sqlx::PgPool;
use std::env;
use tracing::{error, info, warn};

pub const EVENTS: &[&str] = &[
    "order.created",
    "order.confirmed",
    "order.cancelled",
    "order.shipped",
    "order.delivered",
    "order.pending",
    "order.failed",
    "order.refunded",
    "order.processing",
    "order.deleted",
    "order.review_requested",
    "product.created",
    "product.updated",
    "product.deleted",
    "product.viewed",
    "product.searched",
    "product.vector_searched",
    "inventory.reserved",
    "inventory.updated",
    "inventory.lowstock",
    "inventory.released",
    "inventory.release_command",
    "inventory.viewed",
    "logistics.shipment_created",
    "logistics.shipment_updated",
    "logistics.shipment_cancelled",
    "payment.succeeded",
    "payment.failed",
    "payment.refunded",
    "payment.cancelled",
    "payment.processing",
    "payment.initiated",
    "payment.success",
    "payment.refund_command",
    "payments.refund.requested",
    "user.created",
    "user.updated",
    "user.deleted",
    "user.password_reset_requested",
    "supplier.created",
    "supplier.status_updated",
    "supplier.updated",
    "notification.sent",
    "notification.failed",
    "tenant.created",
    "tenant.updated",
    "tenant.deleted",
    "apikey.generated",
    "apikey.revoked",
];

pub async fn run_redis_consumer(
    pool: PgPool,
    redis_client: web::Data<redis::Client>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let redis_url = env::var("REDIS_URL").map_err(|_| "REDIS_URL must be set in environment")?;
    let consumer = env::var("CONSUMER_NAME").unwrap_or_else(|_| "analytics-worker-1".to_string());

    info!("Starting analytics Redis stream consumer: {}", consumer);

    streams::consume_json::<Value, _, _>(
        &redis_url,
        "analytics",
        &consumer,
        EVENTS,
        move |envelope| {
            let pool = pool.clone();
            let redis_client = redis_client.clone();
            async move {
                let event_type = envelope.event_type.clone();
                let mut analytics_event: AnalyticsEvent = match serde_json::from_value(envelope.payload)
                {
                    Ok(ev) => ev,
                    Err(e) => {
                        warn!("Failed parsing AnalyticsEvent ({}): {}", event_type, e);
                        return Ok(());
                    }
                };

                let envelope_tenant_id = envelope.tenant_id;
                let payload_tenant_id = analytics_event.tenant_id;

                // Safety check: Assert envelope.tenant_id matches payload.tenant_id if both are present
                if let (Some(env_tid), Some(pay_tid)) = (envelope_tenant_id, payload_tenant_id) {
                    if env_tid != pay_tid {
                        warn!(%event_type, %env_tid, %pay_tid, "Mismatched envelope and payload tenant_id — overriding with envelope tenant_id");
                    }
                }

                let tenant_id = envelope_tenant_id.or(payload_tenant_id);
                if tenant_id.is_none() || tenant_id == Some(uuid::Uuid::nil()) {
                    warn!(%event_type, stream = %envelope.stream, "Missing tenant_id in analytics stream event — skipping event ingestion");
                    return Ok(());
                }

                analytics_event.tenant_id = tenant_id;

                let event = match Event::new(analytics_event) {
                    Ok(ev) => ev,
                    Err(err) => {
                        warn!("Failed converting to Event: {}", err);
                        return Ok(());
                    }
                };

                let db_res = insert_event(&pool, &event).await;
                let redis_res = update_redis(&event.data, &redis_client).await;
                let advanced_res = process_advanced_analytics(&pool, &event).await;

                if let Err(e) = db_res {
                    error!("DB insertion failed: {}", e);
                }
                if let Err(e) = redis_res {
                    error!("Redis update failed: {}", e);
                }
                if let Err(e) = advanced_res {
                    error!("Advanced analytics ingestion failed: {}", e);
                }

                Ok(())
            }
        },
    )
    .await?;

    Ok(())
}

async fn insert_event(pool: &PgPool, event: &Event) -> Result<(), sqlx::Error> {
    let id_key = match &event.event_type {
        t if t.starts_with("order.") => "order_id",
        t if t.starts_with("product.") => "product_id",
        t if t.starts_with("user.") => "user_id",
        t if t.starts_with("logistics.") => "shipment_id",
        t if t.starts_with("inventory.") => "supplier_id",
        t if t.starts_with("payment.") => "payment_id",
        t if t.starts_with("supplier.") => "supplier_id",
        t if t.starts_with("notification.") => "notification_id",
        _ => "random",
    };

    let id = match event.data.get(id_key).and_then(|v| v.as_str()) {
        Some(s) => uuid::Uuid::parse_str(s).unwrap_or_else(|_| uuid::Uuid::new_v4()),
        None => uuid::Uuid::new_v4(),
    };

    let timestamp: chrono::DateTime<chrono::Utc> = event
        .data
        .get("timestamp")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| chrono::Utc::now());

    let tenant_id: Option<uuid::Uuid> = event.tenant_id.or_else(|| {
        event
            .data
            .get("tenant_id")
            .and_then(|v| v.as_str())
            .and_then(|s| uuid::Uuid::parse_str(s).ok())
    });

    sqlx::query(
        r#"
            INSERT INTO analytics.events (id, event_type, event_timestamp, data, tenant_id)
            VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(id)
    .bind(&event.event_type)
    .bind(timestamp)
    .bind(&event.data)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

async fn update_redis(
    event_data: &Value,
    redis_client: &web::Data<redis::Client>,
) -> redis::RedisResult<i64> {
    let mut redis_conn = match redis_client.get_multiplexed_async_connection().await {
        Ok(c) => c,
        Err(_) => return Ok(0),
    };
    use redis::AsyncCommands;
    let result = match event_data.get("event_type").and_then(|v| v.as_str()) {
        Some("product.viewed") => {
            if let Some(product_id) = event_data.get("product_id").and_then(|v| v.as_str()) {
                let key = format!("product_view_count:{}", product_id);
                redis_conn.incr(key, 1).await?
            } else {
                0
            }
        }
        Some("order.created") => {
            if let Some(order_id) = event_data.get("order_id").and_then(|w| w.as_str()) {
                let key = format!("orders_placed_count:{}", order_id);
                redis_conn.incr(key, 1).await?
            } else {
                0
            }
        }
        Some("user.created") => {
            if let Some(user_id) = event_data.get("user_id").and_then(|w| w.as_str()) {
                let key = format!("users_created_count:{}", user_id);
                redis_conn.incr(key, 1).await?
            } else {
                0
            }
        }
        _ => 0,
    };
    Ok(result)
}

async fn process_advanced_analytics(pool: &PgPool, event: &Event) -> Result<(), sqlx::Error> {
    let tenant_id = event.tenant_id.unwrap_or_else(|| uuid::Uuid::nil());

    match event.event_type.as_str() {
        "logistics.shipment_cancelled" => {
            let shipment_id = event
                .data
                .get("shipment_id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            let reason = event
                .data
                .get("reason")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");

            sqlx::query(
                r#"
                INSERT INTO analytics.shipment_sla_breaches (shipment_id, tenant_id, breach_reason, recorded_at)
                VALUES ($1, $2, $3, NOW())
                ON CONFLICT (shipment_id) DO NOTHING
                "#
            )
            .bind(shipment_id)
            .bind(tenant_id)
            .bind(reason)
            .execute(pool).await?;
        }
        "inventory.lowstock" => {
            let _ = sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.inventory_daily")
                .execute(pool)
                .await;
        }
        "inventory.viewed" | "product.viewed" => {
            let _ =
                sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.product_views_daily")
                    .execute(pool)
                    .await;
        }
        "user.updated" | "user.deleted" | "user.created" => {
            let user_id = event
                .data
                .get("user_id")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");

            sqlx::query(
                r#"
                INSERT INTO analytics.user_ml_features (user_id, tenant_id, last_active, interaction_count, churn_risk_score)
                VALUES ($1, $2, NOW(), 1, CASE WHEN $3 = 'user.deleted' THEN 1.0 ELSE 0.1 END)
                ON CONFLICT (user_id) DO UPDATE 
                SET last_active = NOW(),
                    interaction_count = analytics.user_ml_features.interaction_count + 1,
                    churn_risk_score = CASE WHEN $3 = 'user.deleted' THEN 1.0 ELSE analytics.user_ml_features.churn_risk_score END
                "#
            )
            .bind(user_id)
            .bind(tenant_id)
            .bind(&event.event_type)
            .execute(pool).await?;
        }
        "payments.refund.requested" | "payment.refund_command" | "payment.refunded" => {
            let payment_id = event
                .data
                .get("payment_id")
                .or_else(|| event.data.get("id"))
                .and_then(|v| v.as_str())
                .unwrap_or("unknown");
            sqlx::query(
                r#"
                INSERT INTO analytics.refund_metrics (payment_id, tenant_id, requested_at, status)
                VALUES ($1, $2, NOW(), 'requested')
                ON CONFLICT (payment_id) DO NOTHING
                "#,
            )
            .bind(payment_id)
            .bind(tenant_id)
            .execute(pool)
            .await?;

            let _ = sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.payments_daily")
                .execute(pool)
                .await;
        }
        _ => {}
    }

    Ok(())
}
