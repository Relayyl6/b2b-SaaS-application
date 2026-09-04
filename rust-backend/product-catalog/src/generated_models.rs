use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogCreateSkuRequest {
    pub sku: String,
    pub name: String,
    pub brand_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogCreateSkuResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryLockStockRequest {
    pub sku_id: String,
    pub warehouse_id: String,
    pub quantity: i32,
    pub lock_duration_sec: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryLockStockResponse {
    pub lock_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingEvaluateCartRequestCart_itemItem {
    pub sku_id: String,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingEvaluateCartRequest {
    pub account_id: String,
    pub cart_items: Vec<PricingEvaluateCartRequestCart_itemItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingEvaluateCartResponse {
    pub total_discount: i32,
    pub final_price: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGenerateTagsRequest {
    pub product_id: String,
    pub description: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGenerateTagsResponse {
    pub tags: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetCategoryTreeResponseChildrenItem {
    pub id: String,
    pub children: Vec<serde_json::Value>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetCategoryTreeResponse {
    pub id: String,
    pub children: Vec<CatalogGetCategoryTreeResponseChildrenItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGenerateVariantsRequestAttributes {
    pub color: Vec<String>,
    pub size: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGenerateVariantsRequest {
    pub base_product_id: String,
    pub attributes: CatalogGenerateVariantsRequestAttributes,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGenerateVariantsResponse {
    pub generated_count: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryIngestFromUrlRequest {
    pub file_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryIngestFromUrlResponse {
    pub job_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetPredictiveAlertsResponseAlertItem {
    pub sku: String,
    pub predicted_stockout_days: i32,
    pub confidence: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetPredictiveAlertsResponse {
    pub alerts: Vec<InventoryGetPredictiveAlertsResponseAlertItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogValidateBulkOrderResponseErrorItem {
    pub sku: String,
    pub error: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogValidateBulkOrderResponse {
    pub valid: bool,
    pub errors: Vec<CatalogValidateBulkOrderResponseErrorItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingSyncPricelistsRequestExchange_rates {
    #[serde(rename = "EUR")]
    pub eur: f64,
    #[serde(rename = "GBP")]
    pub gbp: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingSyncPricelistsRequest {
    pub base_currency: String,
    pub target_currencies: Vec<String>,
    pub exchange_rates: PricingSyncPricelistsRequestExchange_rates,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingSyncPricelistsResponse {
    pub synced_lists: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetSnapshotResponse {
    pub sku_id: String,
    pub stock_level_at_date: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogNormalizeSupplierDataRequestMapping_rules {
    pub title: String,
    pub price: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogNormalizeSupplierDataRequest {
    pub supplier_id: String,
    pub raw_file_url: String,
    pub mapping_rules: CatalogNormalizeSupplierDataRequestMapping_rules,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogNormalizeSupplierDataResponse {
    pub normalized_rows: i32,
    pub failed_rows: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogCreateBundleRequestComponentItem {
    pub sku: String,
    pub required: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogCreateBundleRequest {
    pub bundle_name: String,
    pub components: Vec<CatalogCreateBundleRequestComponentItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogCreateBundleResponse {
    pub bundle_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryAllocateBackorderRequest {
    pub order_id: String,
    pub sku: String,
    pub requested_qty: i32,
    pub available_qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryAllocateBackorderResponse {
    pub fulfilled: i32,
    pub backordered: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogSyndicateProductRequest {
    pub parent_sku_id: String,
    pub target_tenant_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogSyndicateProductResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogOptimizeSeoRequest {
    pub sku_id: String,
    pub keywords: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogOptimizeSeoResponse {
    pub meta_title: String,
    pub meta_description: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingGetVolumeTiersResponseTierItem {
    pub min_qty: i32,
    pub price: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingGetVolumeTiersResponse {
    pub tiers: Vec<PricingGetVolumeTiersResponseTierItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryReserveStockRequest {
    pub cart_id: String,
    pub sku: String,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryReserveStockResponse {
    pub status: String,
    pub expires_in_sec: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryCalculateRoutingRequestItemItem {
    pub sku: String,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryCalculateRoutingRequest {
    pub destination_zip: String,
    pub items: Vec<InventoryCalculateRoutingRequestItemItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryCalculateRoutingResponseRouteItemItemItem {
    pub sku: String,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryCalculateRoutingResponseRouteItem {
    pub warehouse: String,
    pub items: Vec<InventoryCalculateRoutingResponseRouteItemItemItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryCalculateRoutingResponse {
    pub routes: Vec<InventoryCalculateRoutingResponseRouteItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogTransitionLifecycleRequest {
    pub sku_id: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogTransitionLifecycleResponse {
    pub new_state: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogRequestTranslationRequest {
    pub sku_id: String,
    pub target_languages: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogRequestTranslationResponse {
    pub status: String,
    pub job_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetRelatedProductsResponse {
    pub required_accessories: Vec<String>,
    pub up_sells: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogValidateSpecsRequestAttributes {
    pub weight_kg: String,
    pub voltage: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogValidateSpecsRequest {
    pub category_id: String,
    pub attributes: CatalogValidateSpecsRequestAttributes,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogValidateSpecsResponse {
    pub valid: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogPublishVersionRequest {
    pub version_id: String,
    pub activate_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogPublishVersionResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetBundleAvailabilityResponse {
    pub bundle_sku: String,
    pub available_qty: i32,
    pub limiting_component: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PricingGetSuggestionsResponse {
    pub sku: String,
    pub current_price: String,
    pub suggested_price: String,
    pub confidence_score: f64,
    pub rationale: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetAvailabilityResponseBackorder_pool {
    pub available: i32,
    pub expected_date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetAvailabilityResponse {
    pub sku: String,
    pub on_hand: i32,
    pub backorder_pool: InventoryGetAvailabilityResponseBackorder_pool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryGetForecastResponse {
    pub sku: String,
    pub projected_stockout_date: String,
    pub recommended_reorder_qty: i32,
    pub draft_po_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogConvertUomRequest {
    pub sku: String,
    pub qty: i32,
    pub from_uom: String,
    pub to_uom: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogConvertUomResponse {
    pub converted_qty: String,
    pub base_unit: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogUploadImageResponseVariants {
    pub thumb: String,
    pub large: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogUploadImageResponse {
    pub original_url: String,
    pub variants: CatalogUploadImageResponseVariants,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryReceiveLotRequest {
    pub sku: String,
    pub lot_number: String,
    pub qty: i32,
    pub expiration_date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryReceiveLotResponse {
    pub status: String,
    pub lot_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogVectorSearchResponseSuggestionItem {
    pub sku: String,
    pub name: String,
    pub score: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogVectorSearchResponse {
    pub suggestions: Vec<CatalogVectorSearchResponseSuggestionItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryUpdateSupplierStockRequest {
    pub supplier_id: String,
    pub sku: String,
    pub supplier_qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryUpdateSupplierStockResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetRelationshipsResponseRelatedItem {
    pub sku: String,
    pub relationship: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogGetRelationshipsResponse {
    pub sku: String,
    pub related: Vec<CatalogGetRelationshipsResponseRelatedItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogEvaluateMoqRequest {
    pub sku: String,
    pub customer_tier: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogEvaluateMoqResponse {
    pub sku: String,
    pub required_moq: i32,
    pub rationale: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogSetVisibilityRuleRequest {
    pub customer_group_id: String,
    pub action: String,
    pub brand: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogSetVisibilityRuleResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryDispatchSerialNumberRequest {
    pub order_id: String,
    pub sku: String,
    pub serial_number: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InventoryDispatchSerialNumberResponse {
    pub status: String,
    pub warranty_end: String,
}

