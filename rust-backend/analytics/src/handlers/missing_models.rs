use sqlx::FromRow;
use rust_decimal::Decimal;
use serde_json::Value;
use std::sync::Arc;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};
use utoipa::ToSchema;

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct FraudRiskFactor {
    pub factor: String,
    pub severity: f64,
    pub description: String,
    pub recommendation: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, ToSchema)]
pub struct CrmCalculateLeadScoreRequest {
    pub account_id: String,
    pub user_id: String,
    pub recalculate: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiEvaluateFraudRiskRequest {
    pub order_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetChurnRiskRequest {
    pub company_id: String,
    pub time_window_days: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct ChurnRiskFactor {
    pub factor: String,
    pub impact: f64,
    pub description: String,
    pub action_items: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetRecommendationsResponse {
    pub product_id: String,
    pub recommendations: Vec<RecommendedProduct>,
    pub confidence: f64,
    pub model_version: String,
    pub strategy: String,
    pub generated_at: chrono::DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct RecommendedProduct {
    pub product_id: String,
    pub name: String,
    pub similarity_score: f64,
    pub reason: Option<String>,
    pub price: Option<f64>,
    pub image_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}



#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetChurnRiskResponse {
    pub company_id: String,
    pub churn_probability: f64,
    pub risk_level: String,
    pub risk_factors: Vec<ChurnRiskFactor>,
    pub confidence: f64,
    pub model_version: String,
    pub recommendations: Vec<String>,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct ImageIssue {
    pub issue_type: String,
    pub severity: String,
    pub description: String,
    pub suggestion: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiScoreImageQualityResponse {
    pub image_url: String,
    pub quality_score: f64,
    pub issues: Vec<ImageIssue>,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct HistoricalPoint {
    pub date: DateTime<Utc>,
    pub value: f64,
    pub revenue: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetDemandForecastResponse {
    pub category_id: Uuid,
    pub projected_sales: f64,
    pub confidence_interval_lower: f64,
    pub confidence_interval_upper: f64,
    pub confidence: f64,
    pub seasonality_factor: f64,
    pub trend_direction: String,
    pub growth_rate: f64,
    pub model_version: String,
    pub historical_data: Option<Vec<HistoricalPoint>>,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetDemandForecastRequest {
    pub category_id: Option<String>,
    pub product_id: Option<String>,
    pub horizon_days: Option<i64>,
    pub granularity: Option<String>,
    pub confidence_level: Option<f64>,
    pub include_history: Option<bool>,
}  

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct PricingFactor {
    pub name: String,
    pub value: f64,
    pub impact: f64,
    pub weight: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiScoreImageQualityRequest {
    pub image_url: String,
    pub image_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetInventoryForecastResponse {
    pub sku: String,
    pub product_id: Option<String>,
    pub forecasted_demand: f64,
    pub confidence_interval: Vec<f64>,
    pub reorder_point: Option<f64>,
    pub safety_stock: Option<f64>,
    pub lead_time_demand: Option<f64>,
    pub days_of_inventory: Option<f64>,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetInventoryForecastRequest {
    pub sku: String,
    pub product_id: Option<String>,
    pub horizon_days: Option<i64>,
    pub confidence_level: Option<f64>,
    pub include_reorder_points: Option<bool>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiEvaluateFraudRiskResponse {
    pub order_id: String,
    pub fraud_score: f64,
    pub risk_level: String,
    pub confidence: f64,
    pub risk_factors: Vec<FraudRiskFactor>,
    pub model_version: String,
    pub recommendations: Vec<String>,
    pub investigation_needed: bool,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetDynamicPriceRequest {
    pub product_id: String,
    pub customer_id: Option<String>,
    pub demand_score: Option<f64>,
    pub competitive_price: Option<f64>,
    pub seasonality_factor: Option<f64>,
    pub customer_segment: Option<String>,
    pub quantity: Option<i64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiGetDynamicPriceResponse {
    pub product_id: String,
    pub recommended_price: f64,
    pub original_price: f64,
    pub price_range_min: f64,
    pub price_range_max: f64,
    pub confidence: f64,
    pub pricing_strategy: String,
    pub factors_considered: Vec<PricingFactor>,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiSemanticSearchRequest {
    pub query: String,
    pub limit: Option<i32>,
    pub min_score: Option<f64>,
    pub include_metadata: Option<bool>,
    pub category: Option<String>,
    pub filters: Option<HashMap<String, String>>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiSemanticSearchResult {
    pub product_id: String,
    pub name: String,
    pub score: f64,
    pub category: Option<String>,
    pub price: Option<f64>,
    pub image_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct AiSemanticSearchResponse {
    pub results: Vec<AiSemanticSearchResult>,
    pub total: i64,
    pub query: String,
    pub model_version: String,
    pub execution_time_ms: i64,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogGenerate3DAssetRequest {
    pub product_id: String,
    pub asset_type: Option<String>,
    pub quality: Option<String>,
    pub dimensions: Option<Catalog3DDimensions>,
    pub style: Option<String>,
    pub color: Option<String>,
    pub material: Option<String>,
    pub include_preview: Option<bool>,
    pub priority: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct Catalog3DDimensions {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub unit: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogGenerate3DAssetResponse {
    pub job_id: String,
    pub product_id: String,
    pub asset_type: String,
    pub quality: String,
    pub status: String,
    pub estimated_time: i32,
    pub estimated_completion: DateTime<Utc>,
    pub queue_position: Option<i32>,
    pub model_version: String,
    pub preview_url: Option<String>,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct Catalog3DAssetJobStatusResponse {
    pub job_id: String,
    pub product_id: String,
    pub status: JobStatus,
    pub progress: f64,
    pub asset_url: Option<String>,
    pub thumbnail_url: Option<String>,
    pub preview_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub estimated_completion: Option<DateTime<Utc>>,
    pub error_message: Option<String>,
    pub metadata: serde_json::Value,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogConfigurePartitioningRequest {
    pub tenant_id: String,
    pub strategy: String,
    pub partitions: i32,
    pub table_name: Option<String>,
    pub partition_key: Option<String>,
    pub retention_days: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogConfigurePartitioningResponse {
    pub status: String,
    pub job_id: String,
    pub strategy: String,
    pub partitions: i32,
    pub estimated_completion: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogBuildPersonalizedIndexRequest {
    pub buyer_group: String,
    pub tenant_id: String,
    pub algorithm: Option<String>,
    pub refresh: Option<bool>,
    pub max_items: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogBuildPersonalizedIndexResponse {
    pub index_id: String,
    pub buyer_group: String,
    pub status: String,
    pub item_count: i64,
    pub algorithm: String,
    pub estimated_completion: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct OrderHistoryUserInfo {
    pub user_id: String,
    pub name: Option<String>,
    pub email: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct OrderHistoryEntry {
    pub event: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
    pub user: Option<OrderHistoryUserInfo>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct OrderTimelineEntry {
    pub timestamp: DateTime<Utc>,
    pub event: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct LeadScoreComponents {
    pub order_volume: f64,
    pub spending: f64,
    pub recency: f64,
    pub engagement: f64,
    pub product_diversity: f64,
    pub verification: f64,
    pub loyalty: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct LeadScoreMetrics {
    pub total_orders: i64,
    pub total_spent: i64,
    pub avg_order_value: f64,
    pub orders_last_30d: i64,
    pub unique_products: i64,
    pub account_age_days: i64,
}



#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogGetCrossSellsRequest {
    pub product_id: String,
    pub limit: Option<i32>,
    pub strategy: Option<String>,
    pub include_details: Option<bool>,
}



#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrossSellItem {
    pub product_id: String,
    pub name: String,
    pub price: f64,
    pub score: f64,
    pub reason: String,
    pub image_url: Option<String>,
    pub in_stock: bool,
}

// Memory-efficient state tracker for scoring
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct RecState {
    pub score: f64,
    pub is_product_based: bool,
    pub is_order_based: bool,
    pub is_category_based: bool,
}





#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogSearchResultEnhanced {
    pub product_id: String,
    pub name: String,
    pub score: f64,
    pub category: String,
    pub price: f64,
    pub image_url: Option<String>,
    pub supplier_name: Option<String>,
    pub in_stock: bool,
    pub rating: Option<f64>,
}





#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CatalogImageAttributes {
    pub material: String,
    pub r#type: String,
    pub color: Option<String>,
    pub style: Option<String>,
    pub condition: Option<String>,
    pub brand: Option<String>,
    pub size: Option<String>,
}

// ENTERPRISE UPGRADE 1: Strongly typed internal DTO for the external CV service
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CvServiceResponse {
    #[serde(default = "default_unknown")]
    pub category: String,
    #[serde(default)]
    pub confidence: f64,
    #[serde(default = "default_unknown")]
    pub material: String,
    #[serde(default = "default_unknown", rename = "type")]
    pub typ: String,
    pub color: Option<String>,
    pub style: Option<String>,
    pub condition: Option<String>,
    pub brand: Option<String>,
    pub size: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_unknown() -> String { "unknown".to_string() }

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmChurnFactor {
    pub factor: String,
    pub impact: f64,
    pub description: String,
    pub action_items: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct ScoreComponent {
    pub name: String,
    pub score: f64,
    pub weight: f64,
    pub description: String,
    pub improvement_tips: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub enum JobStatus {
    #[default]
    Queued,
    Processing,
    Rendering,
    Completed,
    Failed,
    Cancelled,
}
#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmPredictChurnRequest {
    pub customer_id: Option<Uuid>,
    pub account_id: String,
    pub time_window_days: Option<i32>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CrmTriggerCartRecoveryRequest {
    pub cart_id: String,
    pub customer_id: String,
    pub recovery_type: Option<String>,
    pub discount_percentage: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CrmTriggerCartRecoveryResponse {
    pub id: String,
    pub status: String,
    pub recovery_type: String,
    pub scheduled_at: DateTime<Utc>,
    pub estimated_value: Option<f64>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmPredictChurnResponse {
    pub customer_id: String,
    pub churn_probability: f64,
    pub risk_level: String,
    pub risk_factors: Vec<CrmChurnFactor>,
    pub confidence: f64,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmAggregateChurnResponse {
    pub total_customers: i64,
    pub active_customers: i64,
    pub inactive_customers: i64,
    pub overall_churn_risk: f64,
    pub avg_days_since_order: f64,
    pub risk_level: String,
    pub generated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmLeadScoreResponse {
    pub customer_id: String,
    pub score: f64,
    pub probability: f64,
    pub status: String,
    pub components: crate::handlers::missing_models::LeadScoreComponents,
    pub metrics: crate::handlers::missing_models::LeadScoreMetrics,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Default, ToSchema)]
pub struct CrmSetupContractAlertResponse {
    pub alert_id: String,
    pub contract_id: String,
    pub alert_type: String,
    pub threshold: f64,
    pub status: String,
    pub next_check: chrono::DateTime<chrono::Utc>,
    pub notification_channels: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CrmAdjustNetTermsRequest {
    pub customer_id: String,
    pub current_terms: i32,
    pub requested_terms: i32,
    pub reason: String,
    pub justification: Option<String>,
    pub supporting_docs: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CrmAdjustNetTermsResponse {
    pub id: String,
    pub customer_id: String,
    pub current_terms: i32,
    pub requested_terms: i32,
    pub status: String,
    pub approval_status: String,
    pub created_at: DateTime<Utc>,
    pub estimated_review_time: Option<String>,
}

// --- Growth Campaigns ---
#[derive(Debug, Deserialize, ToSchema)]
pub struct GrowthLaunchCampaignRequest {
    pub campaign_name: String,
    pub campaign_type: String,
    pub budget: f64,
    pub target_audience: Vec<String>,
    pub channels: Vec<String>,
    pub start_date: DateTime<Utc>,
    pub end_date: Option<DateTime<Utc>>,
    pub content: Option<serde_json::Value>,
    pub goals: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct GrowthLaunchCampaignResponse {
    pub id: String,
    pub campaign_name: String,
    pub campaign_type: String,
    pub status: String,
    pub budget: f64,
    pub projected_reach: i64,
    pub start_date: DateTime<Utc>,
    pub end_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

// --- CRM Synchronization ---
#[derive(Debug, Deserialize, ToSchema)]
pub struct CrmTriggerSyncRequest {
    pub sync_type: String,
    pub full_sync: Option<bool>,
    pub batch_size: Option<i64>,
    pub entities: Option<Vec<String>>,
    pub source: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CrmTriggerSyncResponse {
    pub id: String,
    pub sync_type: String,
    pub status: String,
    pub progress: i32,
    pub total_records: i64,
    pub processed_records: i64,
    pub estimated_completion: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

// --- CSAT Analytics ---
#[derive(Debug, Deserialize, Clone, ToSchema)]
pub struct DateRangeFilter {
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CrmAnalyzeCsatRequest {
    pub customer_id: Option<String>,
    pub include_trends: Option<bool>,
    pub date_range: Option<DateRangeFilter>,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct CsatDistribution {
    pub excellent: i64,
    pub good: i64,
    pub average: i64,
    pub poor: i64,
    pub terrible: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct MonthlyCsat {
    pub month: String,
    pub average_score: f64,
    pub survey_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct CsatTrends {
    pub monthly: Vec<MonthlyCsat>,
    pub direction: String,
    pub change_percentage: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct SentimentAnalysis {
    pub positive: f64,
    pub neutral: f64,
    pub negative: f64,
    pub key_topics: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, ToSchema)]
pub struct CrmAnalyzeCsatResponse {
    pub id: String,
    pub customer_id: Option<String>,
    pub average_score: f64,
    pub total_surveys: i64,
    pub distribution: CsatDistribution,
    pub trends: Option<CsatTrends>,
    pub sentiment_analysis: Option<SentimentAnalysis>,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

// --- Wallet Credit Requests ---
#[derive(Debug, Deserialize, ToSchema)]
pub struct CrmIssueWalletCreditRequest {
    pub customer_id: String,
    pub amount: f64,
    pub currency: Option<String>,
    pub reason: String,
    pub expiry_days: Option<i64>,
    pub reference: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CrmIssueWalletCreditResponse {
    pub id: String,
    pub customer_id: String,
    pub amount: f64,
    pub currency: String,
    pub status: String,
    pub balance_after: f64,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}



#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AbandonmentContext {
    pub tenant_id: Uuid,
    pub cart_id: Uuid,
    pub cart: CartDetails,
    pub customer: Option<CustomerDetails>,
    pub cart_items: Vec<CartItemFull>,
    pub abandonment_history: AbandonmentHistory,
    pub inventory_status: HashMap<String, InventoryStatus>,
    pub competitor_pricing: HashMap<String, f64>,
    pub cart_value: f64,
    pub item_count: i32,
    pub abandoned_at: DateTime<Utc>,
    pub urgency_score: f64,
    pub segment: String,
    pub recovery_probability: f64,
    pub customer_id: Option<String>,
    pub session_id: Option<String>,
    pub device_type: Option<String>,
    pub utm_source: Option<String>,
    pub previous_visits: i32,
    pub abandoned_at_request: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartDetails {
    pub id: Uuid,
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

// NOTE: ClassificationService holds Arc<RwLock<...>> and CacheService which
// are NOT serializable. Removed Serialize/Deserialize/ToSchema — these are
// runtime services, not data-transfer objects.

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CustomerDetails {
    pub id: Uuid,
    pub email: String,
    pub phone: Option<String>,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub total_orders: i32,
    pub total_spent: f64,
    pub avg_order_value: f64,
    pub abandoned_carts: i32,
    pub recovered_carts: i32,
    pub last_order_date: Option<DateTime<Utc>>,
    pub communication_preferences: Option<Vec<String>>,
    pub segments: Option<Vec<String>>,
    pub loyalty_tier: Option<String>,
    pub account_status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CartItemFull {
    pub product_id: Uuid,
    pub sku: String,
    pub name: Option<String>,
    pub quantity: i32,
    pub price: f64,
    pub discount_applied: Option<f64>,
    pub category_id: Option<Uuid>,
    pub category_name: Option<String>,
    pub in_stock: Option<bool>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AbandonmentHistory {
    pub total_abandonments: i64,
    pub recovered_count: i64,
    pub avg_recovery_time: Option<f64>,
    pub avg_cart_value: Option<f64>,
    pub last_abandonment: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct InventoryStatus {
    pub stock: i32,
    pub reserved: i32,
    pub reorder_level: i32,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct MLEvaluation {
    pub action: AbandonmentAction,
    pub confidence: f64,
    pub action_probabilities: HashMap<String, f64>,
    pub model_version: String,
    pub features_used: HashMap<String, f64>,
    pub recommendation_score: f64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ActionDecision {
    pub action: AbandonmentAction,
    pub details: ActionDetails,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct AiEvaluateAbandonmentRequest {
    pub cart_id: String,
    pub customer_id: Option<String>,
    pub session_id: Option<String>,
    pub abandoned_at: Option<DateTime<Utc>>,
    pub cart_value: Option<f64>,
    pub item_count: Option<i32>,
    pub customer_email: Option<String>,
    pub customer_phone: Option<String>,
    pub device_type: Option<String>,
    pub utm_source: Option<String>,
    pub previous_visits: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct AiEvaluateAbandonmentRequestFull {
    pub cart_id: String,
    pub customer_id: Option<String>,
    pub session_id: Option<String>,
    pub abandoned_at: Option<DateTime<Utc>>,
    pub cart_value: Option<f64>,
    pub item_count: Option<i32>,
    pub customer_email: Option<String>,
    pub customer_phone: Option<String>,
    pub device_type: Option<String>,
    pub utm_source: Option<String>,
    pub previous_visits: Option<i32>,
    pub cart_items: Option<Vec<CartItem>>,
    pub customer_history: Option<CustomerHistory>,
    pub preferences: Option<CustomerPreferences>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CartItem {
    pub product_id: String,
    pub sku: String,
    pub name: String,
    pub quantity: i32,
    pub price: f64,
    pub category: Option<String>,
    pub in_stock: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CustomerHistory {
    pub total_orders: i32,
    pub total_spent: f64,
    pub avg_order_value: f64,
    pub last_order_date: Option<DateTime<Utc>>,
    pub abandoned_carts: i32,
    pub recovered_carts: i32,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CustomerPreferences {
    pub communication_channels: Vec<String>,
    pub preferred_discount_type: Option<String>,
    pub opt_out_email: bool,
    pub opt_out_sms: bool,
    pub preferred_language: Option<String>,
    pub timezone: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct AiEvaluateAbandonmentResponse {
    pub action: AbandonmentAction,
    pub action_details: ActionDetails,
    pub confidence: f64,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, ToSchema)]
pub enum AbandonmentAction {
    Email,
    Sms,
    PushNotification,
    InAppNotification,
    NoAction,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ActionDetails {
    pub delay_minutes: i32,
    pub discount_code: Option<String>,
    pub discount_percentage: Option<f64>,
    pub message_template: String,
    pub channel: String,
    pub priority: String,
    pub expires_at: DateTime<Utc>,
    pub offer_details: Option<OfferDetails>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct OfferDetails {
    pub offer_type: String,
    pub description: String,
    pub terms: String,
    pub valid_until: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TicketRoutedEvent {
    pub event_type: String,
    pub tenant_id: String,
    pub ticket_id: String,
    pub category: String,
    pub priority: String,
    pub assigned_team: String,
    pub sentiment_score: f64,
    pub satisfaction_score: f64,
    pub confidence: f64,
    pub timestamp: DateTime<Utc>,
    pub processing_time_ms: i64,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TicketProcessedResponse {
    pub status: String,
    pub ticket_id: String,
    pub category: String,
    pub priority: String,
    pub sentiment: String,
    pub satisfaction: String,
    pub assigned_team: String,
    pub processed_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TicketRoutingParams {
    pub category: String,
    pub priority: String,
    pub team: String,
    pub confidence: f64,
    pub sentiment_score: f64,
    pub satisfaction_score: f64,
    pub processing_time_ms: i64,
}

#[derive(Clone)]

pub struct ClassificationService {
    pub model: Arc<tokio::sync::RwLock<std::collections::HashMap<uuid::Uuid, ClassificationModel>>>,
    pub cache: crate::cache::CacheService,
    pub endpoint: String,
}

// ClassificationModel only holds plain-data fields — no derives needed for
// serde since it is never round-tripped as JSON; it is built at startup only.
#[derive(Clone)]
pub struct ClassificationModel {
    pub categories: Vec<TicketCategory>,
    pub embeddings: std::collections::HashMap<String, Vec<f32>>,
}

// NOTE: SatisfactionScoreService holds CacheService — NOT serializable.
#[derive(Clone)]
pub struct SatisfactionScoreService {
    pub cache: crate::cache::CacheService,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, ToSchema)]
pub enum SentimentType {
    #[serde(rename = "very_negative")]
    VeryNegative,
    #[serde(rename = "negative")]
    Negative,
    #[serde(rename = "neutral")]
    Neutral,
    #[serde(rename = "positive")]
    Positive,
    #[serde(rename = "very_positive")]
    VeryPositive,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, ToSchema)]
pub enum SatisfactionLevel {
    #[serde(rename = "very_low")]
    VeryLow,
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "neutral")]
    Neutral,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "very_high")]
    VeryHigh,
}

// ============================================================================
// Request/Response DTOs
// ============================================================================

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct AiSupportTriageRequest {
    pub ticket_body: String,
    pub ticket_id: Option<String>,
    pub customer_id: Option<String>,
    pub source: Option<String>,
    pub language: Option<String>,
    pub attachments: Option<Vec<AttachmentInfo>>,
    pub customer_history: Option<TriageCustomerHistory>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct TriageCustomerHistory {
    pub previous_tickets: i32,
    pub avg_satisfaction: f64,
    pub is_vip: bool,
    pub is_new: bool,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct AttachmentInfo {
    pub filename: String,
    pub file_type: String,
    pub size: i64,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct TriageSentimentAnalysis {
    pub sentiment_type: SentimentType,
    pub sentiment_score: f64,
    pub confidence: f64,
    pub key_emotions: Vec<String>,
    pub urgent_keywords: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct SatisfactionScore {
    pub satisfaction_level: SatisfactionLevel,
    pub score: f64,
    pub factors: HashMap<String, f64>,
    pub trend: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone)]
pub struct AiSupportTriageResponse {
    pub ticket_id: String,
    pub category: String,
    pub sub_category: Option<String>,
    pub priority: String,
    pub assigned_team: String,
    pub assigned_agent: Option<String>,
    pub confidence: f64,
    pub suggested_response: Option<String>,
    pub sla_deadline: DateTime<Utc>,
    pub matched_keywords: Vec<String>,
    pub sentiment_analysis: TriageSentimentAnalysis,
    pub satisfaction_score: SatisfactionScore,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub processing_time_ms: u128,
}

#[derive(Debug, Deserialize, Serialize, ToSchema, Clone, sqlx::FromRow)]
pub struct TicketCategory {
    pub id: String,
    pub name: String,
    pub description: String,
    pub sub_categories: Vec<String>,
    pub assigned_team: String,
    pub priority: String,
    pub keywords: Vec<String>,
    pub sla_hours: i32,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct TriageAnalyticsResponse {
    pub period: String,
    pub total_tickets: i64,
    pub avg_sentiment_score: f64,
    pub avg_satisfaction_score: f64,
    pub category_distribution: HashMap<String, i64>,
    pub sentiment_distribution: HashMap<String, i64>,
    pub satisfaction_distribution: HashMap<String, i64>,
    pub priority_distribution: HashMap<String, i64>,
    pub avg_processing_time_ms: f64,
}

// NOTE: SentimentAnalysisService holds CacheService — NOT serializable.
#[derive(Clone)]
pub struct SentimentAnalysisService {
    pub cache: crate::cache::CacheService,
    pub endpoint: String,
}

#[derive(Debug, Deserialize, Serialize, ToSchema)]
pub struct CategoryCreatedResponse {
    pub id: String,
    pub name: String,
    pub status: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub message: String,
}


#[derive(Debug, Deserialize, ToSchema)]
pub struct ScoreLeadRequest {
    /// The company's domain name (e.g. "acmecorp.com"). Used as the
    /// durable identifier for the lead across sessions.
    pub company_domain: String,

    /// Number of product-page views this session / rolling window.
    /// Passed by the frontend via the TypeScript SDK.
    pub recent_page_views: u32,

    /// Optional: explicit company size signal (e.g. "enterprise", "smb").
    pub company_size: Option<String>,

    /// Optional: industry vertical, used for segment multipliers.
    pub industry: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ScoreLeadResponse {
    /// Normalised 0–100 lead quality score.
    pub lead_score: f64,

    /// Predicted probability (0.0–1.0) that this lead converts.
    pub conversion_probability: f64,

    /// Actionable sales recommendation.
    pub recommendation: String,

    /// Individual factor breakdown for sales-rep transparency.
    pub scoring_factors: ScoringFactors,

    /// UTC timestamp of when the score was calculated.
    pub scored_at: chrono::DateTime<Utc>,

    /// Indicates whether the response came from the score cache.
    pub cached: bool,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ScoringFactors {
    pub page_view_score: f64,
    pub recency_score: f64,
    pub company_size_score: f64,
    pub industry_fit_score: f64,
    pub historical_engagement_score: f64,
}

#[derive(Debug, Deserialize)]
pub struct DynamicPricingRequest {
    pub product_id: Uuid,
    pub buyer_context_id: Option<Uuid>,
    #[serde(default)]
    pub bypass_cache: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct DynamicPricingResponse {
    pub recommended_price: String, // Decimal as string for JSON precision
    pub confidence: f64,
    pub margin_impact: f64,
    pub model_version: String,
    pub recommendation_id: Uuid,
}

#[derive(Debug, sqlx::FromRow)]
pub struct AiPricingRecommendation {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub recommended_price: Decimal,
    pub confidence: f64,
    pub margin_impact: f64,
    pub model_version: String,
    pub created_at: DateTime<Utc>,
}

// ── RFQ Structs ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRfqRequest {
    pub title: String,
    pub description: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub line_items: Vec<CreateRfqLineItemRequest>,
    pub metadata: Option<serde_json::Value>,
    // Extended fields used by rfq_handlers
    pub account_id: Option<Uuid>,
    pub currency: Option<String>,
    pub target_date: Option<DateTime<Utc>>,
    pub required_delivery_date: Option<DateTime<Utc>>,
    pub shipping_address: Option<serde_json::Value>,
    pub billing_address: Option<serde_json::Value>,
    pub payment_terms: Option<String>,
    pub delivery_terms: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRfqLineItemRequest {
    pub product_id: Option<Uuid>,
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: String,
    pub quantity: f64,
    pub unit: Option<String>,
    pub target_price: Option<Decimal>,
    pub unit_price_cents: Option<i64>,
    pub discount_percentage: Option<f64>,
    pub tax_rate: Option<f64>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRfqRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub metadata: Option<serde_json::Value>,
    // Extended fields used by rfq_handlers
    pub account_id: Option<Uuid>,
    pub target_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub payment_terms: Option<String>,
    pub delivery_terms: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubmitReasonRequest {
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RfqRequest {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub account_id: Option<Uuid>,
    pub user_id: Option<Uuid>,
    pub rfq_number: String,
    pub status: String,
    pub total_value: i64,
    pub currency: String,
    pub target_date: Option<DateTime<Utc>>,
    pub required_delivery_date: Option<DateTime<Utc>>,
    pub shipping_address: Option<serde_json::Value>,
    pub billing_address: Option<serde_json::Value>,
    pub payment_terms: Option<String>,
    pub delivery_terms: Option<String>,
    pub notes: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RfqLineItem {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub description: String,
    pub quantity: f64,
    pub unit: Option<String>,
    pub target_price: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RfqListQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub status: Option<String>,
    pub account_id: Option<Uuid>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RfqAuditLog {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub action: String,
    pub from_status: Option<String>,
    pub to_status: Option<String>,
    pub user_id: Option<Uuid>,
    pub changes: Option<serde_json::Value>,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ── Quote Structs ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateQuoteRequest {
    pub rfq_id: Option<Uuid>,
    pub vendor_id: Option<Uuid>,
    pub valid_until: Option<DateTime<Utc>>,
    pub delivery_date: Option<DateTime<Utc>>,
    pub payment_terms: Option<String>,
    pub items: Option<Vec<CreateQuoteItemRequest>>,
    pub line_items: Vec<CreateQuoteItemRequest>,
    pub notes: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateQuoteItemRequest {
    pub rfq_line_item_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub sku: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub quantity: f64,
    pub unit_price: Decimal,
    pub unit_price_cents: i64,
    pub tax_rate: Option<f64>,
    pub discount_percentage: Option<f64>,
    pub currency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RfqQuote {
    pub id: Uuid,
    pub rfq_id: Uuid,
    pub tenant_id: Uuid,
    pub vendor_id: Option<Uuid>,
    pub quote_number: String,
    pub status: String,
    pub total_amount_cents: i64,
    pub currency: String,
    pub valid_until: Option<DateTime<Utc>>,
    pub payment_terms: Option<String>,
    pub delivery_terms: Option<String>,
    pub delivery_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub metadata: Option<serde_json::Value>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema, sqlx::FromRow)]
pub struct RfqQuoteItem {
    pub id: Uuid,
    pub quote_id: Uuid,
    pub description: String,
    pub quantity: f64,
    pub unit_price: Decimal,
    pub currency: Option<String>,
}

// ── Procurement / PO Structs ──────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GeneratePosRequest {
    pub supplier_ids: Option<Vec<Uuid>>,
    pub supplier_id: Option<Uuid>,
    pub urgency: Option<String>,
    pub threshold_days: Option<i32>,
    pub auto_approve_under: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GeneratePosResponse {
    pub generated: usize,
    pub skipped: usize,
    pub po_ids: Vec<Uuid>,
    pub po_id: Option<Uuid>,
    pub status: Option<String>,
    pub line_items: Option<i64>,
    pub total_estimated_cost_cents: Option<i64>,
    pub supplier_id: Option<Uuid>,
    pub urgency: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}