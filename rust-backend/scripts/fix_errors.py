import os
import re

def fix_mod(path):
    with open(path, 'r') as f:
        content = f.read()

    # Fix CacheService get
    content = content.replace('CacheService::new().get::<String>(', 'CacheService::new().get(')
    
    # Fix AppError::Internal(String) -> AppError::Internal
    content = re.sub(r'AppError::Internal\([^)]*\)', 'AppError::Internal', content)
    
    # Fix AppError::ExternalService(String) -> AppError::Internal
    content = re.sub(r'AppError::ExternalService\([^)]*\)', 'AppError::Internal', content)
    
    # Fix AppError::Conflict(String) -> AppError::BadRequest(String)
    content = content.replace('AppError::Conflict(', 'AppError::BadRequest(')

    # Fix unused status variable
    content = content.replace('let status: String = contract.get("status");', 'let _status: String = contract.get("status");')
    
    with open(path, 'w') as f:
        f.write(content)

def fix_crm(path):
    with open(path, 'r') as f:
        content = f.read()
    
    # Fix AppError::Internal(String) -> AppError::Internal
    content = re.sub(r'AppError::Internal\([^)]*\)', 'AppError::Internal', content)
    
    # Fix unused idx
    content = content.replace('idx += 2;', '// idx += 2;')

    with open(path, 'w') as f:
        f.write(content)

fix_mod('analytics/src/handlers/mod.rs')
fix_crm('analytics/src/handlers/crm_enhanced.rs')

print('Fixed remaining errors')
