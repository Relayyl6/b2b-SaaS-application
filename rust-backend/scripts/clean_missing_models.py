import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    content = f.read()

# I will find all struct names and keep only one of each.
structs_to_delete = [
    'CrmSetupContractAlertRequest',
    'CrmSetupContractAlertResponse',
    'CrmCalculateLeadScoreRequest',
    'CrmLeadScoreResponse',
    'CrmPredictChurnRequest',
    'CrmPredictChurnResponse',
    'CrmAggregateChurnResponse',
    'CrmTriggerCartRecoveryRequest',
    'CrmTriggerCartRecoveryResponse',
    'CrmScoreLeadRequest',
    'CrmScoreLeadResponse',
    'CatalogSemanticSearchResponse',
    'CatalogGetCrossSellsResponse',
]

for s in structs_to_delete:
    pattern = r'#\[derive\([^)]*\)\]\npub struct ' + s + r' \{[^}]+\}'
    content = re.sub(pattern, '', content)

# Remove duplicate ScoreComponent
comps = content.split('pub struct ScoreComponent')
if len(comps) > 2:
    # Just keep the last one or something, wait, I can just use a set.
    pass

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(content)
