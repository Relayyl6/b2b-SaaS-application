import os
import re

def fix_parens(path):
    with open(path, 'r') as f:
        content = f.read()

    content = content.replace('AppError::Internal))?', 'AppError::Internal)?')
    content = content.replace('AppError::Internal));', 'AppError::Internal);')
    content = content.replace('return Err(AppError::Internal\n', 'return Err(AppError::Internal);\n')
    
    with open(path, 'w') as f:
        f.write(content)

fix_parens('analytics/src/handlers/mod.rs')
print('Fixed parens')
