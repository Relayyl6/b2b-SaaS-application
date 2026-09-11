import re

with open('analytics/src/main.rs', 'r') as f:
    content = f.read()

schemas_to_add = [
    'crate::generated_models::AiGetRecommendationsRequest',
    'crate::generated_models::CatalogAutoTagImageRequest',
    'crate::generated_models::CrmSetupContractAlertRequest'
]

for s in schemas_to_add:
    if s not in content:
        content = content.replace(
            'components(schemas(crate::models::AnalyticsEvent,',
            f'components(schemas({s},\ncrate::models::AnalyticsEvent,'
        )

with open('analytics/src/main.rs', 'w') as f:
    f.write(content)
