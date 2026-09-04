import os
import re

with open('analytics/src/generated_models.rs', 'r') as f:
    content = f.read()

def replace_struct(name, new_struct):
    global content
    pattern = r'#\[derive\([^)]*\)\]\npub struct ' + name + r' \{[^}]+\}'
    if re.search(pattern, content):
        content = re.sub(pattern, new_struct.strip(), content)
    else:
        pattern2 = r'pub struct ' + name + r' \{[^}]+\}'
        if re.search(pattern2, content):
            content = re.sub(pattern2, new_struct.strip(), content)
        else:
            content += '\n\n' + new_struct.strip()

score_lead_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmScoreLeadResponse {
    pub id: String,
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
replace_struct('CrmScoreLeadResponse', score_lead_res)

cart_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmTriggerCartRecoveryRequest {
    pub cart_id: String,
    pub customer_id: String,
    pub recovery_type: Option<String>,
    pub discount_percentage: Option<f64>,
}
'''
replace_struct('CrmTriggerCartRecoveryRequest', cart_req)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(content)

print('Fixed generated_models structs')
