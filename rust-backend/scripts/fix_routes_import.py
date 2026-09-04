import re

with open('analytics/src/generated_routes.rs', 'r') as f:
    content = f.read()

if 'use crate::handlers::catalog_auto_tag_image;' not in content:
    content = 'use crate::handlers::catalog_auto_tag_image;\n' + content

with open('analytics/src/generated_routes.rs', 'w') as f:
    f.write(content)
