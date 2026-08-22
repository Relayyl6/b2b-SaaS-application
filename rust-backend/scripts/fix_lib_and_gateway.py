import os

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"

# Map: crate folder -> (package name, modules to export)
crate_config = {
    "analytics":            ("analytics",          ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "inventory-management": ("inventory-service",   ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "logistics":            ("logistics",           ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "notifications":        ("notifications",       ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "order-service":        ("order-service",       ["blueprint_models", "db", "errors", "events", "models", "redis_pub", "redis_sub", "routes"]),
    "payments":             ("payments",            ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "product-catalog":      ("product-catalog",     ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "supplier-management":  ("supplier-management", ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "user-management":      ("user-management",     ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
    "tenant-management":    ("tenant-management",   ["blueprint_models", "db", "errors", "events", "handlers", "models", "routes"]),
}

for folder, (pkg_name, modules) in crate_config.items():
    src_dir = os.path.join(base_path, folder, "src")
    lib_path = os.path.join(src_dir, "lib.rs")
    
    # Only export modules that actually exist as .rs files
    existing_mods = []
    for mod in modules:
        rs_file = os.path.join(src_dir, f"{mod}.rs")
        rs_dir = os.path.join(src_dir, mod)
        if os.path.exists(rs_file) or os.path.exists(rs_dir):
            existing_mods.append(mod)
    
    with open(lib_path, "w", encoding="utf-8") as f:
        f.write("// Auto-generated lib.rs — exposes crate modules for api-gateway\n\n")
        for mod in existing_mods:
            f.write(f"pub mod {mod};\n")
    
    print(f"Fixed lib.rs for {folder}: {existing_mods}")

# Now rewrite api-gateway main.rs cleanly
gateway_main = '''use actix_web::{web, App, HttpServer, HttpResponse};
use platform::middleware::request_id::RequestId;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 CaaS API Gateway booting on http://127.0.0.1:8080");
    println!("   Routing table:");
    println!("   GET  /health                  → Gateway health");
    println!("   *    /api/v1/orders/*         → order-service");
    println!("   *    /api/v1/products/*       → product-catalog");
    println!("   *    /api/v1/payments/*       → payments");
    println!("   *    /api/v1/inventory/*      → inventory-service");
    println!("   *    /api/v1/logistics/*      → logistics");
    println!("   *    /api/v1/suppliers/*      → supplier-management");
    println!("   *    /api/v1/analytics/*      → analytics");
    println!("   *    /api/v1/notifications/*  → notifications");
    println!("   *    /api/v1/users/*          → user-management");
    println!("   *    /api/v1/tenants/*        → tenant-management");

    HttpServer::new(move || {
        App::new()
            .wrap(RequestId)

            // Gateway health probe
            .route("/health", web::get().to(|| async {
                HttpResponse::Ok().json(serde_json::json!({
                    "status": "ok",
                    "gateway": "caas-api-gateway",
                    "version": env!("CARGO_PKG_VERSION")
                }))
            }))

            // ── Domain services ───────────────────────────────────────────────
            .service(web::scope("/api/v1/orders")
                .configure(order_service::routes::configure))
            .service(web::scope("/api/v1/products")
                .configure(product_catalog::routes::configure))
            .service(web::scope("/api/v1/payments")
                .configure(payments::routes::configure))
            .service(web::scope("/api/v1/inventory")
                .configure(inventory_service::routes::configure))
            .service(web::scope("/api/v1/logistics")
                .configure(logistics::routes::configure))
            .service(web::scope("/api/v1/suppliers")
                .configure(supplier_management::routes::configure))
            .service(web::scope("/api/v1/analytics")
                .configure(analytics::routes::configure))
            .service(web::scope("/api/v1/notifications")
                .configure(notifications::routes::configure))
            .service(web::scope("/api/v1/users")
                .configure(user_management::routes::configure))
            .service(web::scope("/api/v1/tenants")
                .configure(tenant_management::routes::configure))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
'''

with open(os.path.join(base_path, "api-gateway", "src", "main.rs"), "w", encoding="utf-8") as f:
    f.write(gateway_main)

print("Rewrote api-gateway/src/main.rs with clean scoped routing.")
