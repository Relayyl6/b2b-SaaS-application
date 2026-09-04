import os
import re

src_dir = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\analytics\src"
for root, _, files in os.walk(src_dir):
    for file in files:
        if file.endswith('.rs'):
            filepath = os.path.join(root, file)
            with open(filepath, 'r', encoding='utf-8') as f:
                content = f.read()
            
            # Replace 3 or more consecutive blank lines with a single blank line
            new_content = re.sub(r'\n{4,}', '\n\n', content)
            
            # Fix specific pattern mentioned by user
            new_content = re.sub(r'Fut: std::future::Future<Output = Result<\(\), String>> \+ Send,\s*\{\s*async fn handle', 
                         r'Fut: std::future::Future<Output = Result<(), String>> + Send,\n{\n    async fn handle', new_content)

            if new_content != content:
                with open(filepath, 'w', encoding='utf-8') as f:
                    f.write(new_content)
                print(f"Cleaned up {filepath}")
