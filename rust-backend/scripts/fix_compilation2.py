import os

# 1. Fix models.rs
models_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\models.rs"
with open(models_path, 'r', encoding='utf-8') as f:
    content = f.read()

# Replace all 'use utoipa::ToSchema;' with empty string
content = content.replace('use utoipa::ToSchema;', '')

# Add correct imports at the top
content = "use utoipa::ToSchema;\nuse serde_json::Value;\n" + content
with open(models_path, 'w', encoding='utf-8') as f:
    f.write(content)

# 2. Fix events.rs
events_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\events.rs"
with open(events_path, 'r', encoding='utf-8') as f:
    content = f.read()

content = content.replace('crate::redis_pub::RedisPublisher', 'crate::publisher::RedisPublisher')

# Fix domain event imports
if 'use crate::models::{EventType, DomainEvent};' not in content:
    content = content.replace('use crate::errors::RecommendationError;', 'use crate::models::{EventType, DomainEvent};\nuse crate::errors::RecommendationError;')
    
# Fix type inference
content = content.replace('let payload = serde_json::from_str(&event_json)', 'let payload: serde_json::Value = serde_json::from_str(&event_json)')
content = content.replace('redis.publish(&event_type_str, &payload).await', 'redis.publish::<_, String>(&event_type_str, event_json.clone()).await')
content = content.replace('rabbit.publish(&event_type_str, &payload).await', 'rabbit.publish::<_, String>(&event_type_str, event_json.clone()).await')

with open(events_path, 'w', encoding='utf-8') as f:
    f.write(content)

# 3. Fix handlers.rs
handlers_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\handlers.rs"
with open(handlers_path, 'r', encoding='utf-8') as f:
    content = f.read()

if 'async fn metric_table_map' not in content:
    mock_func = """
pub async fn metric_table_map() -> std::collections::HashMap<String, &'static str> {
    let mut map = std::collections::HashMap::new();
    map.insert("page_views".to_string(), "page_views");
    map.insert("clicks".to_string(), "clicks");
    map
}
"""
    content = content + "\n" + mock_func

content = content.replace('let table = match map.await.get(metric.as_str()) {', 'let map_val = map.await; let table = match map_val.get(metric.as_str()) {')

with open(handlers_path, 'w', encoding='utf-8') as f:
    f.write(content)

print("Fixes applied.")
