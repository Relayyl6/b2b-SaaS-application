import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\platform\src\middleware\tenant_middleware.rs"
with open(path, "r", encoding="utf-8") as f:
    content = f.read()

# Add the clone outside the async block
replacement1 = """        // No symmetric secret fallback is allowed in this production implementation.
        let jwk_set = self.jwk_set.clone();

        Box::pin(async move {"""
content = content.replace("        // No symmetric secret fallback is allowed in this production implementation.\n\n        Box::pin(async move {", replacement1)

# Use the cloned variable inside the async block
replacement2 = """                        if let Some(jwks) = &jwk_set {"""
content = content.replace("                        if let Some(jwks) = &self.jwk_set {", replacement2)

with open(path, "w", encoding="utf-8") as f:
    f.write(content)
