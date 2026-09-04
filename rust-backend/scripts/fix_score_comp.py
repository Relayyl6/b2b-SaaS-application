import os
import re

# Fix ScoreComponent
with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

new_score_comp = '''
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ScoreComponent {
    pub name: String,
    pub score: f64,
    pub weight: f64,
    pub description: String,
    pub improvement_tips: Vec<String>,
}
'''
content = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct ScoreComponent \{[^}]+\}', new_score_comp.strip(), content)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)

# Fix CrmScoreLeadResponse
with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

new_lead_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmScoreLeadResponse {
    pub lead_id: String,
    pub status: String,
    pub lead_score: f64,
    pub probability: f64,
    pub score_components: Vec<crate::handlers::missing_models::ScoreComponent>,
    pub qualification_status: String,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}
'''
gen = re.sub(r'#\[derive\(serde::Serialize, serde::Deserialize, Debug, Clone\)\]\npub struct CrmScoreLeadResponse \{[^}]+\}', new_lead_res.strip(), gen)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)

print('Fixed ScoreComponent and CrmScoreLeadResponse')
