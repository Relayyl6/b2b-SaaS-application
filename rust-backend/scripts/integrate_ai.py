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
            if "Complete AI/ML Service Implementation" in user_input_content:
                break

if not user_input_content:
    print("Could not find user input")
    exit(1)

# 2. Extract ai_service.rs
pattern = re.compile(r"## 1\. Complete AI Service Module \(`ai_service\.rs`\)\s*```rust\s*(.*?)\s*```", re.DOTALL)
match = pattern.search(user_input_content)

if not match:
    print("Could not find rust block")
    # try just finding anything after ```rust
    if "```rust" in user_input_content:
        code = user_input_content.split("```rust")[1]
    else:
        print("Still couldn't find rust block")
        exit(1)
else:
    code = match.group(1)

# 3. Split DTOs and Logic
dto_pattern = re.compile(r"(// ============================================================================\s*// Request/Response DTOs\s*// ============================================================================)(.*?)(// ============================================================================)", re.DOTALL)

dto_match = dto_pattern.search(code)

if dto_match:
    dtos = dto_match.group(2)
    models_content = f"\n// From ai_service.rs\n{dtos.strip()}\n"
    
    # Remove DTOs from code
    new_code = code[:dto_match.start(1)] + dto_match.group(3) + code[dto_match.end(3):]
    
    # Write ai_service.rs
    with open(os.path.join(base_dir, "ai_service.rs"), "w", encoding="utf-8") as f:
        f.write(new_code)
        
    # Append to models.rs
    with open(os.path.join(base_dir, "models.rs"), "a", encoding="utf-8") as f:
        f.write("\n" + models_content)
else:
    # Just write ai_service.rs
    with open(os.path.join(base_dir, "ai_service.rs"), "w", encoding="utf-8") as f:
        f.write(code)

print("Integration of AI service completed successfully.")
