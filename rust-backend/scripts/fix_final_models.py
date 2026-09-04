import re

with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

# Fix CatalogSemanticSearchResponse
semantic_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogSemanticSearchResponse {
    pub query_id: String,
    pub total: i64,
    pub results: Vec<crate::handlers::missing_models::CatalogSearchResultEnhanced>,
    pub execution_time_ms: i64,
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
    pub total: i32,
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
    pub alert_type: String,
    pub threshold: f64,
    pub days_warning: Option<i32>,
    pub frequency: String,
    pub notification_channels: Vec<String>,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CrmSetupContractAlertRequest \{[^}]+\}', alert_req.strip(), gen)

# Fix CrmCalculateLeadScoreRequest
lead_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmCalculateLeadScoreRequest {
    pub account_id: String,
    pub user_id: String,
    pub recalculate: bool,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CrmCalculateLeadScoreRequest \{[^}]+\}', lead_req.strip(), gen)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)


# Fix map_err in mod.rs
with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

mod_rs = mod_rs.replace('|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string())', '|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string())')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)


# Fix unwrap_or on f64 in generated_routes.rs if any
with open('analytics/src/generated_routes.rs', 'r') as f:
    gen_routes = f.read()
gen_routes = gen_routes.replace('req.threshold.unwrap_or(', 'Some(req.threshold).unwrap_or(')
gen_routes = gen_routes.replace('req.alert_type.unwrap_or(', 'Some(req.alert_type.clone()).unwrap_or(')
with open('analytics/src/generated_routes.rs', 'w') as f:
    f.write(gen_routes)


print("Fixed more errors")
