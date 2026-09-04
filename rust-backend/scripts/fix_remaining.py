import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

# Delete first occurrence of ScoreComponent
pattern = r'#\[derive\(Serialize, Deserialize, Debug, Clone\)\]\npub struct ScoreComponent \{[^}]+\}'
content = re.sub(pattern, '', content, count=1)

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)

with open('analytics/src/recommendations.rs', 'r') as f:
    rec = f.read()

rec = rec.replace('pub struct RecommendationsResponse {', '#[derive(serde::Deserialize)]\npub struct RecommendationsResponse {')

with open('analytics/src/recommendations.rs', 'w') as f:
    f.write(rec)
