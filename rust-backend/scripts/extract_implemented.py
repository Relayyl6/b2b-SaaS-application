import re
import os

content = open('analytics/src/generated_routes.rs', encoding='utf-8').read()

# Match all public async functions
functions = re.finditer(r'(pub async fn [a-zA-Z0-9_]+\s*\(.*?\)\s*->\s*impl Responder\s*\{.*?\n\})', content, re.DOTALL)

implemented = []

for fn in functions:
    body = fn.group(1)
    if 'TODO: Implement actual business logic' not in body:
        implemented.append(body)

# Write to the artifact directory
artifact_dir = os.path.abspath('../../.gemini/antigravity/brain/1dc5b863-695e-480d-b93a-3ec868ce4ffa')
if not os.path.exists(artifact_dir):
    os.makedirs(artifact_dir)

out_path = os.path.join(artifact_dir, 'implemented_logic_review.md')

with open(out_path, 'w', encoding='utf-8') as f:
    f.write('# Implemented Routes for Review\n\n')
    f.write('Here is the exact code for all routes that currently have database/external logic implemented, rather than just TODO stubs. Please review and provide your suggested business logic improvements.\n\n')
    for impl in implemented:
        f.write('```rust\n')
        f.write(impl)
        f.write('\n```\n\n---\n\n')

print(f'Wrote {len(implemented)} implemented routes to {out_path}')
