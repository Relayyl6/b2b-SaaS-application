use crate::models::{AnalyticsEvent, Event};
use crate::events_pipeline::process_event;
use actix_web::web;
use platform::streams;
use serde_json::Value;
use sqlx::PgPool;
use std::env;
use tracing::{error, info, warn};

use platform::contracts::events::event_types;

pub const EVENTS: &[&str] = &[
    event_types::ORDER_CREATED,
    "order.confirmed",
    event_types::ORDER_CANCELLED,
    event_types::ORDER_SHIPPED,
    event_types::ORDER_DELIVERED,
    "order.pending",
    "order.failed",
    "order.refunded",
    "order.processing",
    "order.deleted",
    event_types::ORDER_REVIEW_REQUESTED,
    event_types::PRODUCT_CREATED,
    event_types::PRODUCT_UPDATED,
    "product.deleted",
    event_types::PRODUCT_VIEWED,
    "product.searched",
    "product.vector_searched",
    "inventory.reserved",
    event_types::INVENTORY_UPDATED,
    "inventory.lowstock",
    "inventory.released",
    "inventory.release_command",
    "inventory.viewed",
    event_types::INVENTORY_DEPLETION_WARNING,
    "logistics.shipment_created",
    "logistics.shipment_updated",
    "logistics.shipment_cancelled",
    "payment.succeeded",
    event_types::PAYMENT_COMPLETED,
    event_types::PAYMENT_FAILED,
    "payment.refunded",
    "payment.cancelled",
    "payment.processing",
    event_types::PAYMENT_INITIATED,
    "payment.success",
    "payment.refund_command",
    "payments.refund.requested",
    event_types::CHARGEBACK_CREATED,
    event_types::USER_CREATED,
    event_types::USER_UPDATED,
    event_types::USER_DELETED,
    "user.password_reset_requested",
    event_types::GDPR_ERASURE_REQUESTED,
    event_types::SUPPLIER_CREATED,
    "supplier.status_updated",
    "supplier.updated",
    event_types::SUPPLIER_WEBHOOK_REGISTERED,
    event_types::SUPPLIER_WEBHOOK_DELIVERED,
    event_types::SUPPLIER_WEBHOOK_RETRIED,
    event_types::SUPPLIER_WEBHOOK_FAILED,
    event_types::SUPPLIER_DISPUTE_OPENED,
    event_types::SUPPLIER_DISPUTE_RESOLVED,
    event_types::NOTIFICATION_SENT,
    event_types::NOTIFICATION_DELIVERED,
    event_types::NOTIFICATION_OPENED,
    "notification.failed",
    "tenant.created",
    "tenant.updated",
    "tenant.deleted",
    "apikey.generated",
    "apikey.revoked",
    // Analytics-emitted domain events synced back to Central Event Store
    event_types::RFQ_CREATED,
    event_types::RFQ_SUBMITTED,
    event_types::RFQ_APPROVED,
    event_types::RFQ_REJECTED,
    event_types::RFQ_CANCELLED,
    event_types::RFQ_EXPIRED,
    event_types::QUOTE_SUBMITTED,
    event_types::QUOTE_ACCEPTED,
    event_types::QUOTE_REJECTED,
    event_types::TICKET_ROUTED,
    event_types::SUPPORT_TICKET_CREATED,
    event_types::AI_PO_GENERATED,
    event_types::AI_PRICING_COMPUTED,
    event_types::AI_LEAD_SCORED,
    event_types::AI_CART_ABANDONED,
    event_types::AI_CART_RECOVERED,
    event_types::CRM_WALLET_CREDIT_ISSUED,
    event_types::CRM_CAMPAIGN_COMPLETED,
    event_types::DATA_EVENTS_INGESTED,
    event_types::SECURITY_AUDIT_RECORDED,
    event_types::WEBHOOK_DELIVERY_TESTED,
];

pub async fn run_redis_consumer(
    pool: PgPool,
    redis_client: web::Data<redis::Client>,
    recommendation_service: std::sync::Arc<crate::recommendations::RecommendationService>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let consumer = env::var("CONSUMER_NAME").unwrap_or_else(|_| "analytics-worker-1".to_string());
    let embedding_semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(8));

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
            let sem = embedding_semaphore.clone();
            async move {
                let event_type = envelope.event_type.clone();
                let stream_entry_id = envelope.id.clone();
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
                        warn!(%event_type, %env_tid, %pay_tid, "Mismatched envelope and payload tenant_id — rejecting event");
                        return Ok(());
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
                        let sem = sem.clone();
                        let name = analytics_event.name.clone().unwrap_or_default();
                        let desc = analytics_event.description.clone().unwrap_or_default();
                        let cat  = analytics_event.category.clone().unwrap_or_default();
                        tokio::spawn(async move {
                            let _permit = match sem.acquire_owned().await {
                                Ok(p) => p,
                                Err(_) => return,
                            };
                            if let Err(e) = rec_service.sync_product_embedding(tenant_id, product_id, &name, &desc, &cat).await {
                                tracing::warn!(error = %e, product_id = %product_id, tenant_id = %tenant_id, "Failed to sync product embedding");
                            }
                        });
                    }
                }

                let mut event = match Event::new(analytics_event) {
                    Ok(ev) => ev,
                    Err(err) => {
                        warn!("Failed converting to Event: {}", err);
                        return Ok(());
                    }
                };
                // Deterministic UUIDv5 from Redis stream entry ID so redeliveries deduplicate cleanly
                event.id = Some(uuid::Uuid::new_v5(
                    &uuid::Uuid::NAMESPACE_OID,
                    format!("{}:{}", envelope.stream, stream_entry_id).as_bytes(),
                ));

                let (db_res, redis_res, advanced_res) = process_event(&pool, &redis_client, &event).await;

                if let Err(e) = &redis_res {
                    error!(error = %e, event_type = %event_type, "Redis counter update failed");
                }
                if let Err(e) = db_res {
                    error!(error = %e, event_type = %event_type, "DB insertion failed — leaving message unacked for retry");
                    return Err(Box::new(e) as Box<dyn std::error::Error + Send + Sync>);
                }
                if let Err(e) = advanced_res {
                    error!(error = %e, event_type = %event_type, "Advanced analytics ingestion failed — leaving message unacked for retry");
                    return Err(Box::new(e) as Box<dyn std::error::Error + Send + Sync>);
                }

                Ok(())
            }
        },
    )
    .await?;

    Ok(())
}