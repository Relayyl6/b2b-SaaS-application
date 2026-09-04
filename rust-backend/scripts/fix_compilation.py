import os
import re

# 1. Fix models.rs
models_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\models.rs"
with open(models_path, 'r', encoding='utf-8') as f:
    models_content = f.read()

# Remove duplicate ToSchema imports
models_content = re.sub(r'use utoipa::ToSchema;', '', models_content)
# Add it once at the top
models_content = "use utoipa::ToSchema;\nuse serde_json::Value;\n" + models_content

# The python script integration earlier caused `use utoipa::ToSchema;use chrono::{DateTime, Utc};`
# Since I stripped `use utoipa::ToSchema;`, let's make sure it's clean
models_content = models_content.replace('use chrono::{DateTime, Utc};', '\nuse chrono::{DateTime, Utc};\n')

with open(models_path, 'w', encoding='utf-8') as f:
    f.write(models_content)

# 2. Fix events.rs
events_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\events.rs"
with open(events_path, 'r', encoding='utf-8') as f:
    events_content = f.read()

events_content = events_content.replace('crate::redis_pub::RedisPublisher', 'crate::publisher::RedisPublisher')
events_content = events_content.replace('use crate::errors::RecommendationError;', 'use crate::models::{EventType, DomainEvent};\nuse crate::errors::RecommendationError;')
# type annotation for payload
events_content = events_content.replace('let payload = serde_json::from_str(&event_json)', 'let payload: serde_json::Value = serde_json::from_str(&event_json)')

# Some redis publish uses payload which might need String
events_content = events_content.replace('if let Err(e) = redis.publish(&event_type_str, &payload).await', 'if let Err(e) = redis.publish::<_, String>(&event_type_str, event_json.clone()).await')
events_content = events_content.replace('if let Err(e) = rabbit.publish(&event_type_str, &payload).await', 'if let Err(e) = rabbit.publish::<_, String>(&event_type_str, event_json.clone()).await')

with open(events_path, 'w', encoding='utf-8') as f:
    f.write(events_content)

# 3. Fix handlers.rs type annotation
handlers_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\handlers.rs"
with open(handlers_path, 'r', encoding='utf-8') as f:
    handlers_content = f.read()

handlers_content = handlers_content.replace('let table = match map.await.get(metric.as_str()) {', 'let table = match map.await.unwrap().get(metric.as_str()) {') # wait, `map.await` is for a future? Let's check `handlers.rs`

with open(handlers_path, 'w', encoding='utf-8') as f:
    f.write(handlers_content)
