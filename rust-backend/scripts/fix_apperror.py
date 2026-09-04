import os

def fix_file(path):
    with open(path, 'r') as f:
        content = f.read()
    
    content = content.replace('.map_err(|e| AppError::Database(e.to_string()))', '.map_err(AppError::Database)')
    content = content.replace('.map_err(|e: sqlx::Error| AppError::Database(e.to_string()))', '.map_err(AppError::Database)')
    content = content.replace('AppError::Validation(', 'AppError::BadRequest(')
    content = content.replace('AppError::Validation (', 'AppError::BadRequest(')
    
    with open(path, 'w') as f:
        f.write(content)

fix_file('analytics/src/handlers/mod.rs')
fix_file('analytics/src/handlers/crm_enhanced.rs')
print('Fixed AppError types')
