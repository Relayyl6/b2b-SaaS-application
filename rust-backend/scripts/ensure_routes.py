import os

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management"
]

dummy_routes = """pub fn configure(_cfg: &mut actix_web::web::ServiceConfig) {
    // Routes will be registered here for the api-gateway modular monolith
}
"""

for folder in crates:
    src_dir = os.path.join(base_path, folder, "src")
    routes_path = os.path.join(src_dir, "routes.rs")
    lib_path = os.path.join(src_dir, "lib.rs")
    
    if not os.path.exists(src_dir):
        continue
        
    # 1. Create routes.rs if it is completely missing
    if not os.path.exists(routes_path):
        with open(routes_path, "w", encoding="utf-8") as f:
            f.write(dummy_routes)
        print(f"Created missing routes.rs for {folder}")
        
        # 2. Append to lib.rs
        if os.path.exists(lib_path):
            with open(lib_path, "a", encoding="utf-8") as f:
                f.write("pub mod routes;\n")
            print(f"Appended pub mod routes to {folder}/src/lib.rs")

print("All missing route files are successfully generated.")
