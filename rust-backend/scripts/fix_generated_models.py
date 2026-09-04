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
        # If it doesn't have #[derive...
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
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
'''
replace_struct('CrmScoreLeadResponse', score_lead_res)

cart_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmTriggerCartRecoveryRequest {
    pub customer_id: String,
    pub recovery_type: String,
    pub discount_percentage: Option<f64>,
}
'''
replace_struct('CrmTriggerCartRecoveryRequest', cart_req)

cart_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmTriggerCartRecoveryResponse {
    pub id: String,
    pub status: String,
    pub recovery_type: String,
    pub scheduled_at: chrono::DateTime<chrono::Utc>,
    pub estimated_value: Option<f64>,
}
'''
replace_struct('CrmTriggerCartRecoveryResponse', cart_res)

churn_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct CrmPredictChurnRequest {
    pub customer_id: Option<String>,
    pub time_window_days: Option<i64>,
}
'''
replace_struct('CrmPredictChurnRequest', churn_req)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(content)

print('Fixed generated_models structs')
