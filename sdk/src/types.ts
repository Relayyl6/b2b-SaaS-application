// Auto-generated types

export interface AiSemanticSearchRequest {
  query: string;
  limit: number;
}

export interface AiSemanticSearchResponse {
  results: {
  product_id: string;
  score: number;
}[];
  model_version: string;
}

export interface AiGetDynamicPriceRequest {
  product_id: string;
  buyer_context_id: string;
}

export interface AiGetDynamicPriceResponse {
  recommended_price: number;
  confidence: number;
  margin_impact: number;
}

export interface AiGetInventoryForecastRequest {
  sku: string;
  horizon_days: number;
}

export interface AiGetInventoryForecastResponse {
  forecasted_demand: number;
  confidence_interval: any[];
  confidence: number;
}

export interface AiSendChatMessageRequest {
  session_id: string;
  message: string;
}

export interface AiSendChatMessageResponse {
  reply: string;
  citations: any[];
}

export interface AiSpawnProcurementAgentRequest {
  rfq_id: string;
  target_price: number;
}

export interface AiSpawnProcurementAgentResponse {
  agent_id: string;
  status: string;
  current_best_offer: number;
}

export interface AiEvaluateFraudRiskRequest {
  order_id: string;
  ip_address: string;
}

export interface AiEvaluateFraudRiskResponse {
  fraud_score: number;
  risk_level: string;
  confidence: number;
}

export interface AiParseDocumentRequest {
  document_url: string;
}

export interface AiParseDocumentResponse {
  extracted_data: {
  po_number: string;
  total: number;
};
  confidence: number;
}

export interface AiGenerateProductCopyRequest {
  product_name: string;
  attributes: {
  material: string;
  thread: string;
};
}

export interface AiGenerateProductCopyResponse {
  description: string;
  seo_keywords: any[];
}

export interface AiGetDemandForecastRequest {
  category_id: string;
  months_ahead: number;
}

export interface AiGetDemandForecastResponse {
  projected_sales: number;
  confidence: number;
}

export interface AiGetChurnRiskRequest {
  company_id: string;
}

export interface AiGetChurnRiskResponse {
  churn_probability: number;
  risk_factors: any[];
}

export interface AiAnalyzeContractRequest {
  contract_url: string;
}

export interface AiAnalyzeContractResponse {
  risks_found: any[];
  confidence: number;
}

export interface AiScoreImageQualityRequest {
  image_url: string;
}

export interface AiScoreImageQualityResponse {
  quality_score: number;
  issues: any[];
}

export interface AiGetRecommendationsRequest {
  product_id: string;
  user_history: any[];
}

export interface AiGetRecommendationsResponse {
  recommendations: any[];
  confidence: number;
}

export interface AiExtractOrderFromEmailRequest {
  email_body: string;
}

export interface AiExtractOrderFromEmailResponse {
  draft_order_id: string;
  line_items: {
  sku: string;
  qty: number;
}[];
  confidence: number;
}

export interface AiAnalyzeSentimentRequest {
  text: string;
}

export interface AiAnalyzeSentimentResponse {
  sentiment: string;
  severity: number;
  tags: any[];
}

export interface AiEvaluateSupplierRiskRequest {
  supplier_id: string;
}

export interface AiEvaluateSupplierRiskResponse {
  risk_score: number;
  primary_risk_factors: any[];
}

export interface AiClassifyTaxCodeRequest {
  product_name: string;
  description: string;
}

export interface AiClassifyTaxCodeResponse {
  suggested_tax_code: string;
  confidence: number;
}

export interface AiChatWithSalesAgentRequest {
  query: string;
}

export interface AiChatWithSalesAgentResponse {
  agent_response: string;
  product_ids: any[];
}

export interface AiDetectDefectsRequest {
  image_data: string;
}

export interface AiDetectDefectsResponse {
  is_defective: boolean;
  defect_type: string;
  confidence: number;
}

export interface AiGetExperimentVariantRequest {
  experiment_id: string;
  user_id: string;
}

export interface AiGetExperimentVariantResponse {
  assigned_variant: string;
}

export interface AiDeploySwarmRequest {
  workflow_type: string;
  trigger_event: string;
  order_id: string;
}

export interface AiDeploySwarmResponse {
  swarm_id: string;
  status: string;
  active_agents: number;
}

export interface AiParticipateInFederatedLearningRequest {
  model_id: string;
  encrypted_gradients: string;
}

export interface AiParticipateInFederatedLearningResponse {
  status: string;
  aggregation_round: number;
}

export interface AiGetVendorMatchesRequest {
}

export interface AiGetVendorMatchesResponse {
  recommended_vendors: {
  vendor_id: string;
  match_score: number;
  reason: string;
}[];
}

export interface VoiceStreamCommandsRequest {
  sku: string;
  competitor_url: string;
}

export interface VoiceStreamCommandsResponse {
  competitor_price: number;
  our_adjusted_price: number;
}

export interface CustomersRecalculateSegmentsRequest {
  tenant_id: string;
}

export interface CustomersRecalculateSegmentsResponse {
  clusters_updated: number;
  total_customers_processed: number;
}

export interface EdgeLoadModelRequest {
  model_type: string;
  device_id: string;
}

export interface EdgeLoadModelResponse {
  download_url: string;
  version: string;
}

export interface EdgeSyncOfflineMutationsRequest {
  tenant_id: string;
  device_id: string;
  offline_mutations: {
  action: string;
  payload: {
};
}[];
}

export interface EdgeSyncOfflineMutationsResponse {
  status: string;
  conflicts: any[];
}

export interface DigitalTwinRunSimulationRequest {
  scenario: string;
  location: string;
  duration_days: number;
}

export interface DigitalTwinRunSimulationResponse {
  simulation_id: string;
  impact_score: number;
  at_risk_orders: number;
}

export interface CatalogGenerate3DAssetRequest {
  product_id: string;
  source_images: any[];
}

export interface CatalogGenerate3DAssetResponse {
  job_id: string;
  status: string;
}

export interface CatalogAutoTagImageRequest {
  image_url: string;
  possible_categories: any[];
}

export interface CatalogAutoTagImageResponse {
  predicted_category: string;
  confidence: number;
  attributes: {
  material: string;
  type: string;
};
}

export interface CatalogSemanticSearchRequest {
  query: string;
}

export interface CatalogSemanticSearchResponse {
  id: string;
  status: string;
}

export interface CatalogConfigurePartitioningRequest {
  tenant_id: string;
  strategy: string;
  partitions: number;
}

export interface CatalogConfigurePartitioningResponse {
  status: string;
}

export interface CatalogGetCrossSellsRequest {
  product_id: string;
}

export interface CatalogGetCrossSellsResponse {
  id: string;
  status: string;
}

export interface CatalogBuildPersonalizedIndexRequest {
  buyer_group: string;
}

export interface CatalogBuildPersonalizedIndexResponse {
  id: string;
  status: string;
}

export interface CatalogCreateSkuRequest {
  sku: string;
  name: string;
  brand_id: string;
}

export interface CatalogCreateSkuResponse {
  id: string;
  status: string;
}

export interface CatalogGenerateTagsRequest {
  product_id: string;
  description: string;
}

export interface CatalogGenerateTagsResponse {
  tags: any[];
}

export interface CatalogGetCategoryTreeRequest { [key: string]: any }

export interface CatalogGetCategoryTreeResponse {
  id: string;
  children: {
  id: string;
  children: any[];
}[];
}

export interface CatalogGenerateVariantsRequest {
  base_product_id: string;
  attributes: {
  color: any[];
  size: any[];
};
}

export interface CatalogGenerateVariantsResponse {
  generated_count: number;
  status: string;
}

export interface CatalogValidateBulkOrderRequest { [key: string]: any }

export interface CatalogValidateBulkOrderResponse {
  valid: boolean;
  errors: {
  sku: string;
  error: string;
}[];
}

export interface CatalogNormalizeSupplierDataRequest {
  supplier_id: string;
  raw_file_url: string;
  mapping_rules: {
  title: string;
  price: string;
};
}

export interface CatalogNormalizeSupplierDataResponse {
  normalized_rows: number;
  failed_rows: number;
}

export interface CatalogCreateBundleRequest {
  bundle_name: string;
  components: {
  sku: string;
  required: boolean;
}[];
}

export interface CatalogCreateBundleResponse {
  bundle_id: string;
  status: string;
}

export interface CatalogSyndicateProductRequest {
  parent_sku_id: string;
  target_tenant_ids: any[];
}

export interface CatalogSyndicateProductResponse {
  status: string;
}

export interface CatalogOptimizeSeoRequest {
  sku_id: string;
  keywords: any[];
}

export interface CatalogOptimizeSeoResponse {
  meta_title: string;
  meta_description: string;
}

export interface CatalogTransitionLifecycleRequest {
  sku_id: string;
  action: string;
}

export interface CatalogTransitionLifecycleResponse {
  new_state: string;
  status: string;
}

export interface CatalogRequestTranslationRequest {
  sku_id: string;
  target_languages: any[];
}

export interface CatalogRequestTranslationResponse {
  status: string;
  job_id: string;
}

export interface CatalogGetRelatedProductsRequest { [key: string]: any }

export interface CatalogGetRelatedProductsResponse {
  required_accessories: any[];
  up_sells: any[];
}

export interface CatalogValidateSpecsRequest {
  category_id: string;
  attributes: {
  weight_kg: string;
  voltage: number;
};
}

export interface CatalogValidateSpecsResponse {
  valid: boolean;
}

export interface CatalogPublishVersionRequest {
  version_id: string;
  activate_at: string;
}

export interface CatalogPublishVersionResponse {
  status: string;
}

export interface CatalogGetBundleAvailabilityRequest { [key: string]: any }

export interface CatalogGetBundleAvailabilityResponse {
  bundle_sku: string;
  available_qty: number;
  limiting_component: string;
}

export interface CatalogConvertUomRequest {
  sku: string;
  qty: number;
  from_uom: string;
  to_uom: string;
}

export interface CatalogConvertUomResponse {
  converted_qty: string;
  base_unit: string;
}

export interface CatalogUploadImageRequest { [key: string]: any }

export interface CatalogUploadImageResponse {
  original_url: string;
  variants: {
  thumb: string;
  large: string;
};
}

export interface CatalogVectorSearchRequest { [key: string]: any }

export interface CatalogVectorSearchResponse {
  suggestions: {
  sku: string;
  name: string;
  score: number;
}[];
}

export interface CatalogGetRelationshipsRequest { [key: string]: any }

export interface CatalogGetRelationshipsResponse {
  sku: string;
  related: {
  sku: string;
  relationship: string;
}[];
}

export interface CatalogEvaluateMoqRequest {
  sku: string;
  customer_tier: string;
}

export interface CatalogEvaluateMoqResponse {
  sku: string;
  required_moq: number;
  rationale: string;
}

export interface CatalogSetVisibilityRuleRequest {
  customer_group_id: string;
  action: string;
  brand: string;
}

export interface CatalogSetVisibilityRuleResponse {
  status: string;
}

export interface CatalogUploadBulkCsvRequest { [key: string]: any }

export interface CatalogUploadBulkCsvResponse {
  job_id: string;
  status: string;
}

export interface InsightsGetCrossSellOpportunitiesRequest { [key: string]: any }

export interface InsightsGetCrossSellOpportunitiesResponse {
  company_id: string;
  recommended_cross_sells: {
  product_id: string;
  probability: number;
  reason: string;
}[];
}

export interface InsightsGetBenchmarkRequest {
  metric: string;
}

export interface InsightsGetBenchmarkResponse {
  id: string;
  status: string;
}

export interface SalesParseRFPRequest {
  rfp_document_url: string;
}

export interface SalesParseRFPResponse {
  rfp_id: string;
  extracted_line_items: number;
  matched_skus: number;
}

export interface ProcurementConfigureBotRequest {
  sku: string;
  min_threshold: number;
  target_level: number;
  approved_suppliers: any[];
}

export interface ProcurementConfigureBotResponse {
  bot_id: string;
  status: string;
}

export interface ContractsSubmitRedlinesRequest {
  draft_contract_id: string;
  client_redlines: string;
}

export interface ContractsSubmitRedlinesResponse {
  updated_contract_url: string;
  risk_analysis: string;
}

export interface ContractsGetSkuPriceRequest {
}

export interface ContractsGetSkuPriceResponse {
  contract_id: string;
  sku: string;
  contract_price: number;
  valid_until: string;
}

export interface PricingGetDynamicQuoteRequest { [key: string]: any }

export interface PricingGetDynamicQuoteResponse {
  sku: string;
  recommended_price: number;
  confidence_interval: any[];
}

export interface PricingEvaluateCartDiscountsRequest {
  cart_items: {
  product_id: string;
  quantity: number;
}[];
}

export interface PricingEvaluateCartDiscountsResponse {
  discounts_applied: {
  product_id: string;
  discount_percentage: number;
}[];
  new_total: number;
}

export interface PricingGetDynamicPriceRequest {
}

export interface PricingGetDynamicPriceResponse {
  current_price: number;
  adjustment_factor: number;
  reason: string;
}

export interface PricingCreateVolumeRuleRequest {
  min_quantity: number;
}

export interface PricingCreateVolumeRuleResponse {
  id: string;
  status: string;
}

export interface PricingEvaluateCartRequest {
  account_id: string;
  cart_items: {
  sku_id: string;
  qty: number;
}[];
}

export interface PricingEvaluateCartResponse {
  total_discount: number;
  final_price: number;
}

export interface PricingSyncPricelistsRequest {
  base_currency: string;
  target_currencies: any[];
  exchange_rates: {
  EUR: number;
  GBP: number;
};
}

export interface PricingSyncPricelistsResponse {
  synced_lists: number;
  status: string;
}

export interface PricingGetVolumeTiersRequest { [key: string]: any }

export interface PricingGetVolumeTiersResponse {
  tiers: {
  min_qty: number;
  price: number;
}[];
}

export interface PricingGetSuggestionsRequest { [key: string]: any }

export interface PricingGetSuggestionsResponse {
  sku: string;
  current_price: string;
  suggested_price: string;
  confidence_score: number;
  rationale: string;
}

export interface FraudEvaluateTransactionRequest {
  transaction_id: string;
  amount: number;
  buyer_ip: string;
}

export interface FraudEvaluateTransactionResponse {
  risk_score: number;
  action: string;
  reasons: any[];
}

export interface FraudGetRealTimeFeaturesRequest {
  ip_address: string;
  customer_id: string;
}

export interface FraudGetRealTimeFeaturesResponse {
  features: {
  orders_last_5m: number;
  avg_ticket_size: number;
};
}

export interface IotLogTelemetryRequest {
  device_id: string;
  vibration_hz: number;
  temp_c: number;
}

export interface IotLogTelemetryResponse {
  status: string;
  maintenance_required: boolean;
  predicted_failure_days: number;
}

export interface SearchSemanticSearchRequest { [key: string]: any }

export interface SearchSemanticSearchResponse {
  query: string;
  results: {
  product_id: string;
  name: string;
  score: number;
}[];
}

export interface TaxCalculateRequest {
  buyer_vat_id: string;
  shipping_address: {
  country: string;
};
  items: {
  sku: string;
  amount: number;
}[];
}

export interface TaxCalculateResponse {
  total_tax: number;
  reason: string;
}

export interface AnalyticsTriggerSyncRequest {
  tenant_id: string;
  sync_type: string;
}

export interface AnalyticsTriggerSyncResponse {
  id: string;
  status: string;
}

export interface AnalyticsRunAdhocQueryRequest {
  dataset: string;
  group_by: any[];
}

export interface AnalyticsRunAdhocQueryResponse {
  id: string;
  status: string;
}

export interface AnalyticsCreateTransformationRequest {
  name: string;
  sql_template: string;
}

export interface AnalyticsCreateTransformationResponse {
  id: string;
  status: string;
}

export interface AnalyticsDefineCubeRequest {
  dimensions: any[];
  metrics: any[];
}

export interface AnalyticsDefineCubeResponse {
  id: string;
  status: string;
}

export interface AnalyticsExecuteQueryRequest {
  query: string;
}

export interface AnalyticsExecuteQueryResponse {
  id: string;
  status: string;
}

export interface AnalyticsDetectAnomaliesRequest {
  metric: string;
}

export interface AnalyticsDetectAnomaliesResponse {
  id: string;
  status: string;
}

export interface AnalyticsQueryWithCostAwarenessRequest {
  query: string;
}

export interface AnalyticsQueryWithCostAwarenessResponse {
  id: string;
  status: string;
}

export interface AnalyticsQueryViewRequest {
}

export interface AnalyticsQueryViewResponse {
  data: {
  tenant_id: string;
  total_gmv: number;
  order_count: number;
}[];
}

export interface AnalyticsGetAnomaliesRequest {
}

export interface AnalyticsGetAnomaliesResponse {
  anomalies: {
  timestamp: string;
  expected: number;
  actual: number;
  severity: string;
}[];
}

export interface AnalyticsStreamMarginsRequest {
}

export interface AnalyticsStreamMarginsResponse {
  average_margin: string;
  lowest_margin_sku: string;
}

export interface AnalyticsGetReportRequest {
  tenant_id: string;
  report_type: string;
}

export interface AnalyticsGetReportResponse {
  status: string;
  estimated_ready_ms: number;
}

export interface AnalyticsExecuteZeroCopyQueryRequest {
  tenant_id: string;
  query: string;
}

export interface AnalyticsExecuteZeroCopyQueryResponse {
  data: {
  sum: number;
}[];
  latency_ms: number;
}

export interface AnalyticsGetAccountCLVRequest {
}

export interface AnalyticsGetAccountCLVResponse {
  historical_ltv: number;
  predicted_12m_value: number;
  confidence_interval: any[];
}

export interface AnalyticsGetRetentionMatrixRequest {
}

export interface AnalyticsGetRetentionMatrixResponse {
  cohort_size: number;
  month_1_retention_pct: number;
  month_2_retention_pct: number;
}

export interface AnalyticsTrackQuoteConversionRequest {
  date_range: string;
}

export interface AnalyticsTrackQuoteConversionResponse {
  id: string;
  status: string;
}

export interface AnalyticsGenerateRfmClustersRequest {
  cluster_count: number;
}

export interface AnalyticsGenerateRfmClustersResponse {
  id: string;
  status: string;
}

export interface AnalyticsTrackLtvCohortRequest {
  cohort_month: string;
}

export interface AnalyticsTrackLtvCohortResponse {
  id: string;
  status: string;
}

export interface InventoryGetHistoryRequest {
  sku: string;
  warehouse_id: string;
}

export interface InventoryGetHistoryResponse {
  id: string;
  status: string;
}

export interface InventoryGetForecastRequest {
  sku: string;
}

export interface InventoryGetForecastResponse {
  predicted_exhaustion_date: string;
  recommended_reorder_qty: number;
}

export interface InventoryLockStockRequest {
  sku_id: string;
  warehouse_id: string;
  quantity: number;
  lock_duration_sec: number;
}

export interface InventoryLockStockResponse {
  lock_id: string;
  status: string;
}

export interface InventoryIngestFromUrlRequest {
  file_url: string;
}

export interface InventoryIngestFromUrlResponse {
  job_id: string;
  status: string;
}

export interface InventoryGetPredictiveAlertsRequest { [key: string]: any }

export interface InventoryGetPredictiveAlertsResponse {
  alerts: {
  sku: string;
  predicted_stockout_days: number;
  confidence: number;
}[];
}

export interface InventoryGetSnapshotRequest { [key: string]: any }

export interface InventoryGetSnapshotResponse {
  sku_id: string;
  stock_level_at_date: number;
}

export interface InventoryAllocateBackorderRequest {
  order_id: string;
  sku: string;
  requested_qty: number;
  available_qty: number;
}

export interface InventoryAllocateBackorderResponse {
  fulfilled: number;
  backordered: number;
}

export interface InventoryReserveStockRequest {
  cart_id: string;
  sku: string;
  qty: number;
}

export interface InventoryReserveStockResponse {
  status: string;
  expires_in_sec: number;
}

export interface InventoryCalculateRoutingRequest {
  destination_zip: string;
  items: {
  sku: string;
  qty: number;
}[];
}

export interface InventoryCalculateRoutingResponse {
  routes: {
  warehouse: string;
  items: {
  sku: string;
  qty: number;
}[];
}[];
}

export interface InventoryGetAvailabilityRequest { [key: string]: any }

export interface InventoryGetAvailabilityResponse {
  sku: string;
  on_hand: number;
  backorder_pool: {
  available: number;
  expected_date: string;
};
}

export interface InventoryReceiveLotRequest {
  sku: string;
  lot_number: string;
  qty: number;
  expiration_date: string;
}

export interface InventoryReceiveLotResponse {
  status: string;
  lot_id: string;
}

export interface InventoryUpdateSupplierStockRequest {
  supplier_id: string;
  sku: string;
  supplier_qty: number;
}

export interface InventoryUpdateSupplierStockResponse {
  status: string;
}

export interface InventoryDispatchSerialNumberRequest {
  order_id: string;
  sku: string;
  serial_number: string;
}

export interface InventoryDispatchSerialNumberResponse {
  status: string;
  warranty_end: string;
}

export interface DashboardsSubscribeLiveRequest {
  dashboard_id: string;
}

export interface DashboardsSubscribeLiveResponse {
  id: string;
  status: string;
}

export interface ExportsStartFlightStreamRequest {
  table: string;
  format: string;
}

export interface ExportsStartFlightStreamResponse {
  id: string;
  status: string;
}

export interface ExportsToParquetRequest {
  table: string;
  destination_s3: string;
}

export interface ExportsToParquetResponse {
  id: string;
  status: string;
}

export interface WarehouseProvisionRequest {
  region: string;
  isolation_level: string;
}

export interface WarehouseProvisionResponse {
  id: string;
  status: string;
}

export interface MlGetFeaturesRequest {
  entity_id: string;
  features: any[];
}

export interface MlGetFeaturesResponse {
  id: string;
  status: string;
}

export interface EventsRegisterSchemaRequest {
  event_type: string;
  schema: {
  type: string;
  properties: {
  weight: {
  type: string;
};
};
};
}

export interface EventsRegisterSchemaResponse {
  id: string;
  status: string;
}

export interface EventsIngestRequest {
  source: string;
  event_type: string;
  data: {
  tracking: string;
};
}

export interface EventsIngestResponse {
  status: string;
}

export interface DataTraceLineageRequest {
  field: string;
}

export interface DataTraceLineageResponse {
  id: string;
  status: string;
}

export interface DataIngestEventsRequest {
  tenant_id: string;
  event_type: string;
  payload: {
  quote_id: string;
  value: number;
};
}

export interface DataIngestEventsResponse {
  id: string;
  status: string;
}

export interface DataStartCleansingJobRequest {
  target_table: string;
  similarity_threshold: number;
}

export interface DataStartCleansingJobResponse {
  job_id: string;
  status: string;
}

export interface DataGetPerformanceInsightsRequest {
}

export interface DataGetPerformanceInsightsResponse {
  recommendations: {
  action: string;
  target: string;
  impact: string;
}[];
}

export interface DataCheckReplicationLagRequest {
  region: string;
  payload: string;
}

export interface DataCheckReplicationLagResponse {
  status: string;
}

export interface DataDownloadArrowStreamRequest {
}

export interface DataDownloadArrowStreamResponse { [key: string]: any }

export interface DataGetCDCStatusRequest {
  tenant_id: string;
}

export interface DataGetCDCStatusResponse {
  lag_ms: number;
  events_processed: number;
}

export interface DataExecuteFederatedQueryRequest {
  query: string;
}

export interface DataExecuteFederatedQueryResponse {
  results: {
  id: string;
  erp_status: string;
}[];
}

export interface DataSetETLRoutingRuleRequest {
  tenant_id: string;
  priority: string;
  max_tps: number;
}

export interface DataSetETLRoutingRuleResponse {
  status: string;
  rule_id: string;
}

export interface DataDeployAggregationViewRequest {
  tenant_id: string;
  view_name: string;
  wasm_bytecode: string;
}

export interface DataDeployAggregationViewResponse {
  status: string;
  view_id: string;
}

export interface DataSetResidencyPolicyRequest {
  tenant_id: string;
  region: string;
  strict_enforcement: boolean;
}

export interface DataSetResidencyPolicyResponse {
  status: string;
}

export interface DataTokenizePayloadRequest {
  tenant_id: string;
  fields: any[];
  payload: {
  email: string;
  amount: number;
};
}

export interface DataTokenizePayloadResponse {
  tokenized_payload: {
  email: string;
  amount: number;
};
}

export interface DataTriggerArchivalRequest {
  tenant_id: string;
  older_than_days: number;
}

export interface DataTriggerArchivalResponse {
  status: string;
  job_id: string;
}

export interface DataGetLineageRequest { [key: string]: any }

export interface DataGetLineageResponse { [key: string]: any }

export interface ComplianceSetRetentionPolicyRequest {
  policy: string;
  days_retained: number;
}

export interface ComplianceSetRetentionPolicyResponse {
  id: string;
  status: string;
}

export interface ComplianceRunDiscoveryRequest {
  payload: {
  name: string;
  email: string;
};
}

export interface ComplianceRunDiscoveryResponse {
  masked_payload: {
  name: string;
  email: string;
};
}

export interface DataQualityStartScanRequest {
  table: string;
}

export interface DataQualityStartScanResponse {
  id: string;
  status: string;
}

export interface SecurityEncryptColumnRequest {
  table: string;
  column: string;
}

export interface SecurityEncryptColumnResponse {
  id: string;
  status: string;
}

export interface SecurityInitiatePqcSessionRequest {
  client_kem: string;
  client_sig: string;
}

export interface SecurityInitiatePqcSessionResponse {
  session_id: string;
  status: string;
}

export interface SecurityGetSriHashRequest {
  asset_path: string;
  version: string;
}

export interface SecurityGetSriHashResponse {
  id: string;
  hash_value: string;
  status: string;
}

export interface SecurityAddCorsOriginRequest {
  origin_url: string;
  is_active: boolean;
}

export interface SecurityAddCorsOriginResponse {
  id: string;
  status: string;
}

export interface SecurityUpdateHstsPolicyRequest {
  max_age: number;
  include_subdomains: boolean;
  preload: boolean;
}

export interface SecurityUpdateHstsPolicyResponse {
  id: string;
  status: string;
}

export interface SecurityAddEgressDomainRequest {
  domain_name: string;
  justification: string;
}

export interface SecurityAddEgressDomainResponse {
  id: string;
  status: string;
}

export interface SecurityResolveExportAnomalyRequest {
  event_id: string;
  resolution: string;
}

export interface SecurityResolveExportAnomalyResponse {
  id: string;
  status: string;
}

export interface SecurityVerifyAuditLogRequest {
  leaf_hash: string;
  proof_chain: any[];
}

export interface SecurityVerifyAuditLogResponse {
  is_valid: boolean;
  status: string;
}

export interface SecurityUpdateIamBoundaryRequest {
  aws_role_arn: string;
  policy_document: string;
}

export interface SecurityUpdateIamBoundaryResponse {
  id: string;
  status: string;
}

export interface SecurityGeneratePresignedUrlRequest {
  object_key: string;
  ttl_seconds: number;
}

export interface SecurityGeneratePresignedUrlResponse {
  url: string;
  expires_at: string;
}

export interface SecurityAddPiiMaskingRuleRequest {
  regex_pattern: string;
  entity_type: string;
  mask_char: string;
}

export interface SecurityAddPiiMaskingRuleResponse {
  id: string;
  status: string;
}

export interface SecurityVerifyEnclaveAttestationRequest {
  nonce: string;
  enclave_id: string;
}

export interface SecurityVerifyEnclaveAttestationResponse {
  id: string;
  pcr_measurements: any[];
  verified: boolean;
}

export interface SecurityLogCryptoMetricRequest {
  operation_type: string;
  execution_time_ns: number;
}

export interface SecurityLogCryptoMetricResponse {
  id: string;
  status: string;
}

export interface SecurityGenerateWsTicketRequest {
  origin: string;
  client_id: string;
}

export interface SecurityGenerateWsTicketResponse {
  nonce: string;
  expires_at: string;
}

export interface SecurityAddMtlsPinRequest {
  service_name: string;
  cert_fingerprint: string;
}

export interface SecurityAddMtlsPinResponse {
  id: string;
  status: string;
}

export interface SecurityGetComplianceStatusRequest {
  framework: string;
}

export interface SecurityGetComplianceStatusResponse {
  controls: {
  control_id: string;
  status: string;
  last_checked: string;
}[];
}

export interface SecurityTagDataClassificationRequest {
  table_name: string;
  column_name: string;
  classification_level: string;
}

export interface SecurityTagDataClassificationResponse {
  id: string;
  status: string;
}

export interface SecurityAssessVendorRiskRequest {
  vendor_name: string;
  soc2_report_url: string;
}

export interface SecurityAssessVendorRiskResponse {
  id: string;
  risk_score: number;
  status: string;
}

export interface SecurityGetTenantScoreRequest {
}

export interface SecurityGetTenantScoreResponse {
  score_value: number;
  vulnerability_count: number;
  recommendations: any[];
}

export interface SecurityRevokeEmployeeAccessRequest {
  employee_id: string;
  reason: string;
}

export interface SecurityRevokeEmployeeAccessResponse {
  id: string;
  systems_cleared: number;
  status: string;
}

export interface SecurityRotateServiceAccountRequest {
  client_id: string;
  overlap_duration_hours: number;
}

export interface SecurityRotateServiceAccountResponse {
  new_client_secret: string;
  expires_at: string;
}

export interface SecurityGetDbAuditLogsRequest {
  start_time: string;
  limit: number;
}

export interface SecurityGetDbAuditLogsResponse {
  events: {
  statement: string;
  user: string;
  time: string;
}[];
}

export interface SecurityGetVerificationReportRequest {
  target: string;
}

export interface SecurityGetVerificationReportResponse {
  status: string;
  proof_coverage: string;
  last_run: string;
}

export interface SecurityAcknowledgeEbpfAlertRequest {
  alert_id: string;
}

export interface SecurityAcknowledgeEbpfAlertResponse {
  id: string;
  status: string;
}

export interface SecuritySubmitKeyShareRequest {
  ceremony_id: string;
  participant_id: string;
  key_share_hash: string;
}

export interface SecuritySubmitKeyShareResponse {
  status: string;
  shares_remaining: number;
}

export interface SecurityRequestMpcSignatureRequest {
  message_hash: string;
  key_id: string;
}

export interface SecurityRequestMpcSignatureResponse {
  signature: string;
  participating_nodes: any[];
}

export interface SecurityGetDashboardMetricsRequest {
}

export interface SecurityGetDashboardMetricsResponse {
  waf_blocks_24h: number;
  failed_logins: number;
  active_threat_level: string;
}

export interface SecurityGetLockoutEventsRequest { [key: string]: any }

export interface SecurityGetLockoutEventsResponse {
  events: {
  user_id: string;
  action: string;
  reason: string;
}[];
}

export interface FederationRunQueryRequest {
  query: string;
}

export interface FederationRunQueryResponse {
  id: string;
  status: string;
}

export interface ComputeDeployFunctionRequest {
  name: string;
  wasm_base64: string;
}

export interface ComputeDeployFunctionResponse {
  id: string;
  status: string;
}

export interface OrdersGetTraceRequest {
  order_id: string;
}

export interface OrdersGetTraceResponse {
  id: string;
  status: string;
}

export interface OrdersGetHistoryRequest { [key: string]: any }

export interface OrdersGetHistoryResponse {
  order_id: string;
  history: {
  event: string;
  timestamp: string;
}[];
}

export interface OrdersScheduleReplenishmentRequest {
  frequency_days: number;
}

export interface OrdersScheduleReplenishmentResponse {
  id: string;
  status: string;
}

export interface OrdersSendApprovalNudgeRequest {
  order_id: string;
}

export interface OrdersSendApprovalNudgeResponse {
  id: string;
  status: string;
}

export interface OrdersUpdateStatusRequest {
  status: string;
  tracking_number: string;
}

export interface OrdersUpdateStatusResponse {
  status: string;
}

export interface SegmentsEvaluateCustomerRequest {
  customer_id: string;
  events: any[];
}

export interface SegmentsEvaluateCustomerResponse {
  id: string;
  status: string;
}

export interface SegmentsBuildClickstreamRequest {
  behavior_rule: string;
}

export interface SegmentsBuildClickstreamResponse {
  id: string;
  status: string;
}

export interface AccountsGetHierarchyRequest {
  account_id: string;
}

export interface AccountsGetHierarchyResponse {
  id: string;
  status: string;
}

export interface AccountsGetHierarchySpendRequest {
}

export interface AccountsGetHierarchySpendResponse {
  total_aggregated_spend: number;
  child_accounts: {
  account_id: string;
  spend: number;
}[];
}

export interface AccountsGetActivityFeedRequest {
}

export interface AccountsGetActivityFeedResponse {
  events: {
  type: string;
  date: string;
  details: string;
}[];
}

export interface AccountsUpdatePreferencesRequest {
  marketing_opt_in: boolean;
  categories_of_interest: any[];
}

export interface AccountsUpdatePreferencesResponse {
  status: string;
  synced_to_cdp: boolean;
}

export interface AccountsCreateBranchRequest {
  name: string;
  parent_account_id: string;
  credit_limit: number;
}

export interface AccountsCreateBranchResponse {
  id: string;
  status: string;
}

export interface IngestSyncErpRequest {
  idempotency_key: string;
  payload: {
};
}

export interface IngestSyncErpResponse {
  id: string;
  status: string;
}

export interface CrmScoreLeadRequest {
  lead_id: string;
}

export interface CrmScoreLeadResponse {
  id: string;
  status: string;
}

export interface CrmPredictChurnRequest {
  threshold_score: number;
}

export interface CrmPredictChurnResponse {
  id: string;
  status: string;
}

export interface CrmTriggerCartRecoveryRequest {
  cart_id: string;
}

export interface CrmTriggerCartRecoveryResponse {
  id: string;
  status: string;
}

export interface CrmCalculateLeadScoreRequest {
  account_id: string;
}

export interface CrmCalculateLeadScoreResponse {
  id: string;
  status: string;
}

export interface CrmSetupContractAlertRequest {
  days_warning: number;
}

export interface CrmSetupContractAlertResponse {
  id: string;
  status: string;
}

export interface CrmAdjustNetTermsRequest {
  credit_limit: number;
}

export interface CrmAdjustNetTermsResponse {
  id: string;
  status: string;
}

export interface CrmTriggerSyncRequest {
  target_crm: string;
}

export interface CrmTriggerSyncResponse {
  id: string;
  status: string;
}

export interface CrmAnalyzeCsatRequest {
  feedback_text: string;
}

export interface CrmAnalyzeCsatResponse {
  id: string;
  status: string;
}

export interface CrmIssueWalletCreditRequest {
  amount: number;
}

export interface CrmIssueWalletCreditResponse {
  id: string;
  status: string;
}

export interface ReportsGenerateRequest {
  report_type: string;
}

export interface ReportsGenerateResponse {
  id: string;
  status: string;
}

export interface VaultTokenizeRequest {
  sensitive_data: string;
}

export interface VaultTokenizeResponse {
  id: string;
  status: string;
}

export interface FinanceRecordLedgerEntryRequest {
  amount: string;
  currency: string;
}

export interface FinanceRecordLedgerEntryResponse {
  id: string;
  status: string;
}

export interface DataLakeScheduleExportRequest {
  dataset: string;
  format: string;
  destination: string;
}

export interface DataLakeScheduleExportResponse {
  export_id: string;
  status: string;
}

export interface SchemaGetInferredRequest {
  entity: string;
  sample_payloads: {
  sku: string;
  new_spec: string;
}[];
}

export interface SchemaGetInferredResponse {
  inferred_schema: {
  type: string;
  properties: {
  new_spec: {
  type: string;
};
};
};
  confidence: number;
}

export interface SchemaAddFieldRequest {
  tenant_id: string;
  entity: string;
  add_fields: {
  name: string;
  type: string;
}[];
}

export interface SchemaAddFieldResponse {
  status: string;
  job_id: string;
}

export interface QuotasCheckStatusRequest {
}

export interface QuotasCheckStatusResponse {
  tenant_id: string;
  limit: number;
  remaining: number;
  reset_at: number;
}

export interface TransactionsGetAuditTrailRequest {
}

export interface TransactionsGetAuditTrailResponse {
  transaction_id: string;
  events: {
  type: string;
  timestamp: string;
}[];
}

export interface StreamsSubscribeCartsRequest {
}

export interface StreamsSubscribeCartsResponse {
  active_carts: number;
  potential_gmv: number;
}

export interface EtlExecutePipelineRequest {
  pipeline_id: string;
  source: string;
  mapping: {
  erp_sku: string;
};
}

export interface EtlExecutePipelineResponse {
  execution_id: string;
  status: string;
}

export interface SagasStartCheckoutRequest {
  cart_id: string;
}

export interface SagasStartCheckoutResponse {
  saga_id: string;
  status: string;
}

export interface IdentityResolveBuyerRequest {
  email: string;
}

export interface IdentityResolveBuyerResponse {
  master_account_id: string;
  subsidiary_tier: string;
}

export interface BillingGetUsageMetricsRequest {
}

export interface BillingGetUsageMetricsResponse {
  compute_ms: number;
  storage_bytes: number;
}

export interface BillingCreateTransactionRequest {
  account_id: string;
  amount: number;
  currency: string;
  reference: string;
}

export interface BillingCreateTransactionResponse {
  transaction_id: string;
  status: string;
}

export interface BillingCreateChargeIdempotentRequest {
  amount: number;
  currency: string;
}

export interface BillingCreateChargeIdempotentResponse {
  transaction_id: string;
  status: string;
}

export interface BillingTrackUsageEventRequest {
  tenant_id: string;
  event_type: string;
  usage_value: number;
}

export interface BillingTrackUsageEventResponse {
  event_id: string;
  status: string;
}

export interface BillingSplitPaymentRequest {
  payment_id: string;
  routing_rules: {
  recipient: string;
  percentage: number;
}[];
}

export interface BillingSplitPaymentResponse {
  split_id: string;
  status: string;
}

export interface BillingCalculateTotalRequest {
  amount: string;
  currency: string;
}

export interface BillingCalculateTotalResponse {
  calculated_total: string;
  status: string;
}

export interface BillingAppendFinancialEventRequest {
  command: string;
  payload: {
  amount: string;
};
}

export interface BillingAppendFinancialEventResponse {
  event_id: string;
  status: string;
}

export interface BillingDispatchWebhookRequest {
  event_id: string;
  type: string;
  data: {
};
}

export interface BillingDispatchWebhookResponse {
  dispatch_id: string;
  status: string;
}

export interface BillingCalculateTaxRequest {
  line_items: any[];
  shipping_address: {
  zip: string;
  country: string;
};
}

export interface BillingCalculateTaxResponse {
  tax_amount: number;
  jurisdiction: string;
}

export interface BillingWithdrawFundsRequest {
  wallet_id: string;
  withdraw_amount: number;
}

export interface BillingWithdrawFundsResponse {
  status: string;
  remaining_balance: number;
}

export interface BillingConvertCurrencyRequest {
  from_currency: string;
  to_currency: string;
  amount: number;
}

export interface BillingConvertCurrencyResponse {
  converted_amount: number;
  rate: string;
}

export interface BillingIssueVirtualIbanRequest {
  customer_id: string;
}

export interface BillingIssueVirtualIbanResponse {
  virtual_iban: string;
  status: string;
}

export interface BillingConfigurePricingPlanRequest {
  plan_id: string;
  tiers: {
  up_to: number;
  price: number;
}[];
}

export interface BillingConfigurePricingPlanResponse {
  plan_id: string;
  status: string;
}

export interface BillingEvaluateRiskRequest {
  card_hash: string;
  ip_address: string;
  amount: number;
}

export interface BillingEvaluateRiskResponse {
  risk_score: number;
  action: string;
}

export interface BillingLogAuditActionRequest {
  actor_id: string;
  action: string;
}

export interface BillingLogAuditActionResponse {
  log_id: string;
  status: string;
}

export interface BillingRoutePaymentRequest {
  amount: number;
  currency: string;
  payment_method: string;
}

export interface BillingRoutePaymentResponse {
  gateway: string;
  status: string;
}

export interface BillingSubmitDisputeEvidenceRequest {
  dispute_id: string;
  evidence_text: string;
}

export interface BillingSubmitDisputeEvidenceResponse {
  status: string;
  resolution: string;
}

export interface BillingRetryPaymentRequest {
  invoice_id: string;
  attempt: number;
}

export interface BillingRetryPaymentResponse {
  status: string;
  next_retry_at: string;
}

export interface BillingReleaseEscrowRequest {
  escrow_id: string;
  amount: number;
}

export interface BillingReleaseEscrowResponse {
  status: string;
  transaction_id: string;
}

export interface BillingExecuteCustomRuleRequest {
  tenant_id: string;
  wasm_payload: string;
}

export interface BillingExecuteCustomRuleResponse {
  status: string;
  result_value: number;
}

export interface BillingTriggerReconciliationRequest {
  report_url: string;
}

export interface BillingTriggerReconciliationResponse {
  status: string;
  job_id: string;
}

export interface BillingUpgradeSubscriptionRequest {
  subscription_id: string;
  new_plan: string;
}

export interface BillingUpgradeSubscriptionResponse {
  prorated_charge: number;
  status: string;
}

export interface BillingRequestCapitalAdvanceRequest {
  invoice_id: string;
  advance_amount: number;
}

export interface BillingRequestCapitalAdvanceResponse {
  status: string;
  fee: number;
}

export interface BillingIssueVirtualCardRequest {
  supplier_id: string;
  limit: number;
}

export interface BillingIssueVirtualCardResponse {
  card_id: string;
  status: string;
}

export interface BillingCheckTaxNexusRequest {
  region_code: string;
  volume: number;
}

export interface BillingCheckTaxNexusResponse {
  nexus_triggered: boolean;
  rate: string;
}

export interface BillingStartRefundSagaRequest {
  transaction_id: string;
  refund_amount: number;
}

export interface BillingStartRefundSagaResponse {
  saga_id: string;
  status: string;
}

export interface BillingGenerateInvoicePdfRequest {
  invoice_id: string;
}

export interface BillingGenerateInvoicePdfResponse {
  pdf_url: string;
  status: string;
}

export interface BillingRecognizeRevenueRequest {
  month: string;
}

export interface BillingRecognizeRevenueResponse {
  recognized_amount: number;
  status: string;
}

export interface BillingGenerateTreasuryReportRequest {
  account_ids: any[];
}

export interface BillingGenerateTreasuryReportResponse {
  total_balance: number;
  status: string;
}

export interface BillingInitiateAchTransferRequest {
  account_id: string;
  amount: number;
}

export interface BillingInitiateAchTransferResponse {
  status: string;
  expected_clear_date: string;
}

export interface BillingSplitOrderInvoicesRequest {
  order_id: string;
  milestones: any[];
}

export interface BillingSplitOrderInvoicesResponse {
  installments_created: number;
  status: string;
}

export interface BillingCalculateHybridPricingRequest {
  base_fee: number;
  percentage: string;
  volume: number;
}

export interface BillingCalculateHybridPricingResponse {
  total_charge: number;
  status: string;
}

export interface BillingProcessCryptoPayoutRequest {
  wallet_address: string;
  amount_usdc: number;
}

export interface BillingProcessCryptoPayoutResponse {
  tx_hash: string;
  status: string;
}

export interface BillingVerifyAuditChainRequest {
  entry_id: string;
  previous_hash: string;
}

export interface BillingVerifyAuditChainResponse {
  current_hash: string;
  status: string;
}

export interface BillingTokenizeInvoiceRequest {
  invoice_id: string;
  amount_to_fractionalize: number;
}

export interface BillingTokenizeInvoiceResponse {
  token_id: string;
  tx_hash: string;
  status: string;
}

export interface BillingSwapLiquidityRequest {
  source_currency: string;
  target_currency: string;
  amount: number;
}

export interface BillingSwapLiquidityResponse {
  exchange_rate: string;
  settled_amount: number;
}

export interface BillingPlaceTradingOrderRequest {
  commodity: string;
  order_type: string;
  price: number;
  qty: number;
}

export interface BillingPlaceTradingOrderResponse {
  order_id: string;
  status: string;
}

export interface BillingOptimizeTreasuryYieldRequest {
  account_id: string;
}

export interface BillingOptimizeTreasuryYieldResponse {
  allocated_to: any[];
  expected_apy: string;
}

export interface BillingQuoteInsuranceRequest {
  shipment_id: string;
  risk_factors: any[];
}

export interface BillingQuoteInsuranceResponse {
  premium: number;
  payout: number;
}

export interface BillingVerifyCreditProofRequest {
  proof: string;
  public_inputs: any[];
}

export interface BillingVerifyCreditProofResponse {
  verified: boolean;
  financing_approved: boolean;
}

export interface BillingSignPayrollBatchRequest {
  party_id: string;
  partial_signature: string;
}

export interface BillingSignPayrollBatchResponse {
  status: string;
  threshold: string;
}

export interface SystemGetOutboxMetricsRequest { [key: string]: any }

export interface SystemGetOutboxMetricsResponse {
  pending_messages: number;
  oldest_message_age_ms: number;
}

export interface MonitoringGetActiveAnomaliesRequest { [key: string]: any }

export interface MonitoringGetActiveAnomaliesResponse {
  anomalies: {
  metric: string;
  deviation: string;
}[];
}

export interface CleanRoomExecuteQueryRequest {
  room_id: string;
  query: string;
}

export interface CleanRoomExecuteQueryResponse {
  result: number;
  privacy_budget_remaining: number;
}

export interface InfrastructureGetShardStatusRequest {
  tenant_id: string;
  target_node: string;
}

export interface InfrastructureGetShardStatusResponse {
  status: string;
  estimated_duration_sec: number;
}

export interface GrowthGetChurnScoresRequest {
  threshold: number;
  limit: number;
}

export interface GrowthGetChurnScoresResponse {
  accounts: {
  account_id: string;
  churn_probability: number;
  risk_factors: any[];
}[];
}

export interface GrowthGetRFMScoreRequest {
}

export interface GrowthGetRFMScoreResponse {
  recency_score: number;
  frequency_score: number;
  monetary_score: number;
  segment: string;
}

export interface GrowthTrackReferralRequest {
  referrer_id: string;
}

export interface GrowthTrackReferralResponse {
  id: string;
  status: string;
}

export interface GrowthLaunchCampaignRequest {
  campaign_name: string;
}

export interface GrowthLaunchCampaignResponse {
  id: string;
  status: string;
}

export interface GrowthBuildFormRequest {
  form_schema: string;
}

export interface GrowthBuildFormResponse {
  id: string;
  status: string;
}

export interface GrowthUpdateAffiliateLedgerRequest {
  commission_rate: number;
}

export interface GrowthUpdateAffiliateLedgerResponse {
  id: string;
  status: string;
}

export interface GrowthScheduleReviewRequest {
  delay_days: number;
}

export interface GrowthScheduleReviewResponse {
  id: string;
  status: string;
}

export interface GrowthDistributeTicketRequest {
  event_id: string;
}

export interface GrowthDistributeTicketResponse {
  id: string;
  status: string;
}

export interface CampaignsTriggerRecoveryRequest {
  cart_id: string;
  channels: any[];
}

export interface CampaignsTriggerRecoveryResponse {
  status: string;
  workflow_id: string;
}

export interface CampaignsGenerateAIContentRequest {
  product_ids: any[];
  tone: string;
  segment_name: string;
}

export interface CampaignsGenerateAIContentResponse {
  subject_lines: any[];
  body_html: string;
}

export interface QuotesProposeTermsRequest {
  quote_id: string;
  proposed_discount_pct: number;
  message: string;
}

export interface QuotesProposeTermsResponse {
  quote_state: string;
  revision: number;
}

export interface RepsGetNextBestActionsRequest {
}

export interface RepsGetNextBestActionsResponse {
  actions: {
  account_id: string;
  action_type: string;
  reason: string;
  suggested_product: string;
}[];
}

export interface AbmGetAccountIntentRequest {
}

export interface AbmGetAccountIntentResponse {
  account_intent_score: number;
  active_users: number;
  top_engaged_categories: any[];
}

export interface SubscriptionsCreateRequest {
  account_id: string;
  items: {
  sku: string;
  qty: number;
}[];
  interval_days: number;
}

export interface SubscriptionsCreateResponse {
  subscription_id: string;
  next_billing_date: string;
}

export interface SurveysSubmitNPSRequest {
  order_id: string;
  score: number;
  feedback: string;
}

export interface SurveysSubmitNPSResponse {
  status: string;
}

export interface CommissionsGetMonthlyEarningsRequest {
}

export interface CommissionsGetMonthlyEarningsResponse {
  total_earned: number;
  transactions: {
  order_id: string;
  commission: number;
  type: string;
}[];
}

export interface PromotionsGetGeoPromosRequest {
  ip_address: string;
  cart_value: number;
}

export interface PromotionsGetGeoPromosResponse {
  eligible_promotions: any[];
}

export interface PromotionsSetBudgetCapRequest {
  max_spend: number;
}

export interface PromotionsSetBudgetCapResponse {
  id: string;
  status: string;
}

export interface CdpResolveIdentityRequest {
  cookie_id: string;
  email: string;
}

export interface CdpResolveIdentityResponse {
  resolved_profile_id: string;
}

export interface AffiliatesTrackVisitRequest {
  ref_code: string;
  session_id: string;
}

export interface AffiliatesTrackVisitResponse {
  cookie_set: boolean;
}

export interface RecommendationsGetCrossSellsRequest {
  cart_items: any[];
}

export interface RecommendationsGetCrossSellsResponse {
  suggestions: {
  sku: string;
  confidence: number;
}[];
}

export interface MarketingCheckEmailSuppressionRequest {
  email: string;
  event: string;
  type: string;
}

export interface MarketingCheckEmailSuppressionResponse { [key: string]: any }

export interface LoyaltyCreateTierRequest {
  tier_name: string;
}

export interface LoyaltyCreateTierResponse {
  id: string;
  status: string;
}

export interface NotificationsRouteRequest {
  event_type: string;
  channels: any[];
  payload: {
  invoice_id: string;
};
}

export interface NotificationsRouteResponse {
  id: string;
  status: string;
}

export interface NotificationsSmartSendRequest {
  recipient_id: string;
  template_id: string;
}

export interface NotificationsSmartSendResponse {
  id: string;
  scheduled_for: string;
}

export interface NotificationsDispatchRequest {
  idempotency_key: string;
  message: string;
}

export interface NotificationsDispatchResponse {
  id: string;
  status: string;
}

export interface NotificationsGetLimitsRequest {
}

export interface NotificationsGetLimitsResponse {
  limit: number;
  remaining: number;
  reset_in_seconds: number;
}

export interface NotificationsMarkReadRequest {
  region: string;
}

export interface NotificationsMarkReadResponse {
  status: string;
}

export interface NotificationsSendDigestableRequest {
  user_id: string;
  event: string;
  data: string;
}

export interface NotificationsSendDigestableResponse {
  status: string;
}

export interface NotificationsGetInAppFeedRequest {
}

export interface NotificationsGetInAppFeedResponse {
  data: {
  id: string;
  msg: string;
}[];
  next_cursor: string;
}

export interface NotificationsGetTraceRequest {
}

export interface NotificationsGetTraceResponse {
  spans: any[];
}

export interface NotificationsGenerateAttachmentLinkRequest {
  file_key: string;
  expires_in: number;
}

export interface NotificationsGenerateAttachmentLinkResponse {
  url: string;
}

export interface NotificationsGetAbTestStatsRequest {
  campaign_id: string;
}

export interface NotificationsGetAbTestStatsResponse {
  variant_a: {
  clicks: number;
};
  variant_b: {
  clicks: number;
};
}

export interface NotificationsUpdateFallbackPrefsRequest {
  primary: string;
  fallback: string;
  timeout_ms: number;
}

export interface NotificationsUpdateFallbackPrefsResponse {
  id: string;
  status: string;
}

export interface NotificationsListAnomaliesRequest {
}

export interface NotificationsListAnomaliesResponse {
  data: {
  anomaly_id: string;
  metric: string;
  severity: string;
}[];
}

export interface NotificationsConnectWebSocketRequest { [key: string]: any }

export interface NotificationsConnectWebSocketResponse { [key: string]: any }

export interface NotificationsGetOptimalChannelRequest { [key: string]: any }

export interface NotificationsGetOptimalChannelResponse {
  recommended_channel: string;
  confidence: number;
}

export interface NotificationsScheduleRequest {
  template_id: string;
  run_at: string;
}

export interface NotificationsScheduleResponse {
  job_id: string;
}

export interface NotificationsGetFailedRequest { [key: string]: any }

export interface NotificationsGetFailedResponse {
  failed_jobs: {
  id: string;
  attempts: number;
}[];
}

export interface WebsocketsBroadcastRequest {
  topic: string;
  payload: {
  sku: string;
  qty: number;
};
}

export interface WebsocketsBroadcastResponse {
  id: string;
  clients_reached: number;
}

export interface EmailsSendTransactionalRequest {
  to: string;
  subject: string;
  priority: string;
}

export interface EmailsSendTransactionalResponse {
  id: string;
  status: string;
}

export interface EmailsVerifyReputationRequest {
  email: string;
}

export interface EmailsVerifyReputationResponse {
  is_safe: boolean;
  reason: string;
}

export interface EmailsSendRequest {
  to: string;
  template_id: string;
  attachments: {
  filename: string;
  url: string;
}[];
}

export interface EmailsSendResponse {
  message_id: string;
  status: string;
}

export interface TemplatesRenderRequest {
  template_id: string;
  context: {
  user_name: string;
};
}

export interface TemplatesRenderResponse {
  html: string;
}

export interface TemplatesUpdateRequest {
  subject: string;
  body: string;
}

export interface TemplatesUpdateResponse {
  id: string;
  status: string;
}

export interface WebhooksVerifySignatureRequest {
  endpoint_id: string;
  payload: {
  order: string;
};
}

export interface WebhooksVerifySignatureResponse {
  status: string;
}

export interface WebhooksCreateSubscriptionRequest {
  target_url: string;
  events: any[];
}

export interface WebhooksCreateSubscriptionResponse {
  id: string;
  secret: string;
}

export interface WebhooksUpdateRedactionRulesRequest {
  redact_keys: any[];
  mask_char: string;
}

export interface WebhooksUpdateRedactionRulesResponse {
  status: string;
}

export interface WebhooksGenerateVendorSecretRequest { [key: string]: any }

export interface WebhooksGenerateVendorSecretResponse { [key: string]: any }

export interface WebhooksGetFailuresRequest { [key: string]: any }

export interface WebhooksGetFailuresResponse {
  failures: {
  webhook_id: string;
  event: string;
  endpoint: string;
  retry_count: number;
  next_retry_at: string;
}[];
}

export interface PushSendSilentRequest {
  device_token: string;
  sync_type: string;
}

export interface PushSendSilentResponse {
  status: string;
}

export interface PushSubscribeWebRequest {
  endpoint: string;
  keys: {
  p256dh: string;
  auth: string;
};
}

export interface PushSubscribeWebResponse {
  status: string;
}

export interface WorkflowsSubmitApprovalRequest {
  workflow_id: string;
  step_id: string;
  action: string;
}

export interface WorkflowsSubmitApprovalResponse {
  next_step: string;
  status: string;
}

export interface WorkflowsEvaluateOrderRequest {
  order_total: number;
  user_id: string;
}

export interface WorkflowsEvaluateOrderResponse {
  status: string;
  approver_roles: any[];
}

export interface AlertsTriggerRestockRequest {
  sku: string;
  quantity_added: number;
}

export interface AlertsTriggerRestockResponse {
  batches_scheduled: number;
}

export interface AlertsTriggerEscalationRequest {
  user_id: string;
  message: string;
}

export interface AlertsTriggerEscalationResponse {
  status: string;
}

export interface AlertsFireEmergencyRequest {
  message: string;
  bypass_dnd: boolean;
}

export interface AlertsFireEmergencyResponse {
  status: string;
}

export interface AlertsSubscribeRestockRequest {
  sku: string;
  email: string;
}

export interface AlertsSubscribeRestockResponse {
  status: string;
}

export interface VendorsSendSmsRequest {
  vendor_id: string;
  order_id: string;
}

export interface VendorsSendSmsResponse {
  sms_sid: string;
  status: string;
}

export interface AuditGetLogsRequest {
  user_id: string;
}

export interface AuditGetLogsResponse {
  logs: {
  type: string;
  sent_at: string;
}[];
}

export interface AuditGetVendorLogsRequest {
}

export interface AuditGetVendorLogsResponse {
  logs: {
  user: string;
  action: string;
  old: string;
  new: string;
  time: string;
}[];
}

export interface PreferencesUpdateRequest {
  invoice: any[];
  shipping: any[];
}

export interface PreferencesUpdateResponse {
  status: string;
}

export interface PreferencesUnsubscribeRequest {
  email: string;
  category: string;
}

export interface PreferencesUnsubscribeResponse {
  status: string;
}

export interface SequencesEnrollRequest {
  user_id: string;
  sequence_id: string;
}

export interface SequencesEnrollResponse {
  status: string;
}

export interface LocalizationTranslateRequest {
  key: string;
  locale: string;
}

export interface LocalizationTranslateResponse {
  text: string;
}

export interface OrganizationsBroadcastRequest {
  org_id: string;
  message: string;
}

export interface OrganizationsBroadcastResponse {
  status: string;
  estimated_reach: number;
}

export interface IntegrationsSendSlackActionRequest {
  target: string;
  action: string;
}

export interface IntegrationsSendSlackActionResponse {
  status: string;
}

export interface IntegrationsAddChatWebhookRequest {
  channel_id: string;
  webhook_url: string;
}

export interface IntegrationsAddChatWebhookResponse {
  status: string;
}

export interface FirehoseSubscribeDeliveryStatusRequest {
  tenant_id: string;
}

export interface FirehoseSubscribeDeliveryStatusResponse { [key: string]: any }

export interface DevicesRegisterRequest {
  device_token: string;
  platform: string;
}

export interface DevicesRegisterResponse {
  id: string;
  status: string;
}

export interface SmsSendRequest {
  phone: string;
  message: string;
}

export interface SmsSendResponse {
  provider_id: string;
  status: string;
}

export interface TenantsUpdateLimitsRequest {
  email_per_second: number;
  sms_per_second: number;
}

export interface TenantsUpdateLimitsResponse {
  status: string;
}

export interface ApprovalsRequestRequest {
  cart_id: string;
  manager_id: string;
}

export interface ApprovalsRequestResponse {
  status: string;
}

export interface BroadcastsSendRequest {
  segment_id: string;
  message: string;
}

export interface BroadcastsSendResponse {
  job_id: string;
  estimated_recipients: number;
}

export interface SuppliersUpdateAlertConfigRequest {
  digest_frequency: string;
  events: any[];
}

export interface SuppliersUpdateAlertConfigResponse {
  status: string;
}

export interface SlaGetBreachesRequest { [key: string]: any }

export interface SlaGetBreachesResponse {
  breaches: {
  order_id: string;
  hours_overdue: number;
}[];
}

export interface SlaGetViolationsRequest {
}

export interface SlaGetViolationsResponse {
  violations: {
  vendor_id: string;
  order_id: string;
  hours_late: number;
}[];
}

export interface RfqAddCommentRequest {
  text: string;
}

export interface RfqAddCommentResponse {
  id: string;
  status: string;
}

export interface UsersUpdateTimePreferencesRequest {
  timezone: string;
  quiet_hours_start: string;
  quiet_hours_end: string;
}

export interface UsersUpdateTimePreferencesResponse {
  status: string;
}

export interface TranslationsUploadRequest {
  locale: string;
  content: string;
}

export interface TranslationsUploadResponse {
  status: string;
}

export interface AuthGetDevicesRequest {
  email: string;
  password: string;
}

export interface AuthGetDevicesResponse { [key: string]: any }

export interface AuthEvaluateRiskRequest {
  user_id: string;
  ip_address: string;
  device_fingerprint: string;
}

export interface AuthEvaluateRiskResponse {
  require_mfa: boolean;
  risk_score: number;
  reason: string;
}

export interface AuthInitiatePasswordResetRequest {
  email: string;
}

export interface AuthInitiatePasswordResetResponse { [key: string]: any }

export interface AuthSwitchContextRequest {
  target_tenant_id: string;
}

export interface AuthSwitchContextResponse {
  token: string;
  active_brand: string;
}

export interface TenantSetSmtpRequest {
  host: string;
  port: number;
  user: string;
  pass: string;
}

export interface TenantSetSmtpResponse {
  status: string;
}

export interface TenantCreateRequest {
  name: string;
  region: string;
}

export interface TenantCreateResponse {
  id: string;
  region: string;
  status: string;
}

export interface TenantUpdateRateLimitsRequest {
  requests_per_second: number;
  burst_size: number;
}

export interface TenantUpdateRateLimitsResponse {
  status: string;
  enforced_from: string;
}

export interface TenantInitiateMigrationRequest {
  target_cluster: string;
}

export interface TenantInitiateMigrationResponse {
  migration_id: string;
  status: string;
}

export interface TenantCreateCloneRequest {
  ttl_hours: number;
  anonymize_pii: boolean;
}

export interface TenantCreateCloneResponse {
  clone_tenant_id: string;
  expires_at: string;
}

export interface TenantConfigureByokRequest {
  kms_arn: string;
}

export interface TenantConfigureByokResponse {
  status: string;
  encryption_enabled: boolean;
}

export interface TenantGetQuotasRequest {
}

export interface TenantGetQuotasResponse {
  storage_bytes_used: number;
  storage_bytes_limit: number;
  products_count: number;
  products_limit: number;
}

export interface TenantSetJwtConfigRequest {
  custom_claims: {
  erp_id: string;
  cost_center: string;
};
}

export interface TenantSetJwtConfigResponse {
  status: string;
}

export interface TenantUpdateIpAllowlistRequest {
  cidrs: any[];
}

export interface TenantUpdateIpAllowlistResponse {
  status: string;
}

export interface TenantRevokeAllSessionsRequest {
  reason: string;
}

export interface TenantRevokeAllSessionsResponse {
  sessions_terminated: number;
  status: string;
}

export interface SiemSetupRequest {
  siem_endpoint: string;
  token: string;
}

export interface SiemSetupResponse {
  status: string;
}

export interface CartsCollaborateRequest {
  dealer_id: string;
}

export interface CartsCollaborateResponse {
  target: number;
  achieved: number;
  progress_percent: number;
}

export interface OpsGetTenantTracesRequest {
  tenant_id: string;
  min_duration_ms: number;
}

export interface OpsGetTenantTracesResponse {
  traces: {
  trace_id: string;
  duration_ms: number;
  endpoint: string;
}[];
}

export interface OpsGetSlowQueriesRequest {
  threshold_ms: number;
}

export interface OpsGetSlowQueriesResponse {
  queries: {
  query_hash: string;
  avg_ms: number;
  calls: number;
}[];
}

export interface OpsGetRateLimitPredictionsRequest {
  tenant_id: string;
}

export interface OpsGetRateLimitPredictionsResponse {
  predicted_exhaustion_in_mins: number;
  confidence_score: number;
}

export interface OpsGetMigrationStatusRequest {
  version: string;
}

export interface OpsGetMigrationStatusResponse {
  completed_tenants: number;
  pending_tenants: number;
  failed_tenants: number;
}

export interface OpsTrackEventRequest {
  event_name: string;
  tags: {
  customer_group: string;
  gateway: string;
};
}

export interface OpsTrackEventResponse {
  status: string;
}

export interface OpsGetLogsRequest {
  tenant_id: string;
  level: string;
}

export interface OpsGetLogsResponse {
  logs: {
  timestamp: string;
  message: string;
}[];
}

export interface OpsGetWebhookHealthRequest {
  endpoint_url: string;
}

export interface OpsGetWebhookHealthResponse {
  health_score: number;
  failure_probability: number;
}

export interface OpsGetCacheStatusRequest {
}

export interface OpsGetCacheStatusResponse {
  eviction_rate_sec: number;
  storm_detected: boolean;
}

export interface OpsGetPiiIncidentsRequest {
}

export interface OpsGetPiiIncidentsResponse {
  incidents: {
  field: string;
  action: string;
}[];
}

export interface OpsReplayDlqRequest {
  queue_name: string;
  message_ids: any[];
}

export interface OpsReplayDlqResponse {
  replayed_count: number;
  failed_count: number;
}

export interface OpsGetMemoryHealthRequest {
}

export interface OpsGetMemoryHealthResponse {
  memory_usage_mb: number;
  status: string;
  rejecting_new_requests: boolean;
}

export interface OpsGetDbPoolStatsRequest {
}

export interface OpsGetDbPoolStatsResponse {
  idle_connections: number;
  in_use_connections: number;
  wait_queue_length: number;
}

export interface OpsAnalyzeGraphqlQueryRequest {
  query: string;
}

export interface OpsAnalyzeGraphqlQueryResponse {
  complexity_score: number;
  allowed: boolean;
}

export interface OpsTriggerRollbackRequest {
  service: string;
  reason: string;
}

export interface OpsTriggerRollbackResponse {
  status: string;
  previous_version: string;
}

export interface OpsGetReplicationLagRequest {
}

export interface OpsGetReplicationLagResponse {
  eu_west_1_lag_ms: number;
  ap_south_1_lag_ms: number;
}

export interface OpsGetTieringPredictionRequest {
  tenant_id: string;
}

export interface OpsGetTieringPredictionResponse {
  recommended_cold_migration_gb: number;
  estimated_savings_usd: number;
}

export interface OpsGetPayloadAnomaliesRequest {
}

export interface OpsGetPayloadAnomaliesResponse {
  anomalies: {
  endpoint: string;
  typical_size_kb: number;
  detected_size_kb: number;
}[];
}

export interface OpsGetRuntimeTasksRequest {
}

export interface OpsGetRuntimeTasksResponse {
  active_tasks: number;
  blocked_tasks: number;
  longest_blocked_ms: number;
}

export interface OpsGetQuarantinedWebhooksRequest {
}

export interface OpsGetQuarantinedWebhooksResponse {
  endpoints: {
  url: string;
  failed_attempts: number;
}[];
}

export interface OpsSetDynamicLogLevelRequest {
  tenant_id: string;
  level: string;
  duration_mins: number;
}

export interface OpsSetDynamicLogLevelResponse {
  status: string;
}

export interface OpsGetDbLocksRequest {
}

export interface OpsGetDbLocksResponse {
  blocking_pid: number;
  blocked_pids: any[];
  query: string;
}

export interface OpsGetCircuitBreakerStatusRequest {
}

export interface OpsGetCircuitBreakerStatusResponse {
  service: string;
  state: string;
  trips_last_hour: number;
}

export interface OpsGetJobHeatmapRequest {
  timeframe: string;
}

export interface OpsGetJobHeatmapResponse {
  buckets: {
  time: string;
  avg_latency_ms: number;
}[];
}

export interface OpsGetLocalityAuditRequest {
  tenant_id: string;
}

export interface OpsGetLocalityAuditResponse {
  region: string;
  verified: boolean;
  last_audit: string;
}

export interface OpsGetEdgeColdStartsRequest {
}

export interface OpsGetEdgeColdStartsResponse {
  function_name: string;
  init_ms: number;
  exec_ms: number;
}

export interface CartSplitMultiVendorRequest {
  cart_id: string;
  items: {
  sku: string;
  vendor_id: string;
}[];
}

export interface CartSplitMultiVendorResponse {
  sub_carts: {
  vendor_id: string;
  total: string;
  shipping: string;
}[];
}

export interface MarketplaceGetVendorRiskScoreRequest {
}

export interface MarketplaceGetVendorRiskScoreResponse {
  risk_score: number;
  flags: any[];
  action: string;
}

export interface LedgerGetVendorBalanceRequest {
}

export interface LedgerGetVendorBalanceResponse {
  available_balance: string;
  pending_balance: string;
  last_payout: string;
}

export interface StorefrontGetVendorThemeRequest {
}

export interface StorefrontGetVendorThemeResponse {
  theme_colors: {
  primary: string;
};
  hero_image: string;
  featured_skus: any[];
}

export interface FeaturesIsEnabledRequest {
}

export interface FeaturesIsEnabledResponse {
  tenant_id: string;
  features: {
  advanced_reporting: boolean;
  beta_checkout: boolean;
};
}

export interface RolesGetOptimizationInsightsRequest {
}

export interface RolesGetOptimizationInsightsResponse {
  recommendations: {
  user_id: string;
  current_role: string;
  suggested_role: string;
  reason: string;
}[];
}

export interface SsoConfigureRequest {
  provider: string;
  client_id: string;
  metadata_url: string;
}

export interface SsoConfigureResponse {
  id: string;
  status: string;
}

export interface SsoCreateJitMappingRequest { [key: string]: any }

export interface SsoCreateJitMappingResponse { [key: string]: any }

export interface ApiKeysCreateRequest {
  name: string;
  scopes: any[];
  ip_restrictions: any[];
}

export interface ApiKeysCreateResponse {
  key_id: string;
  token: string;
  scopes: any[];
}

export interface DelegationAssignAdminRequest {
  target_account_id: string;
  admin_user_id: string;
  permissions: any[];
}

export interface DelegationAssignAdminResponse {
  id: string;
  status: string;
}

export interface DataSharingCreateRequest {
  target_tenant_id: string;
  resource: string;
  permission: string;
}

export interface DataSharingCreateResponse {
  share_id: string;
  status: string;
}

export interface PlatformGetThreatIntelRequest { [key: string]: any }

export interface PlatformGetThreatIntelResponse {
  threats: {
  ip: string;
  pattern: string;
  action_taken: string;
}[];
}

export interface M2mAssumeRoleRequest {
  service_name: string;
}

export interface M2mAssumeRoleResponse {
  access_token: string;
  expires_in: number;
}

export interface CrmTriggerCartRecoveryRequest {
  user_id: string;
  cart_id: string;
}

export interface CrmTriggerCartRecoveryResponse {
  success: boolean;
  message: string;
}

export interface CrmAnalyzeCsatRequest {
  survey_id: string;
}

export interface CrmAnalyzeCsatResponse {
  id: string;
  status: string;
}

export interface CrmPredictChurnRequest {
  user_id: string;
}

export interface CrmPredictChurnResponse {
  churn_probability: number;
  factors: string[];
}

// Catalog Types
export interface CatalogAutoTagImageRequest { image_url: string; }
export interface CatalogAutoTagImageResponse { tags: string[]; confidence: number; }

export interface CatalogSemanticSearchRequest { query: string; limit?: number; }
export interface CatalogSemanticSearchResponse { results: any[]; }

export interface CatalogConfigurePartitioningRequest { strategy: string; }
export interface CatalogConfigurePartitioningResponse { success: boolean; }

export interface CatalogGetCrossSellsRequest { product_id: string; }
export interface CatalogGetCrossSellsResponse { cross_sells: any[]; }

export interface CatalogBuildPersonalizedIndexRequest { user_id: string; }
export interface CatalogBuildPersonalizedIndexResponse { status: string; }

// Orders Types
export interface OrdersGetHistoryRequest { order_id: string; }
export interface OrdersGetHistoryResponse { order_id: string; history: any[]; }

export interface OrdersGetTraceRequest { order_id: string; }
export interface OrdersGetTraceResponse { trace: any; }

export interface OrdersScheduleReplenishmentRequest { product_id: string; quantity: number; date: string; }
export interface OrdersScheduleReplenishmentResponse { success: boolean; }

export interface OrdersSendApprovalNudgeRequest { order_id: string; approver_id: string; }
export interface OrdersSendApprovalNudgeResponse { status: string; }

export interface InventoryGetHistoryRequest { product_id: string; }
export interface InventoryGetHistoryResponse { history: any[]; }

export interface InventoryGetForecastRequest { product_id: string; days: number; }
export interface InventoryGetForecastResponse { forecast: any[]; }

// AI Types
export interface AiSemanticSearchRequest { query: string; limit?: number; category?: string; min_score?: number; filters?: any; }
export interface AiSemanticSearchResponse { results: any[]; total_found: number; execution_time_ms: number; }

export interface AiGetDynamicPriceRequest { product_id: string; customer_id?: string; base_price: number; quantity: number; context?: any; }
export interface AiGetDynamicPriceResponse { original_price: number; suggested_price: number; minimum_price: number; margin_percentage: number; factors: any[]; }

export interface AiGetInventoryForecastRequest { product_id: string; days_ahead: number; include_promotions?: boolean; }
export interface AiGetInventoryForecastResponse { product_id: string; days_ahead: number; predicted_demand: number; recommended_reorder_point: number; confidence_score: number; generated_at: string; }

export interface AiEvaluateFraudRiskRequest { transaction_id?: string; customer_id: string; amount: number; payment_method: string; ip_address?: string; billing_address?: any; shipping_address?: any; device_fingerprint?: string; }
export interface AiEvaluateFraudRiskResponse { risk_score: number; risk_level: string; action: string; flags: string[]; factors: any[]; }

export interface AiGetDemandForecastRequest { category_id?: string; product_id?: string; region?: string; time_window: number; }
export interface AiGetDemandForecastResponse { scope: string; target_id: string; timeframe_days: number; predicted_volume: number; trend: string; seasonality_impact: number; historical_data: any[]; generated_at: string; }

export interface AiGetChurnRiskRequest { customer_id?: string; time_window?: number; }
export interface AiGetChurnRiskResponse { customer_id?: string; churn_probability?: number; risk_level: string; risk_factors?: any[]; confidence?: number; recommendations?: string[]; total_customers?: number; active_customers?: number; inactive_customers?: number; overall_churn_risk?: number; avg_days_since_order?: number; generated_at: string; }

export interface AiScoreImageQualityRequest { image_url: string; product_id?: string; }
export interface AiScoreImageQualityResponse { overall_score: number; meets_requirements: boolean; issues: any[]; resolution: string; format: string; background_cleanliness: number; lighting_quality: number; }

export interface AiGetRecommendationsRequest { customer_id?: string; session_id?: string; max_results?: number; context_product_id?: string; placement?: string; }
export interface AiGetRecommendationsResponse { recommendation_id: string; products: any[]; algorithm_used: string; generated_at: string; }

export interface CrmScoreLeadRequest { lead_id: string; company_domain?: string; company_size?: string; industry?: string; sources?: string[]; engagement_score?: number; budget?: number; }
export interface CrmScoreLeadResponse { lead_id: string; lead_score: number; score_components: any[]; qualification_status: string; probability?: number; recommendations: string[]; model_version?: string; cached?: boolean; generated_at: string; }
