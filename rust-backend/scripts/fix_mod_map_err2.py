import re

with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod_rs = f.read()

pattern1 = r'\.execute\(&mut \*tx\)\.await\.map_err\(\|e: sqlx::Error\| std::io::Error::new\(std::io::ErrorKind::Other, e\.to_string\(\)\)\)\?;\n\s*\.map_err\(AppError::Database\)\?;'
mod_rs = re.sub(pattern1, '.execute(&mut *tx).await.map_err(AppError::Database)?;\n', mod_rs)

pattern2 = r'\.execute\(&mut \*tx\)\.await\.map_err\(\|e: sqlx::Error\| std::io::Error::new\(std::io::ErrorKind::Other, e\.to_string\(\)\)\)\?\n\s*\.map_err\(AppError::Database\)\?;'
mod_rs = re.sub(pattern2, '.execute(&mut *tx).await.map_err(AppError::Database)?;', mod_rs)

pattern3 = r'\.execute\(&mut \*tx\)\.await\.map_err\(\|e: sqlx::Error\| std::io::Error::new\(std::io::ErrorKind::Other, e\.to_string\(\)\)\)\?;\n\s*\.map_err\(\|e\| Error::Failed'
mod_rs = re.sub(pattern3, '.execute(&mut *tx).await.map_err(|e| Error::Failed', mod_rs)

pattern4 = r'\.execute\(&mut \*tx\)\.await\.map_err\(\|e: sqlx::Error\| std::io::Error::new\(std::io::ErrorKind::Other, e\.to_string\(\)\)\)\?\n\s*\.map_err\(\|e\| Error::Failed'
mod_rs = re.sub(pattern4, '.execute(&mut *tx).await.map_err(|e| Error::Failed', mod_rs)


with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod_rs)
print("Regex replacements done")
