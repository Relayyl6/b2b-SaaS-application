import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\platform\src\middleware\tenant_middleware.rs"

with open(path, "r", encoding="utf-8") as f:
    content = f.read()

# Add JWK imports
imports_to_add = """use actix_web::dev::{Payload, Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{web, Error, FromRequest, HttpMessage, HttpRequest, HttpResponse};
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::{decode, decode_header, DecodingKey, Validation, jwk::JwkSet};
use serde::{Deserialize, Serialize};
use std::env;
use std::future::{ready, Ready};
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;
use uuid::Uuid;"""

content = re.sub(r"use actix_web::dev::.*?use uuid::Uuid;", imports_to_add, content, flags=re.DOTALL)

# Modify TenantAuthMiddleware struct
struct_mod = """pub struct TenantAuthMiddleware {
    redis_client: Option<redis::Client>,
    jwt_secret: Option<String>,
    jwk_set: Option<Arc<JwkSet>>,
}

impl TenantAuthMiddleware {
    pub fn new() -> Self {
        Self {
            redis_client: None,
            jwt_secret: None,
            jwk_set: None,
        }
    }

    pub fn with_redis(redis_client: redis::Client) -> Self {
        Self {
            redis_client: Some(redis_client),
            jwt_secret: None,
            jwk_set: None,
        }
    }

    pub fn with_jwks(mut self, jwks: JwkSet) -> Self {
        self.jwk_set = Some(Arc::new(jwks));
        self
    }"""
content = re.sub(r"pub struct TenantAuthMiddleware \{.*?pub fn with_secret\(mut self", struct_mod + "\n\n    pub fn with_secret(mut self", content, flags=re.DOTALL)

# Modify TenantAuthMiddlewareService struct and instantiation
service_struct = """pub struct TenantAuthMiddlewareService<S> {
    service: Rc<S>,
    redis_client: Option<redis::Client>,
    jwt_secret: Option<String>,
    jwk_set: Option<Arc<JwkSet>>,
}"""
content = re.sub(r"pub struct TenantAuthMiddlewareService<S> \{.*?\}", service_struct, content, flags=re.DOTALL)

# Fix the with_secret ready call
ready_call = """ready(Ok(TenantAuthMiddlewareService {
            service: Rc::new(service),
            redis_client: self.redis_client.clone(),
            jwt_secret: self.jwt_secret.clone(),
            jwk_set: self.jwk_set.clone(),
        }))"""
content = re.sub(r"ready\(Ok\(TenantAuthMiddlewareService \{.*?\)\)\)", ready_call, content, flags=re.DOTALL)


# Update the decode logic
decode_logic = """                        // The Production Authentication Flow: JWKS Verification
                        let mut decoded_claims = None;

                        if let Some(jwks) = &self.jwk_set {
                            // 1. Extract the Key ID (kid) from the JWT header
                            if let Ok(header) = decode_header(token) {
                                if let Some(kid) = header.kid {
                                    // 2. Find the matching Asymmetric RSA Public Key from Auth0 / AWS Cognito
                                    if let Some(jwk) = jwks.find(&kid) {
                                        if let Ok(decoding_key) = DecodingKey::from_jwk(jwk) {
                                            // 3. Mathematically verify the signature using the Public Key
                                            if let Ok(decoded) = decode::<JwtClaims>(token, &decoding_key, &Validation::default()) {
                                                decoded_claims = Some(decoded);
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            // Fallback to local dev symmetric secret if no IdP is configured
                            if let Ok(decoded) = decode::<JwtClaims>(
                                token,
                                &DecodingKey::from_secret(secret.as_bytes()),
                                &Validation::default(),
                            ) {
                                decoded_claims = Some(decoded);
                            }
                        }

                        if let Some(decoded) = decoded_claims {"""

content = re.sub(r"if let Ok\(decoded\) = decode::<JwtClaims>\(.*?\) \{\s*let user_id = Some\(decoded\.claims\.sub\);", decode_logic + "\n                            let user_id = Some(decoded.claims.sub);", content, flags=re.DOTALL)

with open(path, "w", encoding="utf-8") as f:
    f.write(content)

print("Injected JWKS support into TenantAuthMiddleware!")
