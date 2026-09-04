import re

with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

# Fix CatalogSemanticSearchResponse
semantic_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogSemanticSearchResponse {
    pub total: i64,
    pub results: Vec<crate::handlers::missing_models::CatalogSearchResultEnhanced>,
    pub execution_time_ms: f64,
    pub model_version: String,
    pub cached: bool,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CatalogSemanticSearchResponse \{[^}]+\}', semantic_res.strip(), gen)

cross_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogGetCrossSellsResponse {
    pub product_id: String,
    pub recommendations: Vec<crate::handlers::missing_models::CrossSellItem>,
    pub total: i64,
    pub strategy: String,
    pub cached: bool,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CatalogGetCrossSellsResponse \{[^}]+\}', cross_res.strip(), gen)

# Fix CrmSetupContractAlertRequest
alert_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmSetupContractAlertRequest {
    pub contract_id: String,
    pub alert_type: Option<String>,
    pub threshold: Option<f64>,
    pub days_warning: Option<i32>,
    pub frequency: Option<String>,
    pub notification_channels: Option<Vec<String>>,
}
'''
gen = re.sub(r'pub struct CrmSetupContractAlertRequest \{[^}]+\}', alert_req.strip(), gen)

# Fix CrmCalculateLeadScoreRequest
lead_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmCalculateLeadScoreRequest {
    pub account_id: String,
    pub user_id: Option<String>,
    pub recalculate: Option<bool>,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CrmCalculateLeadScoreRequest \{[^}]+\}', lead_req.strip(), gen)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)


# Fix recommendations.rs Deserialize
with open('analytics/src/recommendations.rs', 'r') as f:
    rec = f.read()

rec = rec.replace('pub struct RecommendedItem {', '#[derive(serde::Deserialize)]\npub struct RecommendedItem {')
rec = rec.replace('pub struct PaginationInfo {', '#[derive(serde::Deserialize)]\npub struct PaginationInfo {')
rec = rec.replace('pub struct RecommendationMetadata {', '#[derive(serde::Deserialize)]\npub struct RecommendationMetadata {')

with open('analytics/src/recommendations.rs', 'w') as f:
    f.write(rec)


# Fix crm_enhanced.rs clamp ambiguity
with open('analytics/src/handlers/crm_enhanced.rs', 'r') as f:
    crm = f.read()

crm = crm.replace('let mut risk_score = 0.0;', 'let mut risk_score: f64 = 0.0;')
crm = crm.replace('let mut current_score = 0.0;', 'let mut current_score: f64 = 0.0;')

with open('analytics/src/handlers/crm_enhanced.rs', 'w') as f:
    f.write(crm)

print("Fixed more models and recommendations")
