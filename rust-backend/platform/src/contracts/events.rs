//! Central Event Store & Cross-Service Event Contracts.
//!
//! All domain events emitted by `analytics` or any other microservice follow
//! `CentralEvent` and are synced via the transactional outbox to:
//! 1. Tenant-isolated Redis Stream: `tenant:{tenant_id}:stream:{domain}`
//! 2. Domain Redis Stream: `stream:{domain}`
//! 3. Central Events Stream: `stream:central_events` (ingested into `analytics.events`)
//!
//! Any microservice can subscribe in real time via `platform::streams::consume_json`
//! or query/replay historical tenant-scoped events via the Central Event Store API
//! (`GET /api/v1/events/store`).

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Unified Redis Stream name where EVERY platform event is mirrored for central
/// indexing, replay, and cross-service fan-out.
pub const CENTRAL_EVENTS_STREAM: &str = "stream:central_events";

/// Canonical event type constants referenced across all microservices.
pub mod event_types {
    // Orders & Fulfillment
    pub const ORDER_CREATED: &str = "order.created";
    pub const ORDER_PENDING: &str = "order.pending";
    pub const ORDER_CONFIRMED: &str = "order.confirmed";
    pub const ORDER_PROCESSING: &str = "order.processing";
    pub const ORDER_UPDATED: &str = "order.updated";
    pub const ORDER_SHIPPED: &str = "order.shipped";
    pub const ORDER_DELIVERED: &str = "order.delivered";
    pub const ORDER_CANCELLED: &str = "order.cancelled";
    pub const ORDER_FAILED: &str = "order.failed";
    pub const ORDER_REFUNDED: &str = "order.refunded";
    pub const ORDER_REVIEW_REQUESTED: &str = "order.review_requested";

    // Payments & Billing
    pub const PAYMENT_INITIATED: &str = "payment.initiated";
    pub const PAYMENT_COMPLETED: &str = "payment.completed";
    pub const PAYMENT_FAILED: &str = "payment.failed";
    pub const CHARGEBACK_CREATED: &str = "chargeback.created";

    // Inventory & Catalog
    pub const PRODUCT_CREATED: &str = "product.created";
    pub const PRODUCT_UPDATED: &str = "product.updated";
    pub const PRODUCT_VIEWED: &str = "product.viewed";
    pub const CATEGORY_CREATED: &str = "category.created";
    pub const CATEGORY_UPDATED: &str = "category.updated";
    pub const INVENTORY_UPDATED: &str = "inventory.updated";
    pub const INVENTORY_DEPLETION_WARNING: &str = "inventory.depletion_warning";

    // Users, Customers, Tenants & Compliance / GDPR
    pub const USER_CREATED: &str = "user.created";
    pub const USER_UPDATED: &str = "user.updated";
    pub const USER_DELETED: &str = "user.deleted";
    pub const CUSTOMER_CREATED: &str = "customer.created";
    pub const CUSTOMER_UPDATED: &str = "customer.updated";
    pub const TENANT_AGENT_UPDATED: &str = "tenant.agent_updated";
    pub const GDPR_ERASURE_REQUESTED: &str = "gdpr.erasure_requested";

    // Suppliers & Dropshipping
    pub const SUPPLIER_CREATED: &str = "supplier.created";
    pub const SUPPLIER_WEBHOOK_REGISTERED: &str = "supplier.webhook.registered";
    pub const SUPPLIER_WEBHOOK_DELIVERED: &str = "supplier.webhook.delivered";
    pub const SUPPLIER_WEBHOOK_RETRIED: &str = "supplier.webhook.retried";
    pub const SUPPLIER_WEBHOOK_FAILED: &str = "supplier.webhook.failed";
    pub const SUPPLIER_DISPUTE_OPENED: &str = "supplier.dispute.opened";
    pub const SUPPLIER_DISPUTE_RESOLVED: &str = "supplier.dispute.resolved";

    // B2B Commerce & RFQ Lifecycle (emitted by analytics/commerce)
    pub const RFQ_CREATED: &str = "rfq.created";
    pub const RFQ_SUBMITTED: &str = "rfq.submitted";
    pub const RFQ_APPROVED: &str = "rfq.approved";
    pub const RFQ_REJECTED: &str = "rfq.rejected";
    pub const RFQ_CANCELLED: &str = "rfq.cancelled";
    pub const RFQ_EXPIRED: &str = "rfq.expired";
    pub const QUOTE_SUBMITTED: &str = "quote.submitted";
    pub const QUOTE_ACCEPTED: &str = "quote.accepted";
    pub const QUOTE_REJECTED: &str = "quote.rejected";

    // AI, Support & Procurement (emitted by analytics/ai)
    pub const TICKET_ROUTED: &str = "ticket.routed";
    pub const SUPPORT_TICKET_CREATED: &str = "support.ticket_created";
    pub const AI_PO_GENERATED: &str = "ai.po_generated";
    pub const AI_PRICING_COMPUTED: &str = "ai.pricing_computed";
    pub const AI_LEAD_SCORED: &str = "ai.lead_scored";
    pub const AI_CART_ABANDONED: &str = "ai.cart_abandoned";
    pub const AI_CART_RECOVERED: &str = "ai.cart_recovered";

    // CRM & Growth (emitted by analytics/crm & analytics/growth)
    pub const CRM_WALLET_CREDIT_ISSUED: &str = "crm.wallet_credit_issued";
    pub const CRM_CAMPAIGN_COMPLETED: &str = "crm.campaign_completed";
    pub const DATA_EVENTS_INGESTED: &str = "data.events_ingested";
    pub const DATA_PAYLOAD_TOKENIZED: &str = "data.payload_tokenized";

    // Security & Audit
    pub const SECURITY_AUDIT_RECORDED: &str = "security.audit_recorded";
    pub const WEBHOOK_DELIVERY_TESTED: &str = "webhook.delivery_tested";

    // Notifications
    pub const NOTIFICATION_SENT: &str = "notification.sent";
    pub const NOTIFICATION_DELIVERED: &str = "notification.delivered";
    pub const NOTIFICATION_OPENED: &str = "notification.opened";
}

/// Standardized event envelope persisted in the Central Event Store (`analytics.events`)
/// and fanned out over Redis Streams (`stream:central_events` & domain streams).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CentralEvent {
    pub event_id: Uuid,
    pub tenant_id: Uuid,
    pub event_type: String,
    pub source_service: String,
    #[serde(default = "default_schema_version")]
    pub schema_version: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    pub occurred_at: DateTime<Utc>,
    pub data: Value,
}

fn default_schema_version() -> u16 {
    1
}

impl CentralEvent {
    pub fn new(
        tenant_id: Uuid,
        event_type: impl Into<String>,
        source_service: impl Into<String>,
        data: Value,
    ) -> Result<Self, &'static str> {
        if tenant_id.is_nil() {
            return Err("CentralEvent requires a non-nil tenant_id");
        }
        let et = event_type.into();
        if et.trim().is_empty() {
            return Err("CentralEvent requires a non-empty event_type");
        }
        Ok(Self {
            event_id: Uuid::new_v4(),
            tenant_id,
            event_type: et,
            source_service: source_service.into(),
            schema_version: 1,
            correlation_id: None,
            occurred_at: Utc::now(),
            data,
        })
    }

    pub fn with_correlation_id(mut self, correlation_id: Uuid) -> Self {
        if !correlation_id.is_nil() {
            self.correlation_id = Some(correlation_id);
        }
        self
    }

    /// Converts to the flat JSON payload expected by `platform::streams::StreamPublisher`
    /// (top-level `tenant_id`, `id`, `event_type`, `source_service`, `occurred_at`, `data`).
    pub fn to_stream_payload(&self) -> Value {
        let mut obj = match &self.data {
            Value::Object(map) => map.clone(),
            other => {
                let mut m = serde_json::Map::new();
                m.insert("value".to_string(), other.clone());
                m
            }
        };
        obj.insert("id".to_string(), Value::String(self.event_id.to_string()));
        obj.insert("event_id".to_string(), Value::String(self.event_id.to_string()));
        obj.insert("tenant_id".to_string(), Value::String(self.tenant_id.to_string()));
        obj.insert("event_type".to_string(), Value::String(self.event_type.clone()));
        obj.insert("source_service".to_string(), Value::String(self.source_service.clone()));
        obj.insert("schema_version".to_string(), Value::Number(self.schema_version.into()));
        obj.insert("occurred_at".to_string(), Value::String(self.occurred_at.to_rfc3339()));
        if let Some(cid) = self.correlation_id {
            obj.insert("correlation_id".to_string(), Value::String(cid.to_string()));
        }
        Value::Object(obj)
    }
}

/// Query parameters for reading from the Central Event Store API (`GET /api/v1/events/store`).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CentralEventQuery {
    pub event_type: Option<String>,
    pub source_service: Option<String>,
    pub since: Option<DateTime<Utc>>,
    pub until: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

/// Paginated response returned by the Central Event Store API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CentralEventStorePage {
    pub tenant_id: Uuid,
    pub events: Vec<CentralEvent>,
    pub count: usize,
    pub limit: i64,
    pub offset: i64,
}

/// Typed cross-service payload: inventory depletion warning (`inventory.depletion_warning`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InventoryDepletionWarningPayload {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub days_to_zero: f64,
    pub current_stock: i64,
    pub daily_depletion_rate: f64,
}

/// Typed cross-service payload: order review requested (`order.review_requested`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderReviewRequestedPayload {
    pub tenant_id: Uuid,
    pub order_id: Uuid,
    pub user_id: Option<Uuid>,
    pub supplier_id: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
}

/// Typed cross-service payload: RFQ lifecycle event (`rfq.*`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfqLifecyclePayload {
    pub tenant_id: Uuid,
    pub rfq_id: Uuid,
    pub rfq_number: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous_status: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Typed cross-service payload: support ticket routed (`ticket.routed`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportTicketRoutedPayload {
    pub tenant_id: Uuid,
    pub ticket_id: Uuid,
    pub category: String,
    pub priority: String,
    pub assigned_team: String,
    pub assigned_agent: Option<String>,
    pub timestamp: DateTime<Utc>,
}

/// Typed cross-service payload: autonomous PO generated (`ai.po_generated`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcurementPoGeneratedPayload {
    pub tenant_id: Uuid,
    pub po_id: Uuid,
    pub product_id: Uuid,
    pub suggested_quantity: i32,
    pub status: String,
    pub timestamp: DateTime<Utc>,
}

/// Atomically enqueues a `CentralEvent` into the service's transactional `outbox` table.
/// The outbox worker publishes it to both the domain Redis Stream and `stream:central_events`.
pub async fn enqueue_central_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event: &CentralEvent,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if event.tenant_id.is_nil() {
        return Err("Refusing to enqueue CentralEvent with nil tenant_id".into());
    }
    let payload = event.to_stream_payload();
    crate::streams::insert_outbox_event(tx, &event.event_type, payload).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_central_event_rejects_nil_tenant() {
        let res = CentralEvent::new(
            Uuid::nil(),
            event_types::ORDER_CREATED,
            "order-service",
            serde_json::json!({}),
        );
        assert!(res.is_err());
    }

    #[test]
    fn test_central_event_stream_payload_contains_metadata() {
        let tid = Uuid::new_v4();
        let ev = CentralEvent::new(
            tid,
            event_types::RFQ_APPROVED,
            "analytics",
            serde_json::json!({ "rfq_number": "RFQ-100" }),
        )
        .unwrap();
        let payload = ev.to_stream_payload();
        assert_eq!(payload["tenant_id"].as_str(), Some(tid.to_string().as_str()));
        assert_eq!(payload["event_type"].as_str(), Some("rfq.approved"));
        assert_eq!(payload["source_service"].as_str(), Some("analytics"));
        assert_eq!(payload["rfq_number"].as_str(), Some("RFQ-100"));
        assert_eq!(payload["schema_version"].as_u64(), Some(1));
    }
}
