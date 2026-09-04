import json
import re
import os

transcript_path = r"C:\Users\USER\.gemini\antigravity\brain\1dc5b863-695e-480d-b93a-3ec868ce4ffa\.system_generated\logs\transcript_full.jsonl"
models_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\models.rs"
ai_handlers_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\ai_handlers.rs"
catalog_handlers_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src\catalog_handlers.rs"

with open(transcript_path, 'r', encoding='utf-8') as f:
    lines = f.readlines()

# Find the last USER_INPUT
user_content = ""
for line in reversed(lines):
    data = json.loads(line)
    if data.get("type") == "USER_INPUT":
        user_content = data.get("content", "")
        break

# Normalize newlines
user_content = user_content.replace('\r\n', '\n')

# Find all rust code blocks
code_blocks = re.findall(r'```rust\n(.*?)\n```', user_content, re.DOTALL)

models_append = ""

for i, block in enumerate(code_blocks):
    if "AiGetChurnRiskRequest" in block:
        # ai_handlers.rs block
        # Extract DTOs
        # from // Request/Response DTOs to // AI Service Core
        dto_match = re.search(r'// Request/Response DTOs(.*?)// (?:AI Service Core|=================)', block, re.DOTALL)
        if dto_match:
            models_append += "\n// AI DTOs\n" + dto_match.group(1).strip() + "\n"
        
        # also find // Data Structures to // Cache Service
        ds_match = re.search(r'// Data Structures(.*?)// Cache Service', block, re.DOTALL)
        if ds_match:
            models_append += "\n// AI Internal Structs\n" + ds_match.group(1).strip() + "\n"
            
        # Let's save the whole block to ai_handlers.rs (we will clean up the structs later or just leave them if they cause issues, wait, if we append to models.rs, we MUST remove them from ai_handlers.rs to prevent duplicate definition)
        
        # Remove DTOs from block
        if dto_match:
            block = block.replace(dto_match.group(1), "\n\n")
        if ds_match:
            block = block.replace(ds_match.group(1), "\n\n")
            
        with open(ai_handlers_path, 'w', encoding='utf-8') as f:
            f.write(block)
            
    elif "crm_trigger_cart_recovery" in block:
        # This is the continuation of ai_handlers.rs (or CRM handlers)
        with open(ai_handlers_path, 'a', encoding='utf-8') as f:
            f.write("\n\n" + block + "\n")
            
    elif "CatalogConfigurePartitioningRequest" in block:
        # catalog_handlers.rs block
        dto_match = re.search(r'// Catalog DTOs(.*?)// Catalog Service', block, re.DOTALL)
        if dto_match:
            models_append += "\n// Catalog DTOs\n" + dto_match.group(1).strip() + "\n"
            block = block.replace(dto_match.group(1), "\n\n")
            
        with open(catalog_handlers_path, 'w', encoding='utf-8') as f:
            f.write(block)

if models_append:
    with open(models_path, 'a', encoding='utf-8') as f:
        f.write("\n" + models_append + "\n")

# Remove \r from all rust files in analytics/src to fix the bare CR issue
src_dir = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src"
for root, _, files in os.walk(src_dir):
    for file in files:
        if file.endswith('.rs'):
            filepath = os.path.join(root, file)
            with open(filepath, 'r', encoding='utf-8') as f:
                content = f.read()
            if '\r' in content:
                content = content.replace('\r', '')
                with open(filepath, 'w', encoding='utf-8') as f:
                    f.write(content)
                print(f"Removed CR from {filepath}")
