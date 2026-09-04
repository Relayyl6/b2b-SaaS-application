import json
import re
import os

transcript_path = r"C:\Users\USER\.gemini\antigravity\brain\1dc5b863-695e-480d-b93a-3ec868ce4ffa\.system_generated\logs\transcript_full.jsonl"
models_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\models.rs"
catalog_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\catalog.rs"

with open(transcript_path, 'r', encoding='utf-8') as f:
    lines = f.readlines()

# Find the last USER_INPUT
user_content = ""
for line in reversed(lines):
    data = json.loads(line)
    if data.get("type") == "USER_INPUT":
        user_content = data.get("content", "")
        break

# Extract code blocks
code_blocks = re.findall(r'```rust\n(.*?)\n```', user_content, re.DOTALL)

models_content = ""
catalog_service_content = ""

for block in code_blocks:
    if "CatalogConfigurePartitioningRequest" in block:
        # This is the catalog_handlers.rs block
        # Split into DTOs and Service
        dto_match = re.search(r'// Catalog DTOs(.*?)// Catalog Service', block, re.DOTALL)
        if dto_match:
            models_content += "\n// Catalog DTOs\n" + dto_match.group(1).strip() + "\n"
        
        service_match = re.search(r'(// ============================================================================\n// Catalog Service.*)', block, re.DOTALL)
        if service_match:
            catalog_service_content = service_match.group(1).strip()
            # The service_match might contain actix handlers, we can just save it all to catalog.rs

if models_content:
    with open(models_path, 'a', encoding='utf-8') as f:
        f.write("\n" + models_content + "\n")
    print("Appended Catalog DTOs to models.rs")

if catalog_service_content:
    with open(catalog_path, 'w', encoding='utf-8') as f:
        f.write(catalog_service_content + "\n")
    print("Wrote Catalog Service to catalog.rs")

# The user also mentions fixing spaces in events.rs
events_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\events.rs"
if os.path.exists(events_path):
    with open(events_path, 'r', encoding='utf-8') as f:
        events_code = f.read()
    
    # Replace the multiple blank lines
    events_code = re.sub(r'Fut: std::future::Future<Output = Result<\(\), String>> \+ Send,\s*\{\s*async fn handle', 
                         r'Fut: std::future::Future<Output = Result<(), String>> + Send,\n{\n    async fn handle', events_code)
    
    with open(events_path, 'w', encoding='utf-8') as f:
        f.write(events_code)
    print("Fixed formatting in events.rs")
