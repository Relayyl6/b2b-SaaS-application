import os
import re

# Fix CrmChurnFactor
with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

new_churn_factor = '''
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrmChurnFactor {
    pub factor: String,
    pub impact: f64,
    pub description: String,
    pub action_items: Vec<String>,
}
'''
content = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct CrmChurnFactor \{[^}]+\}', new_churn_factor.strip(), content)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)

# Fix CrmPredictChurnResponse
with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

new_churn_response = '''
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CrmPredictChurnResponse {
    pub customer_id: String,
    pub churn_probability: f64,
    pub risk_level: String,
    pub risk_factors: Vec<crate::handlers::missing_models::CrmChurnFactor>,
    pub confidence: f64,
    pub recommendations: Vec<String>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
'''
gen = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct CrmPredictChurnResponse \{[^}]+\}', new_churn_response.strip(), gen)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)

print('Fixed struct fields')
