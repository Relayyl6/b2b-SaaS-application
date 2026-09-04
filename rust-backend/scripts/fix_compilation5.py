import os, re

src = 'analytics/src'

# 1. Clean errors.rs
errors_path = os.path.join(src, 'errors.rs')
new_errors = '''
use actix_web::{HttpResponse, ResponseError};
use actix_web::http::StatusCode;

#[derive(Debug, thiserror::Error)]
pub enum AIError {
    #[error("AI Error: {0}")]
    General(String),
    #[error("Database Error: {0}")]
    Database(String),
}
impl ResponseError for AIError {
    fn status_code(&self) -> StatusCode { StatusCode::INTERNAL_SERVER_ERROR }
    fn error_response(&self) -> HttpResponse { HttpResponse::build(self.status_code()).body(self.to_string()) }
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("Catalog Error: {0}")]
    General(String),
}
impl ResponseError for CatalogError {
    fn status_code(&self) -> StatusCode { StatusCode::INTERNAL_SERVER_ERROR }
    fn error_response(&self) -> HttpResponse { HttpResponse::build(self.status_code()).body(self.to_string()) }
}

#[derive(Debug, thiserror::Error)]
pub enum RecommendationError {
    #[error("Recommendation Error: {0}")]
    General(String),
}
impl ResponseError for RecommendationError {
    fn status_code(&self) -> StatusCode { StatusCode::INTERNAL_SERVER_ERROR }
    fn error_response(&self) -> HttpResponse { HttpResponse::build(self.status_code()).body(self.to_string()) }
}
'''
open(errors_path, 'w', encoding='utf-8').write(new_errors)


# 2. Fix RecommendationItem and CacheService in models.rs
models_path = os.path.join(src, 'models.rs')
m = open(models_path, encoding='utf-8').read()

# Remove old CacheService
m = re.sub(r'#\[derive\(Clone\)\]\s*pub struct CacheService \{\}.*?impl CacheService \{.*?\}', '', m, flags=re.DOTALL)
# Remove old RecommendationItem
m = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone, FromRow\)\]\s*pub struct RecommendationItem \{.*?\}', '', m, flags=re.DOTALL)
m = re.sub(r'#\[derive\(Debug, Serialize, Deserialize, Clone\)\]\s*pub struct CrmTriggerCartRecovery.*?\}', '', m, flags=re.DOTALL)
m = re.sub(r'pub struct CrmTriggerCartRecovery.*?\}', '', m, flags=re.DOTALL)

# Add them back correctly
cache_and_rec = '''
#[derive(Clone)]
pub struct CacheService {}
impl CacheService {
    pub fn new() -> Self { Self {} }
    pub async fn get(&self, _k: &str) -> Option<String> { None }
    pub async fn set(&self, _k: &str, _v: &str, _ttl: usize) {}
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, sqlx::FromRow)]
pub struct RecommendationItem {
    pub product_id: uuid::Uuid,
    pub score: f64,
    pub reasons: Option<Vec<String>>,
    pub reason: Option<String>,
    pub category_id: Option<uuid::Uuid>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, sqlx::FromRow)]
pub struct RecommendedItem {
    pub product_id: uuid::Uuid,
    pub score: f64,
}

#[derive(Debug, Clone)]
pub enum RecommendationReason {
    Hybrid(String),
    CollaborativeFiltering,
    ContentBased,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CrmTriggerCartRecoveryRequest {
    pub user_id: String,
    pub cart_id: String,
    pub recovery_type: Option<String>,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct CrmTriggerCartRecoveryResponse {
    pub status: String,
    pub message: String,
}

#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct RecommendationMetadata {
    pub source: String,
}
#[derive(Debug, serde::Serialize, serde::Deserialize, Clone)]
pub struct PaginationInfo {
    pub total: i64,
}
'''
m += cache_and_rec

# Fix missing sqlx::Type
m = m.replace('pub enum ReportFormat', '#[derive(sqlx::Type)]\n#[sqlx(type_name = "report_format", rename_all = "snake_case")]\npub enum ReportFormat')
m = m.replace('pub enum ReportType', '#[derive(sqlx::Type)]\n#[sqlx(type_name = "report_type", rename_all = "snake_case")]\npub enum ReportType')
m = m.replace('pub struct ReportConfiguration', '#[derive(sqlx::Type)]\n#[sqlx(transparent)]\npub struct ReportConfiguration')

open(models_path, 'w', encoding='utf-8').write(m)

# 3. Add base64 dependency to Cargo.toml
cargo_path = 'analytics/Cargo.toml'
if os.path.exists(cargo_path):
    cargo = open(cargo_path, encoding='utf-8').read()
    if 'base64' not in cargo:
        cargo = cargo.replace('[dependencies]', '[dependencies]\nbase64 = "0.21"')
        open(cargo_path, 'w', encoding='utf-8').write(cargo)

# 4. Fix use chrono::Datelike; in ai_handlers.rs
for file in ['ai_handlers.rs', 'generated_routes.rs']:
    p = os.path.join(src, file)
    if os.path.exists(p):
        c = open(p, encoding='utf-8').read()
        if 'chrono::Datelike' not in c:
            c = 'use chrono::Datelike;\n' + c
            
        # Fix .sql() to .sql in query builder or something similar
        # If it's sqlx::QueryBuilder, it is `builder.sql()` or `builder.into_sql()`
        c = c.replace('.sql()', '.into_sql()')
        
        # fix revenue_30d_vs_90d
        c = c.replace('revenue_30d_vs_90d', 'revenue')
        
        open(p, 'w', encoding='utf-8').write(c)

print("Applied advanced compilation fixes")
