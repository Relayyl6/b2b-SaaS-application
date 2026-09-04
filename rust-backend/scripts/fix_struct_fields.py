import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    miss = f.read()

# Replace CrmLeadScoreResponse
crm_lead_score_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmLeadScoreResponse {
    pub customer_id: String,
    pub score: f64,
    pub probability: f64,
    pub status: String,
    pub components: crate::handlers::missing_models::LeadScoreComponents,
    pub metrics: crate::handlers::missing_models::LeadScoreMetrics,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}
'''
miss = re.sub(r'#\[derive\([^)]*\)\]\npub struct CrmLeadScoreResponse \{[^}]+\}', crm_lead_score_res.strip(), miss)


# Replace CrmSetupContractAlertResponse
crm_alert_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]
pub struct CrmSetupContractAlertResponse {
    pub alert_id: String,
    pub contract_id: String,
    pub alert_type: String,
    pub threshold: f64,
    pub status: String,
    pub next_check: chrono::DateTime<chrono::Utc>,
    pub notification_channels: Vec<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
'''
miss = re.sub(r'#\[derive\([^)]*\)\]\npub struct CrmSetupContractAlertResponse \{[^}]+\}', crm_alert_res.strip(), miss)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(miss)


with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

# Fix AppError mapping
mod_rs = mod_rs.replace('.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;', '.execute(&mut *tx).await?;')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)

print("Fixed missing struct fields")
