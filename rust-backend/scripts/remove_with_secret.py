import os
import glob
import re

# Find all main.rs files in the project
main_files = glob.glob(r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\*\src\main.rs")

for file_path in main_files:
    with open(file_path, "r", encoding="utf-8") as f:
        content = f.read()
    
    # Remove .with_secret(...) chain
    new_content = re.sub(r"\.with_secret\([^)]*\)", "", content)
    
    if new_content != content:
        with open(file_path, "w", encoding="utf-8") as f:
            f.write(new_content)
        print(f"Fixed {file_path}")

print("Workspace globally fixed for strict JWKS")
