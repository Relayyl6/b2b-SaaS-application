import os
import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

new_rec_prod = '''
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RecommendedProduct {
    pub product_id: String,
    pub name: String,
    pub similarity_score: f64,
    pub reasoning: String,
    pub metadata: Option<serde_json::Value>,
}
'''
content = re.sub(r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct RecommendedProduct \{[^}]+\}', new_rec_prod.strip(), content)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)

print('Fixed RecommendedProduct')
