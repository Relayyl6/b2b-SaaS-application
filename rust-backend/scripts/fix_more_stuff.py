import re

with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

# Fix CatalogAutoTagImageRequest & Response
tag_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogAutoTagImageRequest {
    pub image_url: String,
    pub product_id: Option<String>,
    pub possible_categories: Option<Vec<String>>,
}
'''
gen = re.sub(r'pub struct CatalogAutoTagImageRequest \{[^}]+\}', tag_req.strip(), gen)

tag_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogAutoTagImageResponse {
    pub predicted_category: String,
    pub confidence: f64,
    pub attributes: std::collections::HashMap<String, String>,
    pub tags: Vec<String>,
    pub generated_at: String,
    pub cached: bool,
}
'''
gen = re.sub(r'pub struct CatalogAutoTagImageResponse \{[^}]+\}', tag_res.strip(), gen)

# Fix CatalogSemanticSearchRequest
sem_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogSemanticSearchRequest {
    pub query: String,
    pub limit: Option<i32>,
    pub min_score: Option<f64>,
    pub category_filter: Option<String>,
    pub filters: Option<std::collections::HashMap<String, String>>,
}
'''
gen = re.sub(r'pub struct CatalogSemanticSearchRequest \{[^}]+\}', sem_req.strip(), gen)


with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)


# Fix missing_models.rs
with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    miss = f.read()
miss = miss.replace('#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]', '#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]')
with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(miss)


# Fix mod.rs unwrap_or
with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

# req.recalculate.unwrap_or(false)
mod_rs = mod_rs.replace('req.recalculate.unwrap_or(false)', 'req.recalculate')
# req.threshold.unwrap_or(0.0)
mod_rs = mod_rs.replace('req.threshold.unwrap_or(0.0)', 'req.threshold')
# req.frequency.clone().unwrap_or_else(|| "daily".to_string())
mod_rs = mod_rs.replace('req.frequency.clone().unwrap_or_else(|| "daily".to_string())', 'req.frequency.clone()')
# req.notification_channels.clone().unwrap_or_else(|| { ... })
pattern = r'req\.notification_channels\.clone\(\)\.unwrap_or_else\(\|\| \{[^{}]+\}\)'
mod_rs = re.sub(pattern, 'req.notification_channels.clone()', mod_rs)

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)

print("Fixed more stuff")
