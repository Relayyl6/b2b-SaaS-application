import os, re

src = 'analytics/src'

# 1. Fix models.rs duplicates
path = os.path.join(src, 'models.rs')
content = open(path, encoding='utf-8').read()
# We know the first few lines are correct imports.
# Let's remove the second block of imports that starts around line 10
content = re.sub(r'use serde_json::Value;\nuse chrono::\{DateTime, Utc\};\nuse serde::\{Deserialize, Serialize\};\nuse sqlx::FromRow;\nuse std::collections::HashMap;\nuse uuid::Uuid;\n', '', content)

# Add RecommendationItem if not present
if 'pub struct RecommendationItem' not in content:
    rec_item = """
#[derive(Serialize, Deserialize, Debug, Clone, FromRow)]
pub struct RecommendationItem {
    pub product_id: Uuid,
    pub score: f64,
    pub reasons: Vec<String>,
}
"""
    content += rec_item

open(path, 'w', encoding='utf-8').write(content)

# 2. Fix events.rs duplicates
path = os.path.join(src, 'events.rs')
content = open(path, encoding='utf-8').read()
# Remove duplicate imports
content = re.sub(r'use serde_json::Value;\s*use uuid::Uuid;\s*use chrono::\{DateTime, Utc\};\s*use std::sync::Arc;\s*use tracing::\{info, error, warn\};\s*use async_trait::async_trait;\s*use crate::models::\{EventType, DomainEvent\};\s*', '', content)
open(path, 'w', encoding='utf-8').write(content)

# 3. Fix error -> errors, remove rand, remove cache for ALL files
for f in os.listdir(src):
    if f.endswith('.rs'):
        path = os.path.join(src, f)
        content = open(path, encoding='utf-8').read()
        orig = content
        
        # crate::error -> crate::errors
        content = content.replace('crate::error::', 'crate::errors::')
        
        # crate::cache - mostly it's just 'use crate::cache::CacheService;'
        content = re.sub(r'use crate::cache::[^;]+;', '', content)
        
        # remove rand import
        content = re.sub(r'use rand::[^;]+;', '', content)
        content = re.sub(r'rand::', '', content)
        
        if content != orig:
            open(path, 'w', encoding='utf-8').write(content)
            print(f'Fixed {f}')

print("Done fixing codebase!")
