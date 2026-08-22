import os
import re

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management"
]

for folder in crates:
    main_path = os.path.join(base_path, folder, "src", "main.rs")
    routes_path = os.path.join(base_path, folder, "src", "routes.rs")
    
    if not os.path.exists(main_path) or not os.path.exists(routes_path):
        continue
        
    with open(main_path, "r", encoding="utf-8") as f:
        main_content = f.read()
        
    # Extract all .service(routes::FunctionName)
    # Using regex to find routes::\w+
    services = re.findall(r'\.service\(\s*routes::(\w+)\s*\)', main_content)
    # Also look for .route(..., web::...to(routes::FunctionName))
    routes = re.findall(r'\.route\([^,]+,\s*[^.]+\.to\(\s*routes::(\w+)\s*\)\)', main_content)
    
    all_handlers = sorted(list(set(services + routes)))
    
    if all_handlers:
        print(f"[{folder}] Found handlers to wire: {all_handlers}")
        with open(routes_path, "r", encoding="utf-8") as f:
            routes_content = f.read()
            
        # Replace the dummy configure block with the real one
        cfg_statements = "\n    ".join([f"cfg.service({h});" for h in services] + [f"// Note: .route() handlers for {h} require manual wiring" for h in routes])
        
        new_configure = f"""pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {{
    {cfg_statements}
}}"""

        # Replace existing configure fn
        routes_content = re.sub(
            r'pub fn configure\([^\)]+\)\s*\{[^}]*\}',
            new_configure,
            routes_content
        )
        
        with open(routes_path, "w", encoding="utf-8") as f:
            f.write(routes_content)

print("Finished auto-wiring routes into configure() across all services.")
