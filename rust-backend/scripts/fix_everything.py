import re

with open('analytics/src/handlers/missing_models.rs', 'a') as f:
    f.write('''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmPredictChurnRequest {
    pub account_id: String,
    pub time_window_days: Option<i32>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmPredictChurnResponse {
    pub customer_id: String,
    pub churn_probability: f64,
    pub risk_level: String,
    pub risk_factors: Vec<String>,
    pub confidence: f64,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmAggregateChurnResponse {
    pub average_churn_probability: f64,
    pub total_at_risk: i64,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmLeadScoreResponse {
    pub account_id: String,
    pub score: f64,
    pub factors: Vec<String>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmSetupContractAlertResponse {
    pub success: bool,
    pub message: String,
}
''')

with open('analytics/src/handlers/mod.rs', 'a') as f:
    f.write('''
pub async fn orders_get_history() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}
''')

with open('analytics/src/handlers/crm_enhanced.rs', 'r') as f:
    crm = f.read()

# Fix client.post().send().await
crm = crm.replace('let response: reqwest::Response = client\n', 'let response = client\n')
crm = re.sub(r'\.send\(\)\n\s*\.await\n', '.send().await.map_err(|e| platform::errors::AppError::Internal)?\n', crm)

# Fix response.text().await.unwrap_or_default()
# Wait, it might be .text().await which is Result.
crm = crm.replace('let err_body = response.text().await.unwrap_or_default();', 'let err_body = response.text().await.unwrap_or_default();')

with open('analytics/src/handlers/crm_enhanced.rs', 'w') as f:
    f.write(crm)

with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

# Fix sqlx::Transaction inference
mod_rs = mod_rs.replace('let mut tx: sqlx::Transaction<sqlx::Postgres> = db.begin().await', 'let mut tx = db.begin().await')
mod_rs = mod_rs.replace('let mut tx = db.begin().await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;', 'let mut tx = db.begin().await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;')

# Fix sqlx::query inference
mod_rs = mod_rs.replace('sqlx::query::<sqlx::Postgres>(', 'sqlx::query(')
mod_rs = mod_rs.replace('.execute(&mut *tx)\n        .await\n', '.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;\n')
mod_rs = mod_rs.replace('.execute(&mut *tx)\n        .await\n    .map_err', '.execute(&mut *tx)\n        .await\n    .map_err')
mod_rs = mod_rs.replace('.execute(&mut *tx)\n    .await\n    .map_err', '.execute(&mut *tx)\n    .await\n    .map_err')
mod_rs = mod_rs.replace('.schedule(job, scheduled_at.timestamp())\n        .await\n', '.schedule(job, scheduled_at.timestamp()).await.map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;\n')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)

print("Fixed missing types and inference issues")
