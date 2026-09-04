import os
import re

# generated_models.rs
with open('analytics/src/generated_models.rs', 'r') as f:
    gen = f.read()

def replace_struct(name, new_struct):
    global gen
    pattern = r'#\[derive\([^)]*\)\]\npub struct ' + name + r' \{[^}]+\}'
    if re.search(pattern, gen):
        gen = re.sub(pattern, new_struct.strip(), gen)
    else:
        pattern2 = r'pub struct ' + name + r' \{[^}]+\}'
        if re.search(pattern2, gen):
            gen = re.sub(pattern2, new_struct.strip(), gen)
        else:
            gen += '\n\n' + new_struct.strip()

rec_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct AiGetRecommendationsResponse {
    pub product_id: String,
    pub recommendations: Vec<crate::handlers::missing_models::RecommendedProduct>,
    pub confidence: f64,
    pub model_version: String,
    pub strategy: String,
    pub generated_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}
'''
replace_struct('AiGetRecommendationsResponse', rec_res)

rec_req = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct AiGetRecommendationsRequest {
    pub product_id: String,
    pub user_history: Option<Vec<String>>,
    pub limit: Option<i32>,
    pub strategy: Option<String>,
}
'''
replace_struct('AiGetRecommendationsRequest', rec_req)

score_img_res = '''
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]
pub struct AiScoreImageQualityResponse {
    pub quality_score: f64,
    pub issues: Vec<crate::handlers::missing_models::ImageIssue>,
    pub generated_at: chrono::DateTime<chrono::Utc>,
}
'''
replace_struct('AiScoreImageQualityResponse', score_img_res)

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(gen)


# missing_models.rs
with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

new_rec_prod = '''
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecommendedProduct {
    pub product_id: String,
    pub name: String,
    pub similarity_score: f64,
    pub reasoning: String,
    pub reason: Option<String>,
    pub price: Option<f64>,
    pub image_url: Option<String>,
    pub metadata: Option<serde_json::Value>,
}
'''
content = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct RecommendedProduct \{[^}]+\}', new_rec_prod.strip(), content)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)

print('Fixed generated_models and missing_models structs')
