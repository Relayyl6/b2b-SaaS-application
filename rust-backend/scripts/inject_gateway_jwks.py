import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\api-gateway\src\main.rs"
with open(path, "r", encoding="utf-8") as f:
    content = f.read()

# Add JwkSet import
if "use jsonwebtoken::jwk::JwkSet;" not in content:
    content = content.replace("use platform::middleware::TenantAuthMiddleware;", "use platform::middleware::TenantAuthMiddleware;\nuse jsonwebtoken::jwk::JwkSet;")

# Add JWKS loading logic
jwks_logic = """    // Load Identity Provider Public Keys (JWKS)
    let jwks_str = std::fs::read_to_string("jwks.json").unwrap_or_else(|_| "{\\"keys\\":[]}".to_string());
    let jwk_set: JwkSet = serde_json::from_str(&jwks_str).expect("Failed to parse JWKS");
    println!("🔐 Gateway loaded Identity Provider JWKS successfully");

    let gateway_pool = pool.clone();
    let gateway_redis = redis_client.clone();
    let gateway_jwks = jwk_set.clone();"""

content = re.sub(r"    let gateway_pool = pool.clone\(\);\s*let gateway_redis = redis_client.clone\(\);", jwks_logic, content)

# Inject with_jwks into the middleware
content = content.replace("TenantAuthMiddleware::with_redis(gateway_redis.clone())", "TenantAuthMiddleware::with_redis(gateway_redis.clone()).with_jwks(gateway_jwks.clone())")

with open(path, "w", encoding="utf-8") as f:
    f.write(content)

print("Injected JWKS loading into API Gateway!")
