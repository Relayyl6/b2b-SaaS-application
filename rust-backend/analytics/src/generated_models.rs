use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiSemanticSearchResponseResultItem {
    pub product_id: String,
    pub score: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiSendChatMessageRequest {
    pub session_id: String,
    pub message: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiSendChatMessageResponse {
    pub reply: String,
    pub citations: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiSpawnProcurementAgentRequest {
    pub rfq_id: String,
    pub target_price: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiSpawnProcurementAgentResponse {
    pub agent_id: String,
    pub status: String,
    pub current_best_offer: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiParseDocumentRequest {
    pub document_url: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiParseDocumentResponseExtractedData {
    pub po_number: String,
    pub total: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiParseDocumentResponse {
    pub extracted_data: AiParseDocumentResponseExtractedData,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGenerateProductCopyRequestAttributes {
    pub material: String,
    pub thread: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGenerateProductCopyRequest {
    pub product_name: String,
    pub attributes: AiGenerateProductCopyRequestAttributes,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGenerateProductCopyResponse {
    pub description: String,
    pub seo_keywords: Vec<String>,
} 
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiAnalyzeContractRequest {
    pub contract_url: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiAnalyzeContractResponse {
    pub risks_found: Vec<String>,
    pub confidence: f64,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGetRecommendationsRequest {
    pub product_id: String,
    pub user_history: Option<Vec<String>>,
    pub limit: Option<i32>,
    pub strategy: Option<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiExtractOrderFromEmailRequest {
    pub email_body: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiExtractOrderFromEmailResponseLineItemItem {
    pub sku: String,
    pub qty: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiExtractOrderFromEmailResponse {
    pub draft_order_id: String,
    pub line_items: Vec<AiExtractOrderFromEmailResponseLineItemItem>,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiAnalyzeSentimentRequest {
    pub text: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiAnalyzeSentimentResponse {
    pub sentiment: String,
    pub severity: f64,
    pub tags: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiEvaluateSupplierRiskRequest {
    pub supplier_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiEvaluateSupplierRiskResponse {
    pub risk_score: f64,
    pub primary_risk_factors: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiClassifyTaxCodeRequest {
    pub product_name: String,
    pub description: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiClassifyTaxCodeResponse {
    pub suggested_tax_code: String,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiChatWithSalesAgentRequest {
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiChatWithSalesAgentResponse {
    pub agent_response: String,
    pub product_ids: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiDetectDefectsRequest {
    pub image_data: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiDetectDefectsResponse {
    pub is_defective: bool,
    pub defect_type: String,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGetExperimentVariantRequest {
    pub experiment_id: String,
    pub user_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiGetExperimentVariantResponse {
    pub assigned_variant: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct VoiceStreamCommandsRequest {
    pub sku: String,
    pub competitor_url: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct VoiceStreamCommandsResponse {
    pub competitor_price: i32,
    pub our_adjusted_price: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CustomersRecalculateSegmentsRequest {
    pub tenant_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CustomersRecalculateSegmentsResponse {
    pub clusters_updated: i32,
    pub total_customers_processed: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiDeploySwarmRequest {
    pub workflow_type: String,
    pub trigger_event: String,
    pub order_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiDeploySwarmResponse {
    pub swarm_id: String,
    pub status: String,
    pub active_agents: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeLoadModelRequest {
    pub model_type: String,
    pub device_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeLoadModelResponse {
    pub download_url: String,
    pub version: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DigitalTwinRunSimulationRequest {
    pub scenario: String,
    pub location: String,
    pub duration_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DigitalTwinRunSimulationResponse {
    pub simulation_id: String,
    pub impact_score: f64,
    pub at_risk_orders: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InsightsGetCrossSellOpportunitiesResponseRecommendedCrossSellItem {
    pub product_id: String,
    pub probability: f64,
    pub reason: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InsightsGetCrossSellOpportunitiesResponse {
    pub company_id: String,
    pub recommended_cross_sells:
        Vec<InsightsGetCrossSellOpportunitiesResponseRecommendedCrossSellItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiParticipateInFederatedLearningRequest {
    pub model_id: String,
    pub encrypted_gradients: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AiParticipateInFederatedLearningResponse {
    pub status: String,
    pub aggregation_round: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SalesParseRFPRequest {
    pub rfp_document_url: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SalesParseRFPResponse {
    pub rfp_id: String,
    pub extracted_line_items: i32,
    pub matched_skus: i32,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogAutoTagImageRequest {
    pub image_url: String,
    pub product_id: Option<String>,
    pub possible_categories: Option<Vec<String>>,
    pub confidence_threshold: Option<f64>,
    pub include_attributes: Option<bool>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogAutoTagImageResponseAttributes {
    pub material: String,
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogAutoTagImageResponse {
    pub image_url: String,
    pub predicted_category: String,
    pub confidence: f64,
    pub attributes: crate::handlers::missing_models::CatalogImageAttributes,
    pub tags: Vec<String>,
    pub model_version: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ProcurementConfigureBotRequest {
    pub sku: String,
    pub min_threshold: i32,
    pub target_level: i32,
    pub approved_suppliers: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ProcurementConfigureBotResponse {
    pub bot_id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ContractsSubmitRedlinesRequest {
    pub draft_contract_id: String,
    pub client_redlines: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ContractsSubmitRedlinesResponse {
    pub updated_contract_url: String,
    pub risk_analysis: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingGetDynamicQuoteResponse {
    pub sku: String,
    pub recommended_price: f64,
    pub confidence_interval: Vec<i32>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FraudEvaluateTransactionRequest {
    pub transaction_id: String,
    pub amount: i32,
    pub buyer_ip: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FraudEvaluateTransactionResponse {
    pub risk_score: f64,
    pub action: String,
    pub reasons: Vec<serde_json::Value>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IotLogTelemetryRequest {
    pub device_id: String,
    pub vibration_hz: f64,
    pub temp_c: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IotLogTelemetryResponse {
    pub status: String,
    pub maintenance_required: bool,
    pub predicted_failure_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SearchSemanticSearchResponseResultItem {
    pub product_id: String,
    pub name: String,
    pub score: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SearchSemanticSearchResponse {
    pub query: String,
    pub results: Vec<SearchSemanticSearchResponseResultItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TaxCalculateRequestShippingAddress {
    pub country: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TaxCalculateRequestItemItem {
    pub sku: String,
    pub amount: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TaxCalculateRequest {
    pub buyer_vat_id: String,
    pub shipping_address: TaxCalculateRequestShippingAddress,
    pub items: Vec<TaxCalculateRequestItemItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TaxCalculateResponse {
    pub total_tax: i32,
    pub reason: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTriggerSyncRequest {
    pub tenant_id: String,
    pub sync_type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTriggerSyncResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InventoryGetHistoryRequest {
    pub sku: String,
    pub warehouse_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InventoryGetHistoryResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DashboardsSubscribeLiveRequest {
    pub dashboard_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DashboardsSubscribeLiveResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsRunAdhocQueryRequest {
    pub dataset: String,
    pub group_by: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsRunAdhocQueryResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ExportsStartFlightStreamRequest {
    pub table: String,
    pub format: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ExportsStartFlightStreamResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsCreateTransformationRequest {
    pub name: String,
    pub sql_template: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsCreateTransformationResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsDefineCubeRequest {
    pub dimensions: Vec<String>,
    pub metrics: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsDefineCubeResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct WarehouseProvisionRequest {
    pub region: String,
    pub isolation_level: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct WarehouseProvisionResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MlGetFeaturesRequest {
    pub entity_id: String,
    pub features: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MlGetFeaturesResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EventsRegisterSchemaRequestSchemaPropertiesWeight {
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EventsRegisterSchemaRequestSchemaProperties {
    pub weight: EventsRegisterSchemaRequestSchemaPropertiesWeight,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EventsRegisterSchemaRequestSchema {
    #[serde(rename = "type")]
    pub r#type: String,
    pub properties: EventsRegisterSchemaRequestSchemaProperties,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EventsRegisterSchemaRequest {
    pub event_type: String,
    pub schema: EventsRegisterSchemaRequestSchema,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EventsRegisterSchemaResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTraceLineageRequest {
    pub field: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTraceLineageResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsExecuteQueryRequest {
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsExecuteQueryResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ExportsToParquetRequest {
    pub table: String,
    pub destination_s3: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ExportsToParquetResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceSetRetentionPolicyRequest {
    pub policy: String,
    pub days_retained: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceSetRetentionPolicyResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsDetectAnomaliesRequest {
    pub metric: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsDetectAnomaliesResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataQualityStartScanRequest {
    pub table: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataQualityStartScanResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SecurityEncryptColumnRequest {
    pub table: String,
    pub column: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SecurityEncryptColumnResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FederationRunQueryRequest {
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FederationRunQueryResponse {
    pub id: String,
    pub status: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogSemanticSearchRequest {
    pub query: String,
    pub limit: Option<i32>,
    pub min_score: Option<f64>,
    pub category_filter: Option<String>,
    pub filters: Option<std::collections::HashMap<String, String>>,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogSemanticSearchResponse {
    pub query_id: String,
    pub total: i64,
    pub results: Vec<crate::handlers::missing_models::CatalogSearchResultEnhanced>,
    pub execution_time_ms: i64,
    pub model_version: String,
    pub cached: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsQueryWithCostAwarenessRequest {
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsQueryWithCostAwarenessResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComputeDeployFunctionRequest {
    pub name: String,
    pub wasm_base64: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComputeDeployFunctionResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersGetTraceRequest {
    pub order_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersGetTraceResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SegmentsEvaluateCustomerRequest {
    pub customer_id: String,
    pub events: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SegmentsEvaluateCustomerResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetHierarchyRequest {
    pub account_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetHierarchyResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InsightsGetBenchmarkRequest {
    pub metric: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InsightsGetBenchmarkResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IngestSyncErpRequestPayload {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IngestSyncErpRequest {
    pub idempotency_key: String,
    pub payload: IngestSyncErpRequestPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IngestSyncErpResponse {
    pub id: String,
    pub status: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CrmScoreLeadRequest {
    pub lead_id: String,
    pub company_domain: Option<String>,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CrmScoreLeadResponse {
    pub lead_id: String,
    pub lead_score: f64,
    pub probability: f64,
    pub score_components: Vec<crate::handlers::missing_models::ScoreComponent>,
    pub qualification_status: String,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ReportsGenerateRequest {
    pub report_type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ReportsGenerateResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct VaultTokenizeRequest {
    pub sensitive_data: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct VaultTokenizeResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FinanceRecordLedgerEntryRequest {
    pub amount: String,
    pub currency: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FinanceRecordLedgerEntryResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataIngestEventsRequestPayload {
    pub quote_id: String,
    pub value: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataIngestEventsRequest {
    pub tenant_id: String,
    pub event_type: String,
    pub payload: DataIngestEventsRequestPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataIngestEventsResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsQueryViewRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsQueryViewResponseDataItem {
    pub tenant_id: String,
    pub total_gmv: i32,
    pub order_count: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsQueryViewResponse {
    pub data: Vec<AnalyticsQueryViewResponseDataItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataLakeScheduleExportRequest {
    pub dataset: String,
    pub format: String,
    pub destination: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataLakeScheduleExportResponse {
    pub export_id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredRequestSamplePayloadItem {
    pub sku: String,
    pub new_spec: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredRequest {
    pub entity: String,
    pub sample_payloads: Vec<SchemaGetInferredRequestSamplePayloadItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredResponseInferredSchemaPropertiesNewSpec {
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredResponseInferredSchemaProperties {
    pub new_spec: SchemaGetInferredResponseInferredSchemaPropertiesNewSpec,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredResponseInferredSchema {
    #[serde(rename = "type")]
    pub r#type: String,
    pub properties: SchemaGetInferredResponseInferredSchemaProperties,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaGetInferredResponse {
    pub inferred_schema: SchemaGetInferredResponseInferredSchema,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct QuotasCheckStatusRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct QuotasCheckStatusResponse {
    pub tenant_id: String,
    pub limit: i32,
    pub remaining: i32,
    pub reset_at: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataStartCleansingJobRequest {
    pub target_table: String,
    pub similarity_threshold: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataStartCleansingJobResponse {
    pub job_id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TransactionsGetAuditTrailRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TransactionsGetAuditTrailResponseEventItem {
    #[serde(rename = "type")]
    pub r#type: String,
    pub timestamp: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct TransactionsGetAuditTrailResponse {
    pub transaction_id: String,
    pub events: Vec<TransactionsGetAuditTrailResponseEventItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct StreamsSubscribeCartsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct StreamsSubscribeCartsResponse {
    pub active_carts: i32,
    pub potential_gmv: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetPerformanceInsightsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetPerformanceInsightsResponseRecommendationItem {
    pub action: String,
    pub target: String,
    pub impact: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetPerformanceInsightsResponse {
    pub recommendations: Vec<DataGetPerformanceInsightsResponseRecommendationItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataCheckReplicationLagRequest {
    pub region: String,
    pub payload: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataCheckReplicationLagResponse {
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EtlExecutePipelineRequestMapping {
    pub erp_sku: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EtlExecutePipelineRequest {
    pub pipeline_id: String,
    pub source: String,
    pub mapping: EtlExecutePipelineRequestMapping,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EtlExecutePipelineResponse {
    pub execution_id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataDownloadArrowStreamRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetAnomaliesRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetAnomaliesResponseAnomalieItem {
    pub timestamp: String,
    pub expected: i32,
    pub actual: i32,
    pub severity: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetAnomaliesResponse {
    pub anomalies: Vec<AnalyticsGetAnomaliesResponseAnomalieItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SagasStartCheckoutRequest {
    pub cart_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SagasStartCheckoutResponse {
    pub saga_id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InventoryGetForecastRequest {
    pub sku: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InventoryGetForecastResponse {
    pub predicted_exhaustion_date: String,
    pub recommended_reorder_qty: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceRunDiscoveryRequestPayload {
    pub name: String,
    pub email: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceRunDiscoveryRequest {
    pub payload: ComplianceRunDiscoveryRequestPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceRunDiscoveryResponseMaskedPayload {
    pub name: String,
    pub email: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ComplianceRunDiscoveryResponse {
    pub masked_payload: ComplianceRunDiscoveryResponseMaskedPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IdentityResolveBuyerRequest {
    pub email: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct IdentityResolveBuyerResponse {
    pub master_account_id: String,
    pub subsidiary_tier: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsStreamMarginsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsStreamMarginsResponse {
    pub average_margin: String,
    pub lowest_margin_sku: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct BillingGetUsageMetricsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct BillingGetUsageMetricsResponse {
    pub compute_ms: i32,
    pub storage_bytes: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetReportRequest {
    pub tenant_id: String,
    pub report_type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetReportResponse {
    pub status: String,
    pub estimated_ready_ms: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsExecuteZeroCopyQueryRequest {
    pub tenant_id: String,
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsExecuteZeroCopyQueryResponseDataItem {
    pub sum: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsExecuteZeroCopyQueryResponse {
    pub data: Vec<AnalyticsExecuteZeroCopyQueryResponseDataItem>,
    pub latency_ms: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetCDCStatusRequest {
    pub tenant_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetCDCStatusResponse {
    pub lag_ms: i32,
    pub events_processed: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataExecuteFederatedQueryRequest {
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataExecuteFederatedQueryResponseResultItem {
    pub id: String,
    pub erp_status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataExecuteFederatedQueryResponse {
    pub results: Vec<DataExecuteFederatedQueryResponseResultItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataSetETLRoutingRuleRequest {
    pub tenant_id: String,
    pub priority: String,
    pub max_tps: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataSetETLRoutingRuleResponse {
    pub status: String,
    pub rule_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaAddFieldRequestAddFieldItem {
    pub name: String,
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaAddFieldRequest {
    pub tenant_id: String,
    pub entity: String,
    pub add_fields: Vec<SchemaAddFieldRequestAddFieldItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SchemaAddFieldResponse {
    pub status: String,
    pub job_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataDeployAggregationViewRequest {
    pub tenant_id: String,
    pub view_name: String,
    pub wasm_bytecode: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataDeployAggregationViewResponse {
    pub status: String,
    pub view_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersGetHistoryResponseHistoryItem {
    pub event: String,
    pub timestamp: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersGetHistoryResponse {
    pub order_id: String,
    pub history: Vec<OrdersGetHistoryResponseHistoryItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataSetResidencyPolicyRequest {
    pub tenant_id: String,
    pub region: String,
    pub strict_enforcement: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataSetResidencyPolicyResponse {
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTokenizePayloadRequestPayload {
    pub email: String,
    pub amount: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTokenizePayloadRequest {
    pub tenant_id: String,
    pub fields: Vec<String>,
    pub payload: DataTokenizePayloadRequestPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTokenizePayloadResponseTokenizedPayload {
    pub email: String,
    pub amount: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTokenizePayloadResponse {
    pub tokenized_payload: DataTokenizePayloadResponseTokenizedPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SystemGetOutboxMetricsResponse {
    pub pending_messages: i32,
    pub oldest_message_age_ms: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MonitoringGetActiveAnomaliesResponseAnomalieItem {
    pub metric: String,
    pub deviation: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MonitoringGetActiveAnomaliesResponse {
    pub anomalies: Vec<MonitoringGetActiveAnomaliesResponseAnomalieItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTriggerArchivalRequest {
    pub tenant_id: String,
    pub older_than_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataTriggerArchivalResponse {
    pub status: String,
    pub job_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CleanRoomExecuteQueryRequest {
    pub room_id: String,
    pub query: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CleanRoomExecuteQueryResponse {
    pub result: i32,
    pub privacy_budget_remaining: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FraudGetRealTimeFeaturesRequest {
    pub ip_address: String,
    pub customer_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FraudGetRealTimeFeaturesResponseFeatures {
    pub orders_last_5m: i32,
    pub avg_ticket_size: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct FraudGetRealTimeFeaturesResponse {
    pub features: FraudGetRealTimeFeaturesResponseFeatures,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InfrastructureGetShardStatusRequest {
    pub tenant_id: String,
    pub target_node: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InfrastructureGetShardStatusResponse {
    pub status: String,
    pub estimated_duration_sec: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeSyncOfflineMutationsRequestOfflineMutationItemPayload {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeSyncOfflineMutationsRequestOfflineMutationItem {
    pub action: String,
    pub payload: EdgeSyncOfflineMutationsRequestOfflineMutationItemPayload,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeSyncOfflineMutationsRequest {
    pub tenant_id: String,
    pub device_id: String,
    pub offline_mutations: Vec<EdgeSyncOfflineMutationsRequestOfflineMutationItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct EdgeSyncOfflineMutationsResponse {
    pub status: String,
    pub conflicts: Vec<serde_json::Value>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthGetChurnScoresRequest {
    pub threshold: f64,
    pub limit: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthGetChurnScoresResponseAccountItem {
    pub account_id: String,
    pub churn_probability: f64,
    pub risk_factors: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthGetChurnScoresResponse {
    pub accounts: Vec<GrowthGetChurnScoresResponseAccountItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingEvaluateCartDiscountsRequestCartItemItem {
    pub product_id: String,
    pub quantity: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingEvaluateCartDiscountsRequest {
    pub cart_items: Vec<PricingEvaluateCartDiscountsRequestCartItemItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingEvaluateCartDiscountsResponseDiscountsAppliedItem {
    pub product_id: String,
    pub discount_percentage: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingEvaluateCartDiscountsResponse {
    pub discounts_applied: Vec<PricingEvaluateCartDiscountsResponseDiscountsAppliedItem>,
    pub new_total: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthGetRFMScoreRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthGetRFMScoreResponse {
    pub recency_score: i32,
    pub frequency_score: i32,
    pub monetary_score: i32,
    pub segment: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CampaignsTriggerRecoveryRequest {
    pub cart_id: String,
    pub channels: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CampaignsTriggerRecoveryResponse {
    pub status: String,
    pub workflow_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct QuotesProposeTermsRequest {
    pub quote_id: String,
    pub proposed_discount_pct: f64,
    pub message: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct QuotesProposeTermsResponse {
    pub quote_state: String,
    pub revision: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RepsGetNextBestActionsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RepsGetNextBestActionsResponseActionItem {
    pub account_id: String,
    pub action_type: String,
    pub reason: String,
    pub suggested_product: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RepsGetNextBestActionsResponse {
    pub actions: Vec<RepsGetNextBestActionsResponseActionItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AbmGetAccountIntentRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AbmGetAccountIntentResponse {
    pub account_intent_score: i32,
    pub active_users: i32,
    pub top_engaged_categories: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CampaignsGenerateAIContentRequest {
    pub product_ids: Vec<String>,
    pub tone: String,
    pub segment_name: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CampaignsGenerateAIContentResponse {
    pub subject_lines: Vec<String>,
    pub body_html: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ContractsGetSkuPriceRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct ContractsGetSkuPriceResponse {
    pub contract_id: String,
    pub sku: String,
    pub contract_price: i32,
    pub valid_until: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetAccountCLVRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetAccountCLVResponse {
    pub historical_ltv: i32,
    pub predicted_12m_value: i32,
    pub confidence_interval: Vec<i32>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SubscriptionsCreateRequestItemItem {
    pub sku: String,
    pub qty: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SubscriptionsCreateRequest {
    pub account_id: String,
    pub items: Vec<SubscriptionsCreateRequestItemItem>,
    pub interval_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SubscriptionsCreateResponse {
    pub subscription_id: String,
    pub next_billing_date: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SurveysSubmitNPSRequest {
    pub order_id: String,
    pub score: i32,
    pub feedback: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SurveysSubmitNPSResponse {
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CommissionsGetMonthlyEarningsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CommissionsGetMonthlyEarningsResponseTransactionItem {
    pub order_id: String,
    pub commission: i32,
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CommissionsGetMonthlyEarningsResponse {
    pub total_earned: f64,
    pub transactions: Vec<CommissionsGetMonthlyEarningsResponseTransactionItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PromotionsGetGeoPromosRequest {
    pub ip_address: String,
    pub cart_value: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PromotionsGetGeoPromosResponse {
    pub eligible_promotions: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetHierarchySpendRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetHierarchySpendResponseChildAccountItem {
    pub account_id: String,
    pub spend: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetHierarchySpendResponse {
    pub total_aggregated_spend: i32,
    pub child_accounts: Vec<AccountsGetHierarchySpendResponseChildAccountItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CdpResolveIdentityRequest {
    pub cookie_id: String,
    pub email: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CdpResolveIdentityResponse {
    pub resolved_profile_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingGetDynamicPriceRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingGetDynamicPriceResponse {
    pub current_price: i32,
    pub adjustment_factor: f64,
    pub reason: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AffiliatesTrackVisitRequest {
    pub ref_code: String,
    pub session_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AffiliatesTrackVisitResponse {
    pub cookie_set: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetRetentionMatrixRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGetRetentionMatrixResponse {
    pub cohort_size: i32,
    pub month_1_retention_pct: i32,
    pub month_2_retention_pct: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RecommendationsGetCrossSellsRequest {
    pub cart_items: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RecommendationsGetCrossSellsResponseSuggestionItem {
    pub sku: String,
    pub confidence: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct RecommendationsGetCrossSellsResponse {
    pub suggestions: Vec<RecommendationsGetCrossSellsResponseSuggestionItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetActivityFeedRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetActivityFeedResponseEventItem {
    #[serde(rename = "type")]
    pub r#type: String,
    pub date: String,
    pub details: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsGetActivityFeedResponse {
    pub events: Vec<AccountsGetActivityFeedResponseEventItem>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MarketingCheckEmailSuppressionRequest {
    pub email: String,
    pub event: String,
    #[serde(rename = "type")]
    pub r#type: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsUpdatePreferencesRequest {
    pub marketing_opt_in: bool,
    pub categories_of_interest: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AccountsUpdatePreferencesResponse {
    pub status: String,
    pub synced_to_cdp: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct LoyaltyCreateTierRequest {
    pub tier_name: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct LoyaltyCreateTierResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersScheduleReplenishmentRequest {
    pub frequency_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersScheduleReplenishmentResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingCreateVolumeRuleRequest {
    pub min_quantity: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingCreateVolumeRuleResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTrackQuoteConversionRequest {
    pub date_range: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTrackQuoteConversionResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SegmentsBuildClickstreamRequest {
    pub behavior_rule: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SegmentsBuildClickstreamResponse {
    pub id: String,
    pub status: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CatalogGetCrossSellsResponse {
    pub product_id: String,
    pub recommendations: Vec<crate::handlers::missing_models::CrossSellItem>,
    pub total: i32,
    pub strategy: String,
    pub cached: bool,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CrmCalculateLeadScoreResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGenerateRfmClustersRequest {
    pub cluster_count: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsGenerateRfmClustersResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersSendApprovalNudgeRequest {
    pub order_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersSendApprovalNudgeResponse {
    pub id: String,
    pub status: String,
}
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CrmSetupContractAlertRequest {
    pub contract_id: String,
    pub alert_type: String,
    pub threshold: f64,
    pub days_warning: Option<i32>,
    pub frequency: String,
    pub notification_channels: Vec<String>,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTrackLtvCohortRequest {
    pub cohort_month: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct AnalyticsTrackLtvCohortResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PromotionsSetBudgetCapRequest {
    pub max_spend: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PromotionsSetBudgetCapResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthTrackReferralRequest {
    pub referrer_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthTrackReferralResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthLaunchCampaignRequest {
    pub campaign_name: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct CrmTriggerSyncResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthBuildFormRequest {
    pub form_schema: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthBuildFormResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthUpdateAffiliateLedgerRequest {
    pub commission_rate: f64,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthUpdateAffiliateLedgerResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthScheduleReviewRequest {
    pub delay_days: i32,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthScheduleReviewResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthDistributeTicketRequest {
    pub event_id: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct GrowthDistributeTicketResponse {
    pub id: String,
    pub status: String,
}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct InsightsGetCrossSellOpportunitiesRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct PricingGetDynamicQuoteRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SearchSemanticSearchRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataDownloadArrowStreamResponse {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct OrdersGetHistoryRequest { pub order_id: String, }
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct SystemGetOutboxMetricsRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MonitoringGetActiveAnomaliesRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetLineageRequest {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct DataGetLineageResponse {}
#[derive(Serialize, Deserialize, Debug, Clone, utoipa::ToSchema)]
pub struct MarketingCheckEmailSuppressionResponse {}
