import re

with open('analytics/src/handlers/missing_models.rs', 'r') as f:
    miss = f.read()

# Add Clone to everything that has Serialize or Deserialize or just add derive to all pub structs
miss = re.sub(r'(#\[derive\([^)]*\)\]\n)?pub struct ', '#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]\npub struct ', miss)
# This might duplicate derives, let's just strip existing derives first
miss = re.sub(r'#\[derive\([^)]*\)\]\n', '', miss)
miss = miss.replace('pub struct ', '#[derive(serde::Serialize, serde::Deserialize, Debug, Clone)]\npub struct ')

with open('analytics/src/handlers/missing_models.rs', 'w') as f:
    f.write(miss)
