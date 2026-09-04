import os

with open('analytics/src/handlers/mod.rs', 'r') as f:
    content = f.read()

content = content.replace('customer_id: customer_id_str.clone(),', 'customer_id: customer_id_str.to_string(),')

with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(content)

print('Fixed to_string')
