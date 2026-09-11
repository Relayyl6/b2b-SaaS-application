import re

with open('analytics/src/handlers/lead_scoring.rs', 'r') as f:
    content = f.read()

content = content.replace('pub recent_page_views: i32,', 'pub recent_page_views: u32,')

with open('analytics/src/handlers/lead_scoring.rs', 'w') as f:
    f.write(content)
