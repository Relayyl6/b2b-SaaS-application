import re
import os

for root, dirs, files in os.walk('.'):
    for f in files:
        if f == 'Cargo.toml':
            path = os.path.join(root, f)
            with open(path, 'r') as file:
                content = file.read()
            if 'sqlx = "0.8"' in content or 'sqlx = "^0.8"' in content:
                content = re.sub(r'sqlx\s*=\s*"\^?0\.8"', 'sqlx = { workspace = true }', content)
                with open(path, 'w') as file:
                    file.write(content)
                print(f'Fixed {path}')
