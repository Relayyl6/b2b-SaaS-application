import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\platform\src\middleware\tenant_middleware.rs"

with open(path, "r", encoding="utf-8") as f:
    content = f.read()

# Add JWK imports if not present
if "use jsonwebtoken::{decode, decode_header, DecodingKey, Validation, jwk::JwkSet};" not in content:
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


# Overwrite the structs and methods to STRICTLY enforce JWKS (No symmetric fallback)
structs_and_impls = """
pub struct TenantAuthMiddleware {
    redis_client: Option<redis::Client>,
    jwk_set: Option<Arc<JwkSet>>,
}

impl TenantAuthMiddleware {
    pub fn new() -> Self {
        Self {
            redis_client: None,
            jwk_set: None,
        }
    }

    pub fn with_redis(redis_client: redis::Client) -> Self {
        Self {
            redis_client: Some(redis_client),
            jwk_set: None,
        }
    }

    pub fn with_jwks(mut self, jwks: JwkSet) -> Self {
        self.jwk_set = Some(Arc::new(jwks));
        self
    }
}

impl<S, B> Transform<S, ServiceRequest> for TenantAuthMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = TenantAuthMiddlewareService<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(TenantAuthMiddlewareService {
            service: Rc::new(service),
            redis_client: self.redis_client.clone(),
            jwk_set: self.jwk_set.clone(),
        }))
    }
}

pub struct TenantAuthMiddlewareService<S> {
    service: Rc<S>,
    redis_client: Option<redis::Client>,
    jwk_set: Option<Arc<JwkSet>>,
}
"""

content = re.sub(r"pub struct TenantAuthMiddleware \{.*?pub struct TenantAuthMiddlewareService<S> \{[^\}]*\}", structs_and_impls, content, flags=re.DOTALL)

# Update the decode logic strictly (no fallback)
strict_decode_logic = """
                        let mut decoded_claims = None;

                        // STRICT PROD IMPLEMENTATION: JWKS Verification ONLY
                        // If no JWKS is configured, we panic or fail safe (no fallback allowed)
                        if let Some(jwks) = &self.jwk_set {
                            if let Ok(header) = decode_header(token) {
                                if let Some(kid) = header.kid {
                                    if let Some(jwk) = jwks.find(&kid) {
                                        if let Ok(decoding_key) = DecodingKey::from_jwk(jwk) {
                                            if let Ok(decoded) = decode::<JwtClaims>(token, &decoding_key, &Validation::default()) {
                                                decoded_claims = Some(decoded);
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            // CRITICAL PROD REQUIREMENT:
                            // We do NOT fall back to local symmetric secrets.
                            // If JWKS is missing, all JWTs are rejected.
                            tracing::error!("CRITICAL: JWKS is not configured in TenantAuthMiddleware. All JWTs will be rejected.");
                        }

                        if let Some(decoded) = decoded_claims {
                            let user_id = Some(decoded.claims.sub);
"""

content = re.sub(r"let jwt_secret = self\.jwt_secret.*?(let user_id = Some\(decoded\.claims\.sub\);)", strict_decode_logic, content, flags=re.DOTALL)

with open(path, "w", encoding="utf-8") as f:
    f.write(content)

print("Injected STRICT JWKS support into TenantAuthMiddleware (Removed symmetric fallback!)")
