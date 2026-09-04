import os
import re

def fix_parens(path):
    with open(path, 'r') as f:
        content = f.read()

    content = re.sub(r'return Err\(AppError::Internal\);\s*\)\)\);', 'return Err(AppError::Internal);', content)
    
    with open(path, 'w') as f:
        f.write(content)

fix_parens('analytics/src/handlers/mod.rs')
print('Fixed parens again')
