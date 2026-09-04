import re

with open('analytics/src/generated_models.rs', 'r') as f:
    content = f.read()

content = content.replace('pub struct CrmSetupContractAlertRequest {', 'pub struct CrmSetupContractAlertRequest {\n    pub alert_type: Option<String>,')

with open('analytics/src/generated_models.rs', 'w') as f:
    f.write(content)

print('Fixed alert_type')
