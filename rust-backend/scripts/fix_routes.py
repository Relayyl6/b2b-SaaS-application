import os

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management"
]

for crate in crates:
    routes_path = os.path.join(base_path, crate, "src", "routes.rs")
    if os.path.exists(routes_path):
        with open(routes_path, "r", encoding="utf-8") as f:
            content = f.read()
            
        if "pub fn configure" not in content:
            # append configure function
            injection = "\n\nuse actix_web::web;\npub fn configure(cfg: &mut web::ServiceConfig) {\n    // Routes will be registered here for the api-gateway modular monolith\n}\n"
            with open(routes_path, "a", encoding="utf-8") as f:
                f.write(injection)

print("Injected configure function into all crates.")
