import os
import re

base_path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend"
crates = [
    "analytics", "inventory-management", "logistics", "notifications",
    "order-service", "payments", "product-catalog", "supplier-management",
    "user-management", "tenant-management"
]

# 1. Convert all bin crates to bin+lib crates
for crate in crates:
    src_dir = os.path.join(base_path, crate, "src")
    if not os.path.exists(src_dir):
        continue
    
    lib_path = os.path.join(src_dir, "lib.rs")
    if not os.path.exists(lib_path):
        # find all .rs files (except main.rs and lib.rs) to export
        mods = []
        for file in os.listdir(src_dir):
            if file.endswith(".rs") and file not in ["main.rs", "lib.rs"]:
                mod_name = file[:-3]
                mods.append(f"pub mod {mod_name};")
        
        with open(lib_path, "w", encoding="utf-8") as f:
            f.write("// Auto-generated lib.rs for modular monolith gateway\n")
            f.write("\n".join(mods) + "\n")
            
    # Add [lib] to Cargo.toml if not present
    cargo_path = os.path.join(base_path, crate, "Cargo.toml")
    with open(cargo_path, "r", encoding="utf-8") as f:
        cargo_content = f.read()
        
    if "[lib]" not in cargo_content:
        # insert after package section
        pkg_end = cargo_content.find("\n[", cargo_content.find("[package]") + 1)
        if pkg_end == -1:
            cargo_content += "\n\n[lib]\npath = \"src/lib.rs\"\n"
        else:
            cargo_content = cargo_content[:pkg_end] + "\n\n[lib]\npath = \"src/lib.rs\"\n" + cargo_content[pkg_end:]
            
        with open(cargo_path, "w", encoding="utf-8") as f:
            f.write(cargo_content)

# 2. Create the API Gateway Crate (Option B)
gateway_dir = os.path.join(base_path, "api-gateway")
os.makedirs(os.path.join(gateway_dir, "src"), exist_ok=True)

gateway_cargo = f"""[package]
name = "api-gateway"
version.workspace = true
edition.workspace = true
license.workspace = true

[dependencies]
actix-web.workspace = true
tokio.workspace = true
platform.workspace = true
"""
for crate in crates:
    gateway_cargo += f"{crate} = {{ path = \"../{crate}\" }}\n"

with open(os.path.join(gateway_dir, "Cargo.toml"), "w", encoding="utf-8") as f:
    f.write(gateway_cargo)

gateway_main = """use actix_web::{web, App, HttpServer, HttpResponse};
use platform::middleware::request_id::RequestId;
use platform::middleware::tenant_middleware::TenantAuthMiddleware;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("🚀 Booting API Gateway (Modular Monolith Mode) on port 8080...");
    
    HttpServer::new(move || {
        App::new()
            .wrap(RequestId)
            // .wrap(TenantAuthMiddleware::new()) // Enable when Redis is connected
            
            // Healthcheck
            .route("/health", web::get().to(|| async { HttpResponse::Ok().body("Gateway OK") }))
            
            // Mount microservices
"""
for crate in crates:
    # safe rust identifier
    crate_ident = crate.replace('-', '_')
    gateway_main += f"            .service(web::scope(\"/api/v1/{crate}\").configure({crate_ident}::routes::configure))\n"

gateway_main += """    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
"""
with open(os.path.join(gateway_dir, "src", "main.rs"), "w", encoding="utf-8") as f:
    f.write(gateway_main)

# 3. Add api-gateway to workspace Cargo.toml
workspace_cargo = os.path.join(base_path, "Cargo.toml")
with open(workspace_cargo, "r", encoding="utf-8") as f:
    content = f.read()
if '"api-gateway"' not in content:
    content = content.replace('members = [\n', 'members = [\n    "api-gateway",\n')
    with open(workspace_cargo, "w", encoding="utf-8") as f:
        f.write(content)

# 4. Add Traefik to docker-compose.yml (Option A)
docker_compose = os.path.join(base_path, "docker-compose.yml")
with open(docker_compose, "r", encoding="utf-8") as f:
    compose_content = f.read()

if "traefik:" not in compose_content:
    traefik_block = """
  # ──────────────────────────────────────────────────────────
  # TRAEFIK API GATEWAY (Production Industry Standard)
  # ──────────────────────────────────────────────────────────
  traefik:
    image: traefik:v2.10
    container_name: caas_gateway
    command:
      - "--api.insecure=true"
      - "--providers.docker=true"
      - "--providers.docker.exposedbydefault=false"
      - "--entrypoints.web.address=:80"
    ports:
      - "80:80"       # The main HTTP entrypoint
      - "8080:8080"   # Traefik Dashboard
    volumes:
      - "/var/run/docker.sock:/var/run/docker.sock:ro"
    restart: unless-stopped
    networks:
      - caas_network
"""
    # Find the services: block and insert traefik under it
    services_idx = compose_content.find("services:")
    if services_idx != -1:
        insert_idx = compose_content.find("\n", services_idx) + 1
        compose_content = compose_content[:insert_idx] + traefik_block + compose_content[insert_idx:]
        with open(docker_compose, "w", encoding="utf-8") as f:
            f.write(compose_content)

print("Successfully configured BOTH Option A (Traefik) and Option B (api-gateway monolith).")
