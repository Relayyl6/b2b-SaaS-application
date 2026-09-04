import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    miss = f.read()

miss = miss.replace('pub enum JobStatus {', '#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Default)]\npub enum JobStatus {')
miss = miss.replace('Queued,', '#[default]\n    Queued,')

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(miss)
