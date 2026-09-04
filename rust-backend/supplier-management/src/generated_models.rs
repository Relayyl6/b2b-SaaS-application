use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartSplitMultiVendorRequestItemItem {
    pub sku: String,
    pub vendor_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartSplitMultiVendorRequest {
    pub cart_id: String,
    pub items: Vec<CartSplitMultiVendorRequestItemItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartSplitMultiVendorResponseSub_cartItem {
    pub vendor_id: String,
    pub total: String,
    pub shipping: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CartSplitMultiVendorResponse {
    pub sub_carts: Vec<CartSplitMultiVendorResponseSub_cartItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketplaceGetVendorRiskScoreRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct MarketplaceGetVendorRiskScoreResponse {
    pub risk_score: f64,
    pub flags: Vec<String>,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CatalogUploadBulkCsvResponse {
    pub job_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LedgerGetVendorBalanceRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LedgerGetVendorBalanceResponse {
    pub available_balance: String,
    pub pending_balance: String,
    pub last_payout: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AiGetVendorMatchesRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AiGetVendorMatchesResponseRecommended_vendorItem {
    pub vendor_id: String,
    pub match_score: f64,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AiGetVendorMatchesResponse {
    pub recommended_vendors: Vec<AiGetVendorMatchesResponseRecommended_vendorItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlaGetViolationsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlaGetViolationsResponseViolationItem {
    pub vendor_id: String,
    pub order_id: String,
    pub hours_late: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlaGetViolationsResponse {
    pub violations: Vec<SlaGetViolationsResponseViolationItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StorefrontGetVendorThemeRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StorefrontGetVendorThemeResponseTheme_colors {
    pub primary: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StorefrontGetVendorThemeResponse {
    pub theme_colors: StorefrontGetVendorThemeResponseTheme_colors,
    pub hero_image: String,
    pub featured_skus: Vec<String>,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetVendorLogsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetVendorLogsResponseLogItem {
    pub user: String,
    pub action: String,
    pub old: String,
    pub new: String,
    pub time: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetVendorLogsResponse {
    pub logs: Vec<AuditGetVendorLogsResponseLogItem>,
}

