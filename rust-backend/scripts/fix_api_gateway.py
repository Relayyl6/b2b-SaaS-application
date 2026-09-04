import re

with open('api-gateway/Cargo.toml', 'r') as f:
    content = f.read()

content = re.sub(r'sqlx\s*=\s*"0\.8"', 'sqlx = { workspace = true }', content)

with open('api-gateway/Cargo.toml', 'w') as f:
    f.write(content)
