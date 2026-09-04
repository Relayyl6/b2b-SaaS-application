import re

with open('analytics/src/generated_models.rs', 'r') as f:
    content = f.read()

content = content.replace('pub struct CrmCalculateLeadScoreRequest {\n    pub account_id: String,', 'pub struct CrmCalculateLeadScoreRequest {\n    pub account_id: String,\n    pub user_id: Option<String>,')

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(content)
