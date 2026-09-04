import json
import re
import os

transcript_path = r"C:\Users\USER\.gemini\antigravity\brain\1dc5b863-695e-480d-b93a-3ec868ce4ffa\.system_generated\logs\transcript_full.jsonl"
base_dir = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src"

# 1. Read the last USER_INPUT from transcript_full.jsonl
user_input_content = ""
with open(transcript_path, "r", encoding="utf-8") as f:
    lines = f.readlines()
    for line in reversed(lines):
        data = json.loads(line)
        if data.get("type") == "USER_INPUT":
            user_input_content = data.get("content", "")
            if "Enhanced Recommendations Service" in user_input_content:
                break

if not user_input_content:
    print("Could not find user input")
    exit(1)

# 2. Extract code blocks for each file
files_to_process = {
    "recommendations.rs": "",
    "reporting.rs": "",
    "errors.rs": "", # Note: user called it error.rs but file is errors.rs
    "events.rs": ""
}

# Regex to find file names and their rust blocks
pattern = re.compile(r"## \d+\. Enhanced .*? \(`(.*?)`\)\s*```rust\s*(.*?)\s*```", re.DOTALL)
matches = pattern.findall(user_input_content)

for filename, code in matches:
    if filename == "error.rs":
        filename = "errors.rs"
    files_to_process[filename] = code

# 3. Process each file
# We want to extract DTOs (structs and enums) that represent data, but leave Service/Handler structs
# We'll just look for blocks starting with `// ============================================================================`
# `// Request/Response DTOs` or `// Event Types`

models_content = ""

for filename, code in files_to_process.items():
    if filename == "errors.rs":
        # Just write errors.rs as is, no models to extract
        with open(os.path.join(base_dir, filename), "w", encoding="utf-8") as f:
            f.write(code)
        continue

    # Split by DTOs section if it exists
    dto_pattern = re.compile(r"(// ============================================================================\s*// (?:Request/Response DTOs|Event Types)\s*// ============================================================================)(.*?)(// ============================================================================)", re.DOTALL)
    
    dto_match = dto_pattern.search(code)
    
    if dto_match:
        dtos = dto_match.group(2)
        models_content += f"\n// From {filename}\n{dtos.strip()}\n"
        
        # Remove the DTOs from the code
        new_code = code[:dto_match.start(1)] + dto_match.group(3) + code[dto_match.end(3):]
        
        with open(os.path.join(base_dir, filename), "w", encoding="utf-8") as f:
            f.write(new_code)
    else:
        with open(os.path.join(base_dir, filename), "w", encoding="utf-8") as f:
            f.write(code)

if models_content:
    with open(os.path.join(base_dir, "models.rs"), "a", encoding="utf-8") as f:
        f.write("\n" + models_content)
        
print("Integration completed successfully.")
