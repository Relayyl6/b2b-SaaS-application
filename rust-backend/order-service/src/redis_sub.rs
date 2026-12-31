// src/redis_sub.rs
// Consumes workflow events from Redis Streams and updates order state.

use crate::models::{OrderEvent, OrderStatus};
use crate::redis_pub::RedisPublisher;
use platform::metrics;
use platform::streams;
use serde_json::Value;
use sqlx::PgPool;
use std::env;

mod events;
use events::{
    inventory_reservation_failed_event, inventory_reserved_event, update_order_cancelled_event,
    update_order_confirmed_event, update_order_delivered_event, update_order_failed_event,
    update_order_shipped_event,
};

const EVENTS: &[&str] = &[
    "inventory.rejected",
    "inventory.reservation_expired",
    "inventory.reserved",
    "inventory.reservation_failed",
    "inventory.expired",
    "inventory.released",
    "inventory.finalized",
    "order.delivered",
    "logistics.shipment_created",
    "logistics.shipment_updated",
    "logistics.shipment_cancelled",
    "payment.success", // Added for Saga
];

#[derive(Debug, sqlx::FromRow)]
pub struct OrderSaga {
    pub id: uuid::Uuid,
    pub order_id: uuid::Uuid,
    pub payment_status: String,
    pub inventory_status: String,
    pub status: String,
}

pub async fn start_saga(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    order_id: uuid::Uuid,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    sqlx::query(
        "INSERT INTO order_sagas (order_id, payment_status, inventory_status, status) VALUES ($1, 'pending', 'pending', 'running') ON CONFLICT (order_id) DO NOTHING",
    )
    .bind(order_id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn update_saga_state(
    pool: &PgPool,
    redis_pub: &RedisPublisher,
    order_id: uuid::Uuid,
    payment_status_update: Option<&str>,
    inventory_status_update: Option<&str>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut tx = pool.begin().await?;
    let saga_opt = sqlx::query_as::<_, OrderSaga>(
        "SELECT id, order_id, payment_status, inventory_status, status FROM order_sagas WHERE order_id = $1 FOR UPDATE"
    )
    .bind(order_id)
    .fetch_optional(&mut *tx)
    .await?;

    let mut saga = match saga_opt {
        Some(s) => s,
        None => return Ok(()),
    };

    if let Some(p) = payment_status_update {
        saga.payment_status = p.to_string();
    }
    if let Some(i) = inventory_status_update {
        saga.inventory_status = i.to_string();
    }

    if saga.status == "running" {
        if saga.payment_status == "success" && saga.inventory_status == "rejected" {
            saga.status = "compensating".to_string();
            // Compensation Transaction!
            crate::db::update_order_status_db(
                pool,
                order_id,
                OrderStatus::Failed,
                None,
                None,
                None,
            )
            .await?;
            let fail_evt = OrderEvent {
                event_type: "order.failed".to_string(),
                order_id: Some(order_id),
                ..Default::default()
            };
            redis_pub.publish_async("order.failed", fail_evt.clone());
            let refund_cmd = OrderEvent {
                event_type: "payment.refund_command".to_string(),
                order_id: Some(order_id),
                ..Default::default()
            };
            redis_pub.publish_async("payment.refund_command", refund_cmd);
        } else if saga.payment_status == "success" && saga.inventory_status == "reserved" {
            saga.status = "completed".to_string();
            crate::db::update_order_status_db(
                pool,
                order_id,
                OrderStatus::Confirmed,
                None,
                None,
                None,
            )
            .await?;
            let conf_evt = OrderEvent {
                event_type: "order.confirmed".to_string(),
                order_id: Some(order_id),
                ..Default::default()
            };
            redis_pub.publish_async("order.confirmed", conf_evt);
        }
    }

    sqlx::query(
        "UPDATE order_sagas SET payment_status = $1, inventory_status = $2, status = $3, updated_at = NOW() WHERE id = $4"
    )
    .bind(&saga.payment_status)
    .bind(&saga.inventory_status)
    .bind(&saga.status)
    .bind(saga.id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

pub async fn listen_to_redis_events(
    pool: PgPool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let redis_url = env::var("REDIS_URL").map_err(|_| "REDIS_URL must be set in environment")?;
    let consumer = env::var("CONSUMER_NAME").unwrap_or_else(|_| "order-service-1".to_string());

    let redis_pub = RedisPublisher::new(&redis_url)
        .await
        .map_err(|e| format!("Failed to create RedisPublisher: {}", e))?;

    streams::consume_json::<Value, _, _>(
        &redis_url,
        "order-service",
        &consumer,
        EVENTS,
        move |envelope| {
            let pool = pool.clone();
            let redis_pub = redis_pub.clone();
            async move {
                let event_type = envelope.event_type.clone();

                let payload_tenant_id = envelope
                    .payload
                    .get("tenant_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| uuid::Uuid::parse_str(s).ok());
                let tenant_id = envelope.tenant_id.or(payload_tenant_id);

                if tenant_id.is_none() || tenant_id == Some(uuid::Uuid::nil()) {
                    tracing::warn!(%event_type, stream = %envelope.stream, "Missing tenant_id in stream event — skipping business logic");
                    metrics::inc_event("order-service", &envelope.stream, &event_type, "tenant_mismatch");
                    return Ok(());
                }

                if let (Some(env_tid), Some(pay_tid)) = (envelope.tenant_id, payload_tenant_id) {
                    if env_tid != pay_tid {
                        tracing::warn!(%event_type, ?env_tid, ?pay_tid, "Tenant ID mismatch between envelope and payload — skipping business logic");
                        metrics::inc_event("order-service", &envelope.stream, &event_type, "tenant_mismatch");
                        return Ok(());
                    }
                }

                let result = handle_event(&pool, &redis_pub, &event_type, envelope.payload).await;
                metrics::inc_event(
                    "order-service",
                    &envelope.stream,
                    &event_type,
                    if result.is_ok() { "ok" } else { "error" },
                );
                if let Err(e) = result {
                    eprintln!("order-service stream handler failed for {event_type}: {e:?}");
                    return Err(e);
                }
                Ok(())
            }
        },
    )
    .await
}

async fn handle_event(
    pool: &PgPool,
    redis_pub: &RedisPublisher,
    event_type: &str,
    payload: Value,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if event_type.starts_with("logistics.") {
        return handle_logistics_event(pool, redis_pub, event_type, payload).await;
    }

    let event: OrderEvent = match serde_json::from_value(payload) {
        Ok(event) => event,
        Err(_) => return Ok(()),
    };

    match event_type {
        "payment.failed" => update_order_failed_event(pool, redis_pub, event).await,
        "payment.success" => {
            if let Some(order_id) = event.order_id {
                update_saga_state(pool, redis_pub, order_id, Some("success"), None).await?;
            }
            Ok(())
        }
        "inventory.rejected" => {
            if let Some(order_id) = event.order_id {
                update_saga_state(pool, redis_pub, order_id, None, Some("rejected")).await?;
            }
            Ok(())
        }
        "inventory.reservation_expired" | "inventory.expired" | "inventory.released" => {
            update_order_cancelled_event(pool, redis_pub, event).await
        }
        "inventory.reserved" => inventory_reserved_event(pool, redis_pub, event).await,
        "inventory.reservation_failed" => {
            inventory_reservation_failed_event(pool, redis_pub, event).await
        }
        "inventory.finalized" => update_order_shipped_event(pool, redis_pub, event).await,
        "order.delivered" => update_order_delivered_event(pool, redis_pub, event).await,
        _ => Ok(()),
    }
}

async fn handle_logistics_event(
    pool: &PgPool,
    redis_pub: &RedisPublisher,
    event_type: &str,
    value: Value,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let order_id = value
        .get("order_id")
        .and_then(|v| v.as_str())
        .and_then(|v| uuid::Uuid::parse_str(v).ok());

    let Some(order_id) = order_id else {
        return Ok(());
    };

    let status = match event_type {
        "logistics.shipment_created" => Some(OrderStatus::Confirmed), // Optional mapping
        "logistics.shipment_cancelled" => Some(OrderStatus::Cancelled),
        "logistics.shipment_updated" => match value.get("status").and_then(|v| v.as_str()) {
            Some("intransit") => Some(OrderStatus::Shipped),
            Some("delivered") => Some(OrderStatus::Delivered),
            Some("cancelled") => Some(OrderStatus::Cancelled),
            _ => None,
        },
        _ => None,
    };

    if let Some(status) = status {
        if let Ok(order) =
            crate::db::update_order_status_db(pool, order_id, status.clone(), None, None, None)
                .await
        {
            // Replicate side effects
            if status == OrderStatus::Cancelled {
                let cancel_event = OrderEvent {
                    event_type: "order.cancelled".to_string(),
                    product_id: order.product_id,
                    supplier_id: order.supplier_id,
                    order_id: Some(order.id),
                    quantity: order.qty,
                    user_id: Some(order.user_id),
                    timestamp: order.order_timestamp,
                    ..Default::default()
                };
                redis_pub.publish_async("order.cancelled", cancel_event);
            } else if status == OrderStatus::Shipped {
                let shipped_event = OrderEvent {
                    event_type: "order.shipped".to_string(),
                    product_id: order.product_id,
                    supplier_id: order.supplier_id,
                    order_id: Some(order.id),
                    quantity: order.qty,
                    user_id: Some(order.user_id),
                    timestamp: order.order_timestamp,
                    ..Default::default()
                };
                redis_pub.publish_async("order.shipped", shipped_event);
            }
        }
    }

    Ok(())
}

