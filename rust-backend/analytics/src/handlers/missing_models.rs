use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct FraudRiskFactor {
    pub factor: String,
    pub severity: f64,
    pub description: String,
    pub recommendation: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiEvaluateFraudRiskRequest {
    pub order_id: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiGetChurnRiskRequest {
    pub company_id: String,
    pub time_window_days: Option<i32>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ChurnRiskFactor {
    pub factor: String,
    pub impact: f64,
    pub description: String,
    pub action_items: Vec<String>,
}



#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiGetRecommendationsResponse {
    pub product_id: String,
    pub recommendations: Vec<RecommendedProduct>,
    pub confidence: f64,
    pub model_version: String,
    pub strategy: String,
    pub generated_at: chrono::DateTime<Utc>,
    pub cached: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct RecommendedProduct {
    pub product_id: String,
    pub name: String,
    pub similarity_score: f64,
    pub reason: Option<String>,
    pub price: Option<f64>,
    pub image_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}



#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ImageIssue {
    pub issue_type: String,
    pub severity: String,
    pub description: String,
    pub suggestion: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiScoreImageQualityResponse {
    pub image_url: String,
    pub quality_score: f64,
    pub issues: Vec<ImageIssue>,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub generated_at: DateTime<Utc>,
    pub cached: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct HistoricalPoint {
    pub date: DateTime<Utc>,
    pub value: f64,
    pub revenue: Option<f64>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiGetDemandForecastRequest {
    pub category_id: Option<String>,
    pub product_id: Option<String>,
    pub horizon_days: Option<i64>,
    pub granularity: Option<String>,
    pub confidence_level: Option<f64>,
    pub include_history: Option<bool>,
}  

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct PricingFactor {
    pub name: String,
    pub value: f64,
    pub impact: f64,
    pub weight: f64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiScoreImageQualityRequest {
    pub image_url: String,
    pub image_type: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiGetInventoryForecastRequest {
    pub sku: String,
    pub product_id: Option<String>,
    pub horizon_days: Option<i64>,
    pub confidence_level: Option<f64>,
    pub include_reorder_points: Option<bool>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiGetDynamicPriceRequest {
    pub product_id: String,
    pub customer_id: Option<String>,
    pub demand_score: Option<f64>,
    pub competitive_price: Option<f64>,
    pub seasonality_factor: Option<f64>,
    pub customer_segment: Option<String>,
    pub quantity: Option<i64>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiSemanticSearchRequest {
    pub query: String,
    pub limit: Option<i32>,
    pub min_score: Option<f64>,
    pub include_metadata: Option<bool>,
    pub category: Option<String>,
    pub filters: Option<HashMap<String, String>>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiSemanticSearchResult {
    pub product_id: String,
    pub name: String,
    pub score: f64,
    pub category: Option<String>,
    pub price: Option<f64>,
    pub image_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct AiSemanticSearchResponse {
    pub results: Vec<AiSemanticSearchResult>,
    pub total: i64,
    pub query: String,
    pub model_version: String,
    pub execution_time_ms: i64,
    pub cached: bool,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct Catalog3DDimensions {
    pub width: f64,
    pub height: f64,
    pub depth: f64,
    pub unit: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CatalogConfigurePartitioningRequest {
    pub tenant_id: String,
    pub strategy: String,
    pub partitions: i32,
    pub table_name: Option<String>,
    pub partition_key: Option<String>,
    pub retention_days: Option<i32>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CatalogConfigurePartitioningResponse {
    pub status: String,
    pub job_id: String,
    pub strategy: String,
    pub partitions: i32,
    pub estimated_completion: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CatalogBuildPersonalizedIndexRequest {
    pub buyer_group: String,
    pub tenant_id: String,
    pub algorithm: Option<String>,
    pub refresh: Option<bool>,
    pub max_items: Option<i32>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CatalogBuildPersonalizedIndexResponse {
    pub index_id: String,
    pub buyer_group: String,
    pub status: String,
    pub item_count: i64,
    pub algorithm: String,
    pub estimated_completion: DateTime<Utc>,
    pub generated_at: DateTime<Utc>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct OrderHistoryUserInfo {
    pub user_id: String,
    pub name: Option<String>,
    pub email: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct OrderHistoryEntry {
    pub event: String,
    pub timestamp: DateTime<Utc>,
    pub metadata: Option<serde_json::Value>,
    pub user: Option<OrderHistoryUserInfo>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct OrderTimelineEntry {
    pub timestamp: DateTime<Utc>,
    pub event: String,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct LeadScoreComponents {
    pub order_volume: f64,
    pub spending: f64,
    pub recency: f64,
    pub engagement: f64,
    pub product_diversity: f64,
    pub verification: f64,
    pub loyalty: f64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct LeadScoreMetrics {
    pub total_orders: i64,
    pub total_spent: i64,
    pub avg_order_value: f64,
    pub orders_last_30d: i64,
    pub unique_products: i64,
    pub account_age_days: i64,
}



#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CatalogGetCrossSellsRequest {
    pub product_id: String,
    pub limit: Option<i32>,
    pub strategy: Option<String>,
    pub include_details: Option<bool>,
}



#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct RecState {
    pub score: f64,
    pub is_product_based: bool,
    pub is_order_based: bool,
    pub is_category_based: bool,
}





#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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





#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmChurnFactor {
    pub factor: String,
    pub impact: f64,
    pub description: String,
    pub action_items: Vec<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct ScoreComponent {
    pub name: String,
    pub score: f64,
    pub weight: f64,
    pub description: String,
    pub improvement_tips: Vec<String>,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub enum JobStatus {
    #[default]
    Queued,
    Processing,
    Rendering,
    Completed,
    Failed,
    Cancelled,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmPredictChurnRequest {
    pub customer_id: Option<Uuid>,
    pub account_id: String,
    pub time_window_days: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct CrmTriggerCartRecoveryRequest {
    pub cart_id: String,
    pub customer_id: String,
    pub recovery_type: Option<String>,
    pub discount_percentage: Option<f64>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CrmTriggerCartRecoveryResponse {
    pub id: String,
    pub status: String,
    pub recovery_type: String,
    pub scheduled_at: DateTime<Utc>,
    pub estimated_value: Option<f64>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmPredictChurnResponse {
    pub customer_id: String,
    pub churn_probability: f64,
    pub risk_level: String,
    pub risk_factors: Vec<CrmChurnFactor>,
    pub confidence: f64,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmAggregateChurnResponse {
    pub total_customers: i64,
    pub active_customers: i64,
    pub inactive_customers: i64,
    pub overall_churn_risk: f64,
    pub avg_days_since_order: f64,
    pub risk_level: String,
    pub generated_at: DateTime<Utc>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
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

#[derive(Debug, Deserialize)]
pub struct CrmAdjustNetTermsRequest {
    pub customer_id: String,
    pub current_terms: i32,
    pub requested_terms: i32,
    pub reason: String,
    pub justification: Option<String>,
    pub supporting_docs: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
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
#[derive(Debug, Deserialize)]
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

#[derive(Debug, Serialize, Deserialize)]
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
#[derive(Debug, Deserialize)]
pub struct CrmTriggerSyncRequest {
    pub sync_type: String,
    pub full_sync: Option<bool>,
    pub batch_size: Option<i64>,
    pub entities: Option<Vec<String>>,
    pub source: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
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
#[derive(Debug, Deserialize, Clone)]
pub struct DateRangeFilter {
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CrmAnalyzeCsatRequest {
    pub customer_id: Option<String>,
    pub include_trends: Option<bool>,
    pub date_range: Option<DateRangeFilter>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CsatDistribution {
    pub excellent: i64,
    pub good: i64,
    pub average: i64,
    pub poor: i64,
    pub terrible: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MonthlyCsat {
    pub month: String,
    pub average_score: f64,
    pub survey_count: i64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct CsatTrends {
    pub monthly: Vec<MonthlyCsat>,
    pub direction: String,
    pub change_percentage: f64,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SentimentAnalysis {
    pub positive: f64,
    pub neutral: f64,
    pub negative: f64,
    pub key_topics: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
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
#[derive(Debug, Deserialize)]
pub struct CrmIssueWalletCreditRequest {
    pub customer_id: String,
    pub amount: f64,
    pub currency: Option<String>,
    pub reason: String,
    pub expiry_days: Option<i64>,
    pub reference: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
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