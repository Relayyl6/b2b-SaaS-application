import re

with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

# I want to remove the wrong map_err that I injected.
mod_rs = mod_rs.replace('.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?\n        .map_err(AppError::Database)?;', '.execute(&mut *tx).await.map_err(AppError::Database)?;')
mod_rs = mod_rs.replace('.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?\n        .map_err(|e| Error::Failed(std::sync::Arc::new(Box::new(e))))?;', '.execute(&mut *tx).await.map_err(|e| Error::Failed(std::sync::Arc::new(Box::new(e))))?;')

# Wait, what if there is a semicolon?
mod_rs = mod_rs.replace('.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;\n        .map_err(AppError::Database)?;', '.execute(&mut *tx).await.map_err(AppError::Database)?;')
mod_rs = mod_rs.replace('.execute(&mut *tx).await.map_err(|e: sqlx::Error| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;\n        .map_err(|e| Error::Failed(std::sync::Arc::new(Box::new(e))))?;', '.execute(&mut *tx).await.map_err(|e| Error::Failed(std::sync::Arc::new(Box::new(e))))?;')


with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)
