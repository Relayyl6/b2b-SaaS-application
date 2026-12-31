//! ============================================================================
//! analytics/src/blueprint_models.rs
//!
//! Centralized Blueprint API Models, Request Payloads & Response Schemas.
//!
//! Aggregates all foundational domain data structures for:
//! 1. Growth & Campaigns
//! 2. Data Engineering & CDC
//! 3. B2B Commerce & Sagas
//! 4. Infrastructure & SRE
//! 5. Security & Governance
//! 6. Catalog & 3D Assets
//! 7. CRM, Accounts & Net Terms
//! 8. Analytics & BI
//! 9. Artificial Intelligence & Pricing
//! ============================================================================

#![allow(unused)]

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use utoipa::ToSchema;
use uuid::Uuid;
// ============================================================================
// 1. GROWTH & PROMOTIONS MODELS
// ============================================================================
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateCampaignRequest {
    pub name: String,
    #[serde(rename = "type")]
    pub campaign_type: String,
    pub target_segment_id: Option<String>,
    pub budget: f64,
    pub scheduled_start: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CampaignResponse {
    pub id: String,
    pub name: String,
    #[serde(rename = "type")]
    pub campaign_type: String,
    pub target_segment_id: Option<String>,
    pub budget: f64,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<CampaignMetrics>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CampaignMetrics {
    pub impressions: i64,
    pub conversions: i64,
    pub revenue_generated: f64,
}

#[derive(Debug, Deserialize)]
pub struct ListCampaignsQuery {
    pub status: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateCampaignRequest {
    pub name: Option<String>,
    pub budget: Option<f64>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LaunchCampaignActionRequest {
    pub dry_run: Option<bool>,
    pub throttle_rate_per_sec: Option<i32>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AbandonedCartActionRequest {
    pub cart_id: String,
    pub customer_email: Option<String>,
    pub buyer_id: Option<String>,
    pub discount_code: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GenerateCopyActionRequest {
    pub prompt: Option<String>,
    pub topic: Option<String>,
    pub tone: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LegacyCampaignActionRequest {
    pub campaign_id: Option<String>,
    pub dry_run: Option<bool>,
    pub cart_id: Option<String>,
    pub buyer_id: Option<String>,
    pub topic: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateLoyaltyTierRequest {
    pub name: String,
    pub min_points: i64,
    pub multiplier: f64,
    pub benefits: Option<Vec<String>>,
    pub perks: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateLoyaltyTierRequest {
    pub name: Option<String>,
    pub min_points: Option<i64>,
    pub multiplier: Option<f64>,
    pub benefits: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LoyaltyTierResponse {
    pub id: String,
    pub name: String,
    pub min_points: i64,
    pub multiplier: f64,
    pub benefits: Vec<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreatePromotionRequest {
    pub code: String,
    pub discount_type: String,
    pub value: f64,
    pub budget_cap: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdatePromotionRequest {
    pub budget_cap: Option<f64>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GeoValidateRequest {
    pub promo_code: String,
    pub country_code: String,
    pub postal_code: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SetBudgetCapsRequest {
    pub max_budget: f64,
    pub alert_threshold_pct: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct LegacyBudgetCapsRequest {
    pub promotion_id: String,
    pub max_budget: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateSubscriptionRequest {
    pub account_id: String,
    pub plan_id: String,
    pub billing_interval: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateSubscriptionRequest {
    pub plan_id: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateFormRequest {
    pub title: String,
    pub description: Option<String>,
    pub fields: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateFormRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub fields: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateSurveyRequest {
    pub title: String,
    pub survey_type: Option<String>,
    pub questions: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateSurveyRequest {
    pub title: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SubmitSurveyResponseRequest {
    pub survey_id: String,
    pub respondent_id: Option<String>,
    pub score: Option<i32>,
    pub feedback: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateReferralRequest {
    pub referrer_id: String,
    pub referred_email: Option<String>,
    pub referral_code: Option<String>,
    pub reward_amount: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateReferralRequest {
    pub status: Option<String>,
    pub reward_amount: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DistributeTicketRequest {
    pub event_name: String,
    pub attendee_name: String,
    pub attendee_email: String,
    pub tier: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateTicketRequest {
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ScheduleReviewRequest {
    pub customer_id: String,
    pub order_id: String,
    pub scheduled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateReviewRequest {
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateAffiliateRequest {
    pub name: String,
    pub contact_email: String,
    pub commission_rate_pct: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateAffiliateRequest {
    pub commission_rate_pct: Option<f64>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TrackAffiliateVisitRequest {
    pub affiliate_code: String,
    pub session_id: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AffiliateLedgerEntryRequest {
    pub affiliate_id: String,
    pub amount: f64,
    pub entry_type: Option<String>,
    #[serde(rename = "type")]
    pub alt_type: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateChurnScoreRequest {
    pub account_id: String,
    pub churn_score: f64,
    pub risk_factors: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateChurnScoreRequest {
    pub churn_score: Option<f64>,
    pub intervention_status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateCommissionRuleRequest {
    pub role: String,
    pub base_rate_pct: f64,
    pub accelerator_rate_pct: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateCommissionRuleRequest {
    pub base_rate_pct: Option<f64>,
    pub accelerator_rate_pct: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CartItemPricingReq {
    pub sku: String,
    pub quantity: i32,
    pub unit_price: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EvaluatePricingRequest {
    pub cart_items: Vec<CartItemPricingReq>,
    pub buyer_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreatePricingRuleRequest {
    pub name: String,
    pub discount_pct: f64,
    pub min_quantity: Option<i32>,
    pub target_skus: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdatePricingRuleRequest {
    pub discount_pct: Option<f64>,
    pub min_quantity: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DynamicPricingQuery {
    pub sku: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CrossSellRecommendRequest {
    pub cart_skus: Vec<String>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateCrossSellRuleRequest {
    pub primary_sku: String,
    pub recommended_sku: String,
    pub affinity_score: Option<f64>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateCrossSellRuleRequest {
    pub affinity_score: Option<f64>,
    pub is_active: Option<bool>,
}

// ============================================================================
// 2. DATA ENGINEERING & CDC MODELS
// ============================================================================
#[derive(Debug, Deserialize, Serialize)]
pub struct CreateEtlPipelineRequest {
    pub name: String,
    pub source: String,
    pub destination: String,
    pub schedule: Option<String>,
    pub batch_size: Option<i32>,
    pub routing_rules: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateEtlPipelineRequest {
    pub name: Option<String>,
    pub schedule: Option<String>,
    pub batch_size: Option<i32>,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EtlPipelineResponse {
    pub id: String,
    pub name: String,
    pub source: String,
    pub destination: String,
    pub schedule: Option<String>,
    pub batch_size: i32,
    pub status: String,
    pub last_run_status: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct RunPipelineActionRequest {
    pub dry_run: Option<bool>,
    pub incremental: Option<bool>,
    pub pipeline_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateRoutingRulesRequest {
    pub routing_rules: Vec<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateEventSchemaRequest {
    pub name: String,
    pub event_type: String,
    pub schema_definition: Value,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateEventSchemaRequest {
    pub schema_definition: Option<Value>,
    pub version: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateSchemaRegistryRequest {
    pub entity_name: String,
    pub fields: Vec<Value>,
    pub compatibility_mode: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct InferSchemaRequest {
    pub sample_payload: Value,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EvolveSchemaRequest {
    pub schema_id: String,
    pub new_fields: Vec<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateSegmentRequest {
    pub name: String,
    pub description: Option<String>,
    pub criteria: Value,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UpdateSegmentRequest {
    pub name: Option<String>,
    pub criteria: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ClickstreamEventRequest {
    pub session_id: String,
    pub event_type: String,
    pub path: String,
    pub payload: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct EvaluateSegmentRequest {
    pub segment_id: String,
    pub user_id: Option<String>,
    pub account_id: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FlightExportRequest {
    pub query: String,
    pub destination_table: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ParquetExportRequest {
    pub dataset: String,
    pub compression: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct IngestEventPayload {
    pub events: Vec<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateLineageRuleRequest {
    pub source_table: String,
    pub target_table: String,
    pub transformation_logic: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct CreateCleanseJobRequest {
    pub target_table: String,
    pub rules: Vec<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct TokenizeRequest {
    pub payload: Value,
    pub pii_fields: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ArchiveJobRequest {
    pub table_name: String,
    pub retention_days: i32,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct DataQualityScanRequest {
    pub target_dataset: String,
    pub assertions: Option<Vec<Value>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct FederatedQueryRequest {
    pub query: String,
    pub data_sources: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AnomalyDetectionRequest {
    pub metric_name: String,
    pub sensitivity: Option<f64>,
}

// ============================================================================
// 3. B2B COMMERCE & ORDER SAGAS MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QuoteItem {
    pub sku: String,
    pub description: Option<String>,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QuoteRecord {
    pub id: String,
    pub tenant_id: Uuid,
    pub rfq_id: Option<String>,
    pub supplier_id: String,
    pub buyer_id: String,
    pub status: String,
    pub currency: String,
    pub total_amount: Decimal,
    pub items: Vec<QuoteItem>,
    pub notes: Option<String>,
    pub valid_until: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateQuotePayload {
    pub status: Option<String>,
    pub total_amount: Option<Decimal>,
    pub notes: Option<String>,
    pub valid_until: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NegotiateQuotePayload {
    pub counter_price: Decimal,
    pub reason: String,
    pub target_delivery_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct OrderItem {
    pub sku: String,
    pub name: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub line_total: Decimal,
    pub tax_rate: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateOrderPayload {
    pub buyer_id: String,
    pub supplier_id: Option<String>,
    pub currency: Option<String>,
    pub line_items: Vec<OrderItem>,
    pub shipping_address: Option<Value>,
    pub billing_address: Option<Value>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateOrderPayload {
    pub status: Option<String>,
    pub shipping_status: Option<String>,
    pub payment_status: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateReplenishmentPayload {
    pub buyer_id: String,
    pub product_id: String,
    pub quantity: i32,
    pub frequency_days: i32,
    pub start_date: Option<DateTime<Utc>>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApprovalNudgePayload {
    pub order_id: String,
    pub approver_role: Option<String>,
    pub urgent: Option<bool>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct QueryHistoryPayload {
    pub entity_id: Option<String>,
    pub from_date: Option<DateTime<Utc>>,
    pub to_date: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateInventoryPayload {
    pub sku: String,
    pub warehouse_id: String,
    pub quantity_on_hand: i32,
    pub reserved_quantity: Option<i32>,
    pub safety_stock: Option<i32>,
    pub reorder_point: Option<i32>,
    pub unit_cost: Decimal,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateInventoryPayload {
    pub quantity_on_hand: Option<i32>,
    pub reserved_quantity: Option<i32>,
    pub safety_stock: Option<i32>,
    pub reorder_point: Option<i32>,
    pub unit_cost: Option<Decimal>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecordTransactionPayload {
    pub order_id: String,
    pub amount: Decimal,
    pub currency: Option<String>,
    pub transaction_type: String,
    pub payment_method: String,
    pub gateway_reference: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct StartCheckoutSagaPayload {
    pub order_id: String,
    pub buyer_id: String,
    pub payment_token: Option<String>,
    pub reserve_stock: bool,
    pub apply_tax: bool,
    pub client_ip: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CalculateTaxPayload {
    pub jurisdiction: String,
    pub subtotal: Decimal,
    pub category: String,
    pub customer_vat_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateTaxRulePayload {
    pub jurisdiction: String,
    pub category: String,
    pub rate_pct: f64,
    pub is_active: Option<bool>,
    pub rules: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateTaxRulePayload {
    pub rate_pct: Option<f64>,
    pub is_active: Option<bool>,
    pub rules: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateLedgerEntryPayload {
    pub account_code: String,
    pub entry_type: String, // "debit" or "credit"
    pub amount: Decimal,
    pub currency: Option<String>,
    pub reference_type: String,
    pub reference_id: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateBlanketOrderPayload {
    pub buyer_id: String,
    pub total_committed_amount: Decimal,
    pub currency: Option<String>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DrawdownBlanketOrderPayload {
    pub drawdown_amount: Decimal,
    pub order_reference: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateApprovalRulePayload {
    pub name: String,
    pub threshold_amount: Decimal,
    pub required_role: String,
    pub approver_hierarchy: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdjustCreditTermsPayload {
    pub buyer_id: String,
    pub credit_limit: Option<Decimal>,
    pub payment_terms_days: Option<i32>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub buyer_id: Option<String>,
    pub sku: Option<String>,
}

// ============================================================================
// 4. INFRASTRUCTURE & SRE MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateFunctionPayload {
    pub name: String,
    pub runtime: Option<String>,
    pub handler: Option<String>,
    pub code_location: String,
    pub memory_mb: Option<i32>,
    pub timeout_sec: Option<i32>,
    pub environment_vars: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateFunctionPayload {
    pub handler: Option<String>,
    pub memory_mb: Option<i32>,
    pub timeout_sec: Option<i32>,
    pub environment_vars: Option<Value>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWarehousePayload {
    pub name: String,
    pub region: Option<String>,
    pub capacity_tier: Option<String>,
    pub auto_suspend_mins: Option<i32>,
    pub cluster_count: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateWarehousePayload {
    pub capacity_tier: Option<String>,
    pub auto_suspend_mins: Option<i32>,
    pub cluster_count: Option<i32>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RebalanceShardsPayload {
    pub target_node_id: Option<String>,
    pub max_records_per_shard: Option<i64>,
    pub dry_run: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateQuotaPayload {
    pub resource_name: String,
    pub limit_value: i64,
    pub reset_period: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateQuotaPayload {
    pub limit_value: Option<i64>,
    pub current_usage: Option<i64>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateCdcConfigPayload {
    pub table_name: String,
    pub destination_topic: String,
    pub capture_mode: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateCdcConfigPayload {
    pub destination_topic: Option<String>,
    pub capture_mode: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerEdgeSyncPayload {
    pub edge_node_id: String,
    pub sync_target: String,
    pub direction: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateReplicationConfigPayload {
    pub source_region: String,
    pub target_region: String,
    pub lag_tolerance_ms: Option<i32>,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateReplicationConfigPayload {
    pub lag_tolerance_ms: Option<i32>,
    pub mode: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecordIotTelemetryPayload {
    pub device_id: String,
    pub metrics: Value,
    pub battery_pct: Option<f64>,
    pub signal_strength_dbm: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateIotDevicePayload {
    pub device_type: String,
    pub mac_address: String,
    pub firmware_version: Option<String>,
    pub telemetry_interval_sec: Option<i32>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateIotDevicePayload {
    pub firmware_version: Option<String>,
    pub status: Option<String>,
    pub telemetry_interval_sec: Option<i32>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IngestErpInventoryPayload {
    pub source_system: String,
    pub batch_id: String,
    pub records: Vec<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDbTuningRulePayload {
    pub metric_target: String,
    pub threshold: f64,
    pub action_script: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDbTuningRulePayload {
    pub threshold: Option<f64>,
    pub action_script: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InfraPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub name: Option<String>,
}

// ============================================================================
// 5. SECURITY & GOVERNANCE MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRetentionPolicyPayload {
    pub policy_name: String,
    pub target_table: String,
    pub retention_days: i32,
    pub action_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRetentionPolicyPayload {
    pub retention_days: Option<i32>,
    pub action_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerMaskingJobPayload {
    pub table_name: String,
    pub column_name: String,
    pub masking_rule: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateEncryptionColumnPayload {
    pub table: String,
    pub column: String,
    pub algorithm: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateEncryptionConfigPayload {
    pub algorithm: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateVaultTokenPayload {
    pub data: Value,
    pub ttl_seconds: Option<i64>,
    pub token_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResolveIdentityPayload {
    pub primary_identifier: String,
    pub identity_type: Option<String>,
    pub traits: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateIdentityProfilePayload {
    pub verified: Option<bool>,
    pub traits: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ResolveCdpPayload {
    pub external_id: String,
    pub segments: Option<Vec<String>>,
    pub audience_attributes: Option<Value>,
    pub consent_status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateResidencyPolicyPayload {
    pub region: String,
    pub allowed_jurisdictions: Vec<String>,
    pub data_classification: Option<String>,
    pub is_enforced: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateResidencyPolicyPayload {
    pub allowed_jurisdictions: Option<Vec<String>>,
    pub data_classification: Option<String>,
    pub is_enforced: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
}

// ============================================================================
// 6. CATALOG & 3D ASSETS MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Create3dAssetPayload {
    pub name: String,
    pub source_url: String,
    pub target_formats: Option<Vec<String>>,
    pub lod_levels: Option<Vec<i32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Update3dAssetPayload {
    pub name: Option<String>,
    pub status: Option<String>,
    pub target_formats: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateNeuralRenderPayload {
    pub asset_id: String,
    pub prompt: String,
    pub camera_angle: Option<String>,
    pub resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AutoTagPayload {
    pub product_id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateTagRulePayload {
    pub rule_name: String,
    pub category: String,
    pub keywords: Vec<String>,
    pub target_tags: Vec<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateTagRulePayload {
    pub keywords: Option<Vec<String>>,
    pub target_tags: Option<Vec<String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateSearchConfigPayload {
    pub index_name: String,
    pub embedding_model: Option<String>,
    pub dimensions: Option<i32>,
    pub similarity_metric: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateSearchConfigPayload {
    pub is_active: Option<bool>,
    pub similarity_metric: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateCrossSellRulePayload {
    pub primary_sku: String,
    pub recommended_sku: String,
    pub affinity_score: Option<f64>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateCrossSellRulePayload {
    pub affinity_score: Option<f64>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePersonalizedIndexPayload {
    pub buyer_group: String,
    pub ranking_factors: Option<Value>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePersonalizedIndexPayload {
    pub ranking_factors: Option<Value>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePartitionPolicyPayload {
    pub table_name: String,
    pub partition_strategy: Option<String>,
    pub partition_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePartitionPolicyPayload {
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub category: Option<String>,
    pub sku: Option<String>,
}

// ============================================================================
// 7. CRM, ACCOUNTS & NET TERMS MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateLeadPayload {
    pub email: String,
    pub company: Option<String>,
    pub source: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateLeadPayload {
    pub email: Option<String>,
    pub company: Option<String>,
    pub source: Option<String>,
    pub status: Option<String>,
    pub score: Option<i32>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ScoreLeadPayload {
    pub lead_id: Option<String>,
    pub engagement_score: Option<i32>,
    pub company_size: Option<i32>,
    pub budget: Option<Decimal>,
    pub intent_signals: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateAccountPayload {
    pub name: String,
    pub industry: Option<String>,
    pub domain: Option<String>,
    pub parent_id: Option<String>,
    pub preferences: Option<Value>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAccountPayload {
    pub name: Option<String>,
    pub industry: Option<String>,
    pub domain: Option<String>,
    pub parent_id: Option<String>,
    pub status: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAccountPreferencesPayload {
    pub currency: Option<String>,
    pub language: Option<String>,
    pub notification_channels: Option<Vec<String>>,
    pub tax_exempt: Option<bool>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateNetTermsPayload {
    pub account_id: String,
    pub credit_limit: Option<Decimal>,
    pub term_days: Option<i32>,
    pub grace_period_days: Option<i32>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateNetTermsPayload {
    pub credit_limit: Option<Decimal>,
    pub term_days: Option<i32>,
    pub grace_period_days: Option<i32>,
    pub status: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdjustNetTermsPayload {
    pub account_id: String,
    pub delta_amount: Decimal,
    pub reason: String,
    pub new_terms_days: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWalletPayload {
    pub account_id: String,
    pub currency: Option<String>,
    pub balance: Option<Decimal>,
    pub credit_limit: Option<Decimal>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateWalletPayload {
    pub status: Option<String>,
    pub credit_limit: Option<Decimal>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct IssueWalletCreditPayload {
    pub account_id: Option<String>,
    pub amount: Decimal,
    pub currency: Option<String>,
    pub reason: Option<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub reference_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateContractAlertPayload {
    pub contract_id: String,
    pub alert_type: String,
    pub threshold_value: Decimal,
    pub notify_emails: Option<Vec<String>>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateContractAlertPayload {
    pub alert_type: Option<String>,
    pub threshold_value: Option<Decimal>,
    pub notify_emails: Option<Vec<String>>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerSyncPayload {
    pub provider: String,
    pub sync_type: String,
    pub entities: Option<Vec<String>>,
    pub force_full_sync: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AnalyzeCsatPayload {
    pub account_id: String,
    pub survey_type: String,
    pub score: i32,
    pub feedback_text: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct PredictChurnPayload {
    pub account_id: String,
    pub lookback_days: Option<i32>,
    pub risk_factors: Option<Vec<String>>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateAbmCampaignPayload {
    pub name: String,
    pub tier: Option<String>,
    pub target_accounts: Vec<String>,
    pub budget: Option<Decimal>,
    pub channels: Option<Vec<String>>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAbmCampaignPayload {
    pub name: Option<String>,
    pub tier: Option<String>,
    pub target_accounts: Option<Vec<String>>,
    pub budget: Option<Decimal>,
    pub channels: Option<Vec<String>>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TriggerCartRecoveryPayload {
    pub cart_id: String,
    pub customer_email: String,
    pub recovery_channel: Option<String>,
    pub discount_code: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRepActionPayload {
    pub rep_id: String,
    pub account_id: String,
    pub action_type: String,
    pub priority: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRepActionPayload {
    pub action_type: Option<String>,
    pub priority: Option<String>,
    pub status: Option<String>,
    pub due_date: Option<DateTime<Utc>>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrmPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub query: Option<String>,
    pub rep_id: Option<String>,
    pub account_id: Option<String>,
}

// ============================================================================
// 8. ANALYTICS & BI DASHBOARD MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDashboardPayload {
    pub name: String,
    pub description: Option<String>,
    pub layout: Option<Vec<Value>>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDashboardPayload {
    pub name: Option<String>,
    pub description: Option<String>,
    pub layout: Option<Vec<Value>>,
    pub is_default: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SubscribeDashboardPayload {
    pub dashboard_id: Option<String>,
    pub user_id: Option<String>,
    pub schedule: Option<String>,
    pub channel: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateCubePayload {
    pub name: String,
    pub dimensions: Vec<String>,
    pub measures: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateCubePayload {
    pub name: Option<String>,
    pub dimensions: Option<Vec<String>>,
    pub measures: Option<Vec<String>>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateTransformationPayload {
    pub name: String,
    pub source_cube: String,
    pub transformation_sql: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateTransformationPayload {
    pub name: Option<String>,
    pub transformation_sql: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateViewPayload {
    pub name: String,
    pub view_sql: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateViewPayload {
    pub name: Option<String>,
    pub view_sql: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct DeployViewPayload {
    pub view_name: String,
    pub materialize: Option<bool>,
    pub refresh_interval: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AdhocQueryPayload {
    pub query: String,
    pub parameters: Option<Value>,
    pub timeout_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CostAwareQueryPayload {
    pub query: String,
    pub max_cost_usd: Option<Decimal>,
    pub prefer_cached: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CleanRoomQueryPayload {
    pub query: String,
    pub allowed_parties: Vec<String>,
    pub differential_privacy_epsilon: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct GenerateReportPayload {
    pub report_type: String,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub format: Option<String>,
    pub parameters: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CachePredictPayload {
    pub model_name: String,
    pub target_features: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRfmClusterPayload {
    pub cluster_name: String,
    pub criteria: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRfmScorePayload {
    pub customer_id: String,
    pub recency: i32,
    pub frequency: i32,
    pub monetary: Decimal,
    pub rfm_segment: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateLtvCohortPayload {
    pub cohort_name: String,
    pub period: String,
    pub avg_ltv: Decimal,
    pub retention_rate: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecordSessionPayload {
    pub session_id: String,
    pub user_id: Option<String>,
    pub active_cart_id: Option<String>,
    pub ip_address: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePricingMarginConfigPayload {
    pub category: String,
    pub target_margin_pct: Decimal,
    pub min_margin_pct: Decimal,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePricingMarginConfigPayload {
    pub target_margin_pct: Option<Decimal>,
    pub min_margin_pct: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateAnomalyRulePayload {
    pub metric: String,
    pub threshold_zscore: Decimal,
    pub sensitivity: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateAnomalyRulePayload {
    pub threshold_zscore: Option<Decimal>,
    pub sensitivity: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateRetentionConfigPayload {
    pub cohort_type: String,
    pub time_interval: String,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateRetentionConfigPayload {
    pub time_interval: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateClvConfigPayload {
    pub model: String,
    pub prediction_horizon_days: i32,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateClvConfigPayload {
    pub model: Option<String>,
    pub prediction_horizon_days: Option<i32>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateBenchmarkPayload {
    pub industry: String,
    pub metric_name: String,
    pub percentile_50: Decimal,
    pub percentile_90: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateBenchmarkPayload {
    pub percentile_50: Option<Decimal>,
    pub percentile_90: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateMlFeaturePayload {
    pub feature_name: String,
    pub entity_type: String,
    pub value_type: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateMlFeaturePayload {
    pub is_active: Option<bool>,
    pub value_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateQuoteConversionPayload {
    pub quote_id: String,
    pub converted: bool,
    pub value: Decimal,
    pub conversion_time_hours: Option<Decimal>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateOpportunityInsightPayload {
    pub account_id: String,
    pub opportunity_type: String,
    pub estimated_value: Decimal,
    pub confidence_score: f64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AnalyticsPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub status: Option<String>,
    pub period: Option<String>,
    pub industry: Option<String>,
}

// ============================================================================
// 9. ARTIFICIAL INTELLIGENCE & PRICING MODELS
// ============================================================================
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SemanticSearchPayload {
    pub query: String,
    pub top_k: Option<i32>,
    pub limit: Option<i64>,
    pub min_similarity: Option<f64>,
    pub category: Option<String>,
    pub category_filter: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreatePricingRulePayload {
    pub rule_name: String,
    pub category: Option<String>,
    pub min_margin_pct: Option<Decimal>,
    pub max_discount_pct: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdatePricingRulePayload {
    pub rule_name: Option<String>,
    pub min_margin_pct: Option<Decimal>,
    pub max_discount_pct: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ComputePricingPayload {
    pub sku: String,
    pub base_cost: Decimal,
    pub competitor_price: Option<Decimal>,
    pub current_demand_index: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateVolumeRulePayload {
    pub sku: String,
    pub min_quantity: i32,
    pub discount_pct: Decimal,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateVolumeRulePayload {
    pub min_quantity: Option<i32>,
    pub discount_pct: Option<Decimal>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDemandForecastPayload {
    pub sku: String,
    pub period: Option<String>,
    pub forecasted_units: i32,
    pub confidence_interval: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDemandForecastPayload {
    pub forecasted_units: Option<i32>,
    pub confidence_interval: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateInventoryForecastPayload {
    pub sku: String,
    pub warehouse_id: String,
    pub projected_stockout_date: Option<DateTime<Utc>>,
    pub reorder_quantity: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateInventoryForecastPayload {
    pub projected_stockout_date: Option<DateTime<Utc>>,
    pub reorder_quantity: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateChurnAssessmentPayload {
    pub customer_id: String,
    pub risk_score: Decimal,
    pub risk_factors: Option<Vec<String>>,
    pub recommended_action: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateChurnAssessmentPayload {
    pub risk_score: Option<Decimal>,
    pub risk_factors: Option<Vec<String>>,
    pub recommended_action: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct EvaluateFraudPayload {
    pub transaction_id: String,
    pub amount: Decimal,
    pub payment_method: Option<String>,
    pub ip_country: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateFraudFeaturePayload {
    pub feature_name: String,
    pub feature_value: Value,
    pub entity_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateFraudFeaturePayload {
    pub feature_value: Option<Value>,
    pub entity_type: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ImageQualityPayload {
    pub image_url: String,
    pub min_resolution: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateDigitalTwinSimulationPayload {
    pub simulation_name: String,
    pub scenario_params: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateDigitalTwinSimulationPayload {
    pub simulation_name: Option<String>,
    pub scenario_params: Option<Value>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RfpParsePayload {
    pub document_url: String,
    pub extract_line_items: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct NegotiateContractPayload {
    pub rfq_id: String,
    pub counter_price: Decimal,
    pub proposed_terms: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateProcurementBotPayload {
    pub bot_name: String,
    pub max_po_amount: Decimal,
    pub autonomous_mode: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateProcurementBotPayload {
    pub bot_name: Option<String>,
    pub max_po_amount: Option<Decimal>,
    pub autonomous_mode: Option<bool>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ConfigureProcurementBotPayload {
    pub allowed_suppliers: Vec<String>,
    pub approval_threshold_usd: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateSupportCategoryPayload {
    pub name: String,
    pub description: Option<String>,
    pub priority: Option<String>,
    pub auto_assign_team: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateSupportCategoryPayload {
    pub name: Option<String>,
    pub description: Option<String>,
    pub priority: Option<String>,
    pub auto_assign_team: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct AiChatPayload {
    pub message: String,
    pub context_id: Option<String>,
    pub role: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateWebhookPayload {
    pub url: String,
    pub events: Vec<String>,
    pub secret: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateWebhookPayload {
    pub url: Option<String>,
    pub events: Option<Vec<String>>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AiPaginationQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub sku: Option<String>,
    pub status: Option<String>,
}