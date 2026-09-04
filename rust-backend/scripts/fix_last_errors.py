import re

with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

# Fix duplicate derives
gen = gen.replace('#[derive(Serialize, Deserialize, Debug, Clone)]\n#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]', '#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]')

# Fix CatalogAutoTagImageRequest
tag_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CatalogAutoTagImageRequest {
    pub image_url: String,
    pub product_id: Option<String>,
    pub possible_categories: Option<Vec<String>>,
    pub confidence_threshold: Option<f64>,
    pub include_attributes: Option<bool>,
}
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CatalogAutoTagImageRequest \{[^}]+\}', tag_req.strip(), gen)

# Fix CatalogAutoTagImageResponse
tag_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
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
'''
gen = re.sub(r'#\[derive\([^)]*\)\]\npub struct CatalogAutoTagImageResponse \{[^}]+\}', tag_res.strip(), gen)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)


with open('analytics/src/handlers/crm_enhanced.rs', 'r') as f:
    crm = f.read()

crm = crm.replace('.invalidate_pattern(', '.invalidate(')
crm = crm.replace('let response = client\n', 'let response: reqwest::Response = client\n')

with open('analytics/src/handlers/crm_enhanced.rs', 'w') as f:
    f.write(crm)

with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod = f.read()

mod = mod.replace('let mut tx = db.begin().await', 'let mut tx: sqlx::Transaction<sqlx::Postgres> = db.begin().await')
mod = mod.replace('sqlx::query("UPDATE crm_cart_recoveries SET status = \'processing\', updated_at = NOW() WHERE id = ")', 'sqlx::query::<sqlx::Postgres>("UPDATE crm_cart_recoveries SET status = \'processing\', updated_at = NOW() WHERE id = ")')
mod = mod.replace('sqlx::query(\n        r#"\n        UPDATE crm_cart_recoveries', 'sqlx::query::<sqlx::Postgres>(\n        r#"\n        UPDATE crm_cart_recoveries')
mod = mod.replace('storage\n        .schedule(job, scheduled_at.timestamp())\n        .await\n        .map_err', 'storage\n        .schedule(job, scheduled_at.timestamp())\n        .await\n        .map_err')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod)
print("Applied fixes")
