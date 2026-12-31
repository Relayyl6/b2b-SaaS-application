//! Shared Cross-Service Read DTOs exposed by `analytics` for consumption by
//! `order-service`, `product-catalog`, `inventory-management`, `payments`,
//! `notifications`, `supplier-management`, and `api-gateway`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

/// Shared summary of a dynamic pricing recommendation (`POST /api/v1/ai/pricing`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DynamicPriceQuoteDto {
    pub recommendation_id: Uuid,
    pub product_id: Uuid,
    pub recommended_price: String,
    pub confidence: f64,
    pub margin_impact: f64,
    pub model_version: String,
}

/// Shared summary of a scored B2B sales lead (`POST /api/v1/ai/sales/score-lead`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeadScoreSummaryDto {
    pub tenant_id: Uuid,
    pub company_domain: String,
    pub score: f64,
    pub conversion_probability: f64,
    pub recommendation: String,
    pub scored_at: DateTime<Utc>,
}

/// Shared summary of an RFQ (`GET /api/v1/commerce/rfqs/{id}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RfqSummaryDto {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub rfq_number: String,
    pub title: String,
    pub status: String,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Shared summary of buyer credit terms (`GET /api/v1/commerce/credit-terms/{buyer_id}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreditTermsSummaryDto {
    pub tenant_id: Uuid,
    pub buyer_id: String,
    pub credit_limit: f64,
    pub net_days: i32,
    pub status: String,
}

/// Shared summary of a prepaid CRM wallet (`GET /api/v1/crm/wallets/{id}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalletBalanceDto {
    pub id: String,
    pub tenant_id: Uuid,
    pub balance: f64,
    pub currency: String,
}

/// Shared product recommendation item (`GET /recommendations/feed`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationItemDto {
    pub product_id: Uuid,
    pub category_id: Uuid,
    pub score: f64,
    pub reason: String,
    pub rank: i32,
    #[serde(default)]
    pub metadata: Value,
}

/// Shared customer segment assignment (`ai_customer_segments`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomerSegmentDto {
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub cluster_id: i32,
    pub cluster_name: String,
}
