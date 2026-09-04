import re
import os

mod_rs = open('analytics/src/handlers/mod.rs').read()
crm_rs = open('analytics/src/handlers/crm_enhanced.rs').read()

funcs = re.findall(r'pub async fn ([a-zA-Z0-9_]+)\(', mod_rs)
funcs += re.findall(r'pub async fn ([a-zA-Z0-9_]+)\(', crm_rs)

gen_routes = open('analytics/src/generated_routes.rs').read()

for f in funcs:
    pattern = r'pub async fn ' + f + r'(\s*<\w+>)?\([^)]*\)\s*->\s*impl Responder\s*\{[^}]+\}'
    gen_routes = re.sub(pattern, '', gen_routes)

if 'use crate::handlers::*;' not in gen_routes:
    gen_routes = 'use crate::handlers::*;\n' + gen_routes

if 'cfg.route(\"/api/v1/growth/campaigns\"' not in gen_routes:
    gen_routes = gen_routes.replace(
        'pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {',
        'pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {\n    cfg.route(\"/api/v1/growth/campaigns\", actix_web::web::post().to(growth_launch_campaign));'
    )

with open('analytics/src/generated_routes.rs', 'w') as out:
    out.write(gen_routes)

print('Deduplicated')
