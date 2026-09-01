use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow, utoipa::ToSchema)]
pub struct Product {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub name: String,
    pub description: Option<serde_json::Value>,
    pub category: String,
    pub price: f64,
    pub unit: String,
    pub quantity: i32,
    pub available: bool,
    pub low_stock_threshold: i32,
    pub sku: Option<String>,
    pub variants: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
    #[sqlx(default)]
    pub localized_price: Option<f64>,
    #[sqlx(default)]
    pub currency: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, utoipa::ToSchema)]
pub struct ProductAsset {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub provider: String,
    pub public_id: String,
    pub url: String,
    pub secure_url: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub bytes: Option<i64>,
    pub format: Option<String>,
    pub alt_text: Option<String>,
    pub is_primary: bool,
    pub created_at: DateTime<Utc>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CreateProductRequest {
    pub product_id: Option<Uuid>,
    pub supplier_id: Uuid,
    pub name: String,
    pub description: Option<serde_json::Value>,
    pub category: String,
    pub price: f64,
    pub unit: String,
    pub quantity: Option<i32>,
    pub available: Option<bool>,
    pub low_stock_threshold: Option<i32>, // <- new
    pub sku: Option<String>,
    pub variants: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct UpdateProductRequest {
    pub product_id: Uuid,
    pub name: Option<String>,
    pub description: Option<serde_json::Value>,
    pub category: Option<String>,
    pub price: Option<f64>,
    pub unit: Option<String>,
    pub quantity: Option<i32>,
    pub available: Option<bool>,
    pub quantity_change: Option<i32>,
    pub low_stock_threshold: Option<i32>,
    pub sku: Option<String>,
    pub variants: Option<serde_json::Value>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BulkCreateRequest {
    pub products: Vec<CreateProductRequest>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RegisterProductAssetRequest {
    pub provider: Option<String>,
    pub public_id: String,
    pub url: String,
    pub secure_url: String,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub bytes: Option<i64>,
    pub format: Option<String>,
    pub alt_text: Option<String>,
    pub is_primary: Option<bool>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SignAssetUploadRequest {
    pub folder: Option<String>,
    pub public_id: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SignedUploadResponse {
    pub cloud_name: String,
    pub api_key: String,
    pub timestamp: i64,
    pub signature: String,
    pub folder: String,
    pub public_id: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(default)]
pub struct ProductEvent {
    pub tenant_id: Uuid,
    pub event_type: String,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub name: Option<String>,
    pub description: Option<serde_json::Value>,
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
    pub timestamp: Option<DateTime<Utc>>,
    pub expires_at: Option<DateTime<Utc>>,
    pub user_id: Option<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_product_event_default() {
        let event = ProductEvent::default();
        assert_eq!(event.event_type, "");
        assert_eq!(event.name, None);
        assert_eq!(event.quantity_change, None);
    }
}
