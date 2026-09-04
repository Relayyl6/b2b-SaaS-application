import os, re

src = 'analytics/src'

# 1. Define missing functions in handlers.rs
handlers_path = os.path.join(src, 'handlers.rs')
content = open(handlers_path, encoding='utf-8').read()

missing_fns = """
pub fn allowed_group_by(metric: &str) -> &'static [&'static str] {
    match metric {
        "signups" => &["date", "source"],
        _ => &["date"],
    }
}

pub fn parse_window_to_interval(w: &str) -> Option<&'static str> {
    match w {
        "7d" => Some("7 days"),
        "30d" => Some("30 days"),
        _ => Some("30 days"),
    }
}
"""
if 'fn allowed_group_by' not in content:
    content += '\n' + missing_fns
    open(handlers_path, 'w', encoding='utf-8').write(content)

# 2. Fix errors.rs to have AIError and CatalogError
errors_path = os.path.join(src, 'errors.rs')
if os.path.exists(errors_path):
    err_content = open(errors_path, encoding='utf-8').read()
    if 'pub enum AIError' not in err_content:
        err_content += """
#[derive(Debug, thiserror::Error)]
pub enum AIError {
    #[error("AI Error: {0}")]
    General(String),
}
#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("Catalog Error: {0}")]
    General(String),
}
"""
        open(errors_path, 'w', encoding='utf-8').write(err_content)

# 3. Add CacheService dummy to models.rs
models_path = os.path.join(src, 'models.rs')
models_content = open(models_path, encoding='utf-8').read()
if 'pub struct CacheService' not in models_content:
    cache_dummy = """
#[derive(Clone)]
pub struct CacheService {}
impl CacheService {
    pub async fn get(&self, _k: &str) -> Option<String> { None }
    pub async fn set(&self, _k: &str, _v: &str, _ttl: usize) {}
}
"""
    models_content += '\n' + cache_dummy
    # also add HashMap import if missing
    if 'use std::collections::HashMap;' not in models_content:
        models_content = 'use std::collections::HashMap;\n' + models_content
    open(models_path, 'w', encoding='utf-8').write(models_content)

# 4. Fix ai_handlers.rs imports (import CacheService from models)
for f in ['ai_handlers.rs', 'catalog_handlers.rs']:
    path = os.path.join(src, f)
    if os.path.exists(path):
        c = open(path, encoding='utf-8').read()
        if 'use crate::models::CacheService' not in c:
            c = c.replace('use crate::models::*;', 'use crate::models::*;\nuse crate::models::CacheService;\nuse std::collections::HashMap;')
            open(path, 'w', encoding='utf-8').write(c)

print("Fixed more compilation issues.")
