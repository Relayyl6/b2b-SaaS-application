use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json;
use sqlx::FromRow;
use uuid::Uuid;

use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, FromRow, ToSchema)]
pub struct Order {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub user_id: Uuid,
    pub supplier_id: Uuid,
    pub items: serde_json::Value,
    pub qty: Option<i32>,
    pub status: OrderStatus,
    pub updated_at: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub order_timestamp: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    pub version: i32,
}

#[derive(Serialize, Deserialize, Debug, FromRow, ToSchema)]
pub struct OrderAuditLog {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub order_id: Uuid,
    pub previous_status: Option<String>,
    pub new_status: String,
    pub changed_at: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
}

// items is basically the name of whatever you ordered
#[derive(Serialize, Deserialize, ToSchema)]
pub struct CreateOrderRequest {
    pub user_id: Uuid,
    pub supplier_id: Uuid,
    pub product_id: Uuid,
    pub qty: i32,
    pub status: Option<OrderStatus>,
    pub items: serde_json::Value,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct UpdateOrderStatus {
    #[allow(dead_code)] // deserialized from request body; reserved for validation/future use
    pub id: Uuid,
    pub product_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub new_status: Option<OrderStatus>,
    pub expires_at: Option<DateTime<Utc>>,
    pub order_timestamp: Option<DateTime<Utc>>,
    pub expected_version: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq, Eq, ToSchema)]
#[sqlx(type_name = "order_status", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum OrderStatus {
    Pending,
    PendingInventory,
    RequiresManualReview,
    Processing,
    Confirmed,
    Shipped,
    Delivered,
    Cancelled,
    Failed,
    Refunded,
}

#[derive(Clone, Debug, Serialize, Deserialize, Default, ToSchema)]
#[serde(default)]
pub struct OrderEvent {
    pub tenant_id: Option<Uuid>,
    pub event_type: String,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub name: Option<String>,
    pub description: Option<String>,
    pub price: Option<f64>,
    pub category: Option<String>,
    pub low_stock_threshold: Option<i32>,
    pub unit: Option<String>,
    pub quantity_change: Option<i32>,
    pub available: Option<bool>,
    // Order-related
    pub order_id: Option<Uuid>,
    pub quantity: Option<i32>,
    pub reservation_id: Option<Uuid>,
    pub timestamp: DateTime<Utc>,
    pub order_timestamp: Option<DateTime<Utc>>,
    pub expires_at: DateTime<Utc>,
    pub user_id: Option<Uuid>,
    pub status: Option<OrderStatus>,

    // Command routing fields
    pub notification_channel: Option<String>,
    pub refund_amount: Option<f64>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_status_serialization() {
        assert_eq!(
            serde_json::to_string(&OrderStatus::Pending).unwrap(),
            "\"pending\""
        );
        assert_eq!(
            serde_json::to_string(&OrderStatus::Confirmed).unwrap(),
            "\"confirmed\""
        );

        let status: OrderStatus = serde_json::from_str("\"shipped\"").unwrap();
        assert_eq!(status, OrderStatus::Shipped);
    }
}

#[derive(Serialize, Deserialize, Debug, FromRow, ToSchema)]
pub struct Cart {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub customer_id: Option<Uuid>,
    pub total_amount: f64,
    pub currency: String,
    pub item_count: i32,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub abandoned_at: Option<DateTime<Utc>>,
    pub recovery_attempts: i32,
    pub last_recovery_attempt: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct CreateCartRequest {
    pub customer_id: Option<Uuid>,
    pub currency: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, ToSchema)]
pub struct AddCartItemRequest {
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price: f64,
}

#[derive(Serialize, Deserialize, Debug, FromRow, ToSchema)]
pub struct CartItem {
    pub id: Uuid,
    pub cart_id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub unit_price: f64,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
