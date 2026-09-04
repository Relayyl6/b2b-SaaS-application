import re

content = open('analytics/src/generated_routes.rs', encoding='utf-8').read()
functions = re.finditer(r'(pub async fn [a-zA-Z0-9_]+\s*\(.*?\)\s*->\s*impl Responder\s*\{.*?\n\})', content, re.DOTALL)

implemented = []
for fn in functions:
    body = fn.group(1)
    if 'TODO: Implement actual business logic' not in body:
        implemented.append(body)

out_path = 'implemented_logic.md'
with open(out_path, 'w', encoding='utf-8') as f:
    f.write('# Implemented Routes for Review\n\n')
    f.write('Here is the exact code for all routes that currently have database/external logic implemented, rather than just TODO stubs. Please review and provide your suggested business logic improvements.\n\n')
    for impl in implemented:
        f.write('```rust\n')
        f.write(impl)
        f.write('\n```\n\n---\n\n')
