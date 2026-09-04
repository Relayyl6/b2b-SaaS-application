import os

def fix_syntax(path):
    with open(path, 'r') as f:
        content = f.read()

    # Fix the syntax error around line 71-74
    content = content.replace('AppError::Internal))?;', 'AppError::Internal)?;')
    content = content.replace('return Err(AppError::Internal\n            )));', 'return Err(AppError::Internal);')
    content = content.replace('return Err(AppError::Internal)));', 'return Err(AppError::Internal);')
    content = content.replace('AppError::Internal)?', 'AppError::Internal)?') # just in case

    with open(path, 'w') as f:
        f.write(content)

fix_syntax('analytics/src/handlers/mod.rs')
print('Fixed syntax errors')
