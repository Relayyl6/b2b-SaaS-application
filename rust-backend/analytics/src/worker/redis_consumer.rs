use crate::models::{AnalyticsEvent, Event};
use crate::events_pipeline::process_event;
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
    recommendation_service: std::sync::Arc<crate::recommendations::RecommendationService>,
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
            let rec_service = recommendation_service.clone();
            async move {
                let event_type = envelope.event_type.clone();
                let mut analytics_event: AnalyticsEvent = match serde_json::from_value(envelope.payload) {
                    Ok(ev) => ev,
                    Err(e) => {
                        warn!("Failed parsing AnalyticsEvent ({}): {}", event_type, e);
                        return Ok(());
                    }
                };

                let envelope_tenant_id = envelope.tenant_id;
                let payload_tenant_id = analytics_event.tenant_id;

                if let (Some(env_tid), Some(pay_tid)) = (envelope_tenant_id, payload_tenant_id) {
                    if env_tid != pay_tid {
                        warn!(%event_type, %env_tid, %pay_tid, "Mismatched envelope and payload tenant_id — overriding with envelope tenant_id");
                    }
                }

                let tenant_id = envelope_tenant_id.or(payload_tenant_id);
                if tenant_id.is_none() || tenant_id == Some(uuid::Uuid::nil()) {
                    warn!(%event_type, stream = %envelope.stream, "Missing tenant_id — skipping event ingestion");
                    return Ok(());
                }
                analytics_event.tenant_id = tenant_id;

                if event_type == "product.created" || event_type == "product.updated" {
                    if let (Some(product_id), Some(tenant_id)) = (analytics_event.product_id, analytics_event.tenant_id) {
                        let rec_service = rec_service.clone();
                        let name = analytics_event.name.clone().unwrap_or_default();
                        let desc = analytics_event.description.clone().unwrap_or_default();
                        let cat  = analytics_event.category.clone().unwrap_or_default();
                        tokio::spawn(async move {
                            if let Err(e) = rec_service.sync_product_embedding(tenant_id, product_id, &name, &desc, &cat).await {
                                tracing::warn!(error = %e, product_id = %product_id, "Failed to sync product embedding");
                            }
                        });
                    }
                }

                let event = match Event::new(analytics_event) {
                    Ok(ev) => ev,
                    Err(err) => {
                        warn!("Failed converting to Event: {}", err);
                        return Ok(());
                    }
                };

                let (db_res, redis_res, advanced_res) = process_event(&pool, &redis_client, &event).await;

                if let Err(e) = db_res { error!("DB insertion failed: {}", e); }
                if let Err(e) = redis_res { error!("Redis update failed: {}", e); }
                if let Err(e) = advanced_res { error!("Advanced analytics ingestion failed: {}", e); }

                Ok(())
            }
        },
    )
    .await?;

    Ok(())
}