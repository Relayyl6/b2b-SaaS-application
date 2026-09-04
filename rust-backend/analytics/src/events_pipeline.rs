// events_pipeline.rs — shared by both consumers so they can never diverge again
use crate::models::Event;
use actix_web::web;
use redis::AsyncCommands;
use serde_json::Value;
use sqlx::PgPool;
use tracing::error;
use uuid::Uuid;

/// Inserts the event if we haven't seen this source_event_id before.
/// Returns true if this was a NEW insert (i.e. downstream side effects like
/// Redis counters and advanced analytics should run), false if it was a
/// duplicate delivery and those side effects must be skipped to avoid
/// double-counting.
pub async fn insert_event(pool: &PgPool, event: &Event) -> Result<bool, sqlx::Error> {
    let source_event_id = event.id.unwrap_or_else(|| {
        error!("event {} arrived with no id — generating one, dedup will not work for this message", event.event_type);
        Uuid::new_v4()
    });

    let id_key = match event.event_type.as_str() {
        t if t.starts_with("order.") => "order_id",
        t if t.starts_with("product.") => "product_id",
        t if t.starts_with("user.") => "user_id",
        t if t.starts_with("logistics.") => "shipment_id",
        t if t.starts_with("inventory.") => "supplier_id",
        t if t.starts_with("payment.") => "payment_id",
        t if t.starts_with("supplier.") => "supplier_id",
        t if t.starts_with("notification.") => "notification_id",
        _ => "tenant_id",
    };

    let id = event
        .data
        .get(id_key)
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4);

    let timestamp = event.event_timestamp.unwrap_or_else(chrono::Utc::now);

    let tenant_id: Option<Uuid> = event.tenant_id.or_else(|| {
        event
            .data
            .get("tenant_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
    });

    let result = sqlx::query(
        r#"
        INSERT INTO analytics.events (id, event_type, event_timestamp, data, tenant_id, source_event_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (source_event_id) DO NOTHING
        "#,
    )
    .bind(id)
    .bind(&event.event_type)
    .bind(timestamp)
    .bind(&event.data)
    .bind(tenant_id)
    .bind(source_event_id)
    .execute(pool)
    .await?;

    // rows_affected() == 0 means ON CONFLICT DO NOTHING fired — a duplicate.
    Ok(result.rows_affected() > 0)
}

pub async fn update_redis(
    event_data: &Value,
    redis_client: &web::Data<redis::Client>,
) -> redis::RedisResult<i64> {
    let mut redis_conn = redis_client.get_multiplexed_async_connection().await?;
    let result = match event_data.get("event_type").and_then(|v| v.as_str()) {
        Some("product.viewed") => {
            if let Some(product_id) = event_data.get("product_id").and_then(|v| v.as_str()) {
                let key = format!("product_view_count:{}", product_id);
                redis_conn.incr(key, 1).await?
            } else {
                0
            }
        }
        // Fixed: these were keyed per-entity-id, so they could only ever go
        // from 0 to 1 once and never actually accumulated a count.
        Some("order.created") => {
            redis_conn.incr("orders_placed_count:total", 1).await?
        }
        Some("user.created") => {
            redis_conn.incr("users_created_count:total", 1).await?
        }
        _ => 0,
    };
    Ok(result)
}

pub async fn process_advanced_analytics(pool: &PgPool, event: &Event) -> Result<(), sqlx::Error> {
    let tenant_id = event.tenant_id.unwrap_or_else(Uuid::nil);

    match event.event_type.as_str() {
        "logistics.shipment_cancelled" => {
            let shipment_id = event.data.get("shipment_id").and_then(|v| v.as_str()).unwrap_or("unknown");
            let reason = event.data.get("reason").and_then(|v| v.as_str()).unwrap_or("unknown");
            sqlx::query(
                r#"
                INSERT INTO analytics.shipment_sla_breaches (shipment_id, tenant_id, breach_reason, recorded_at)
                VALUES ($1, $2, $3, NOW())
                ON CONFLICT (shipment_id) DO NOTHING
                "#,
            )
            .bind(shipment_id).bind(tenant_id).bind(reason)
            .execute(pool).await?;
        }
        "inventory.lowstock" => {
            let _ = sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.inventory_daily")
                .execute(pool).await;
        }
        "inventory.viewed" | "product.viewed" => {
            let _ = sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.product_views_daily")
                .execute(pool).await;
        }
        "user.updated" | "user.deleted" | "user.created" => {
            let user_id = event.data.get("user_id").and_then(|v| v.as_str()).unwrap_or("unknown");
            sqlx::query(
                r#"
                INSERT INTO analytics.user_ml_features (user_id, tenant_id, last_active, interaction_count, churn_risk_score)
                VALUES ($1, $2, NOW(), 1, CASE WHEN $3 = 'user.deleted' THEN 1.0 ELSE 0.1 END)
                ON CONFLICT (user_id) DO UPDATE
                SET last_active = NOW(),
                    interaction_count = analytics.user_ml_features.interaction_count + 1,
                    churn_risk_score = CASE WHEN $3 = 'user.deleted' THEN 1.0 ELSE analytics.user_ml_features.churn_risk_score END
                "#,
            )
            .bind(user_id).bind(tenant_id).bind(&event.event_type)
            .execute(pool).await?;
        }
        "payments.refund.requested" | "payment.refund_command" | "payment.refunded" => {
            let payment_id = event.data.get("payment_id").or_else(|| event.data.get("id")).and_then(|v| v.as_str()).unwrap_or("unknown");
            sqlx::query(
                r#"
                INSERT INTO analytics.refund_metrics (payment_id, tenant_id, requested_at, status)
                VALUES ($1, $2, NOW(), 'requested')
                ON CONFLICT (payment_id) DO NOTHING
                "#,
            )
            .bind(payment_id).bind(tenant_id)
            .execute(pool).await?;
            let _ = sqlx::query("REFRESH MATERIALIZED VIEW CONCURRENTLY analytics.payments_daily")
                .execute(pool).await;
        }
        _ => {}
    }
    Ok(())
}

/// Runs insert -> (redis counters + advanced analytics only if newly inserted).
/// Both consumers should call this, and only this, so they can never drift.
pub async fn process_event(
    pool: &PgPool,
    redis_client: &web::Data<redis::Client>,
    event: &Event,
) -> (Result<bool, sqlx::Error>, redis::RedisResult<i64>, Result<(), sqlx::Error>) {
    let db_res = insert_event(pool, event).await;

    let is_new = matches!(db_res, Ok(true));

    let redis_res = if is_new {
        update_redis(&event.data, redis_client).await
    } else {
        Ok(0)
    };

    let advanced_res = if is_new {
        process_advanced_analytics(pool, event).await
    } else {
        Ok(())
    };

    (db_res, redis_res, advanced_res)
}