use actix_web::body::EitherBody;
use actix_web::dev::{Payload, Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{web, Error, FromRequest, HttpMessage, HttpRequest, HttpResponse};
use futures_util::future::LocalBoxFuture;
use jsonwebtoken::jwk::{AlgorithmParameters, JwkSet};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use serde::{Deserialize, Serialize};
use std::future::{ready, Ready};
use std::rc::Rc;
use std::sync::Arc;
use uuid::Uuid;

use crate::tenant::{hmac_api_key, role_to_permissions, ApiKeyRecord, AuthMethod, PricingTier, TenantContext};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct JwtClaims {
    sub: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    role: Option<serde_json::Value>,
    exp: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tenant_id: Option<Uuid>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tier: Option<PricingTier>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mfa_verified: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    token_use: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    nbf: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    iss: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aud: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    db_connection_url: Option<String>,
}

/// Loads a `JwkSet` from `JWKS_JSON` env var or `JWKS_PATH` file (defaulting to `jwks.json`).
/// In `ENVIRONMENT=production`, fails closed if the JWKS file/env is missing or contains zero keys.
pub fn load_jwks_from_env() -> Result<JwkSet, String> {
    let is_prod = std::env::var("ENVIRONMENT").as_deref() == Ok("production");
    let raw = if let Ok(inline) = std::env::var("JWKS_JSON") {
        inline
    } else {
        let path = std::env::var("JWKS_PATH").unwrap_or_else(|_| "jwks.json".to_string());
        match std::fs::read_to_string(&path) {
            Ok(content) => content,
            Err(e) if is_prod => {
                return Err(format!("JWKS file '{}' unreadable in production: {}", path, e));
            }
            Err(e) => {
                tracing::warn!(
                    path = %path,
                    error = %e,
                    "JWKS file not found in non-production mode; JWT auth will reject until configured"
                );
                r#"{"keys":[]}"#.to_string()
            }
        }
    };

    let set: JwkSet =
        serde_json::from_str(&raw).map_err(|e| format!("Invalid JWKS JSON: {}", e))?;
    if is_prod && set.keys.is_empty() {
        return Err("JWKS contains zero keys in production".to_string());
    }
    Ok(set)
}

#[derive(Serialize, Deserialize)]
pub struct PaymentRequiredError {
    pub error: String,
    pub message: String,
    pub tier: String,
    pub limit: u64,
    pub current_usage: u64,
}

#[derive(Clone)]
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

fn is_path_match(req_path: &str, prefix: &str) -> bool {
    if req_path == prefix {
        return true;
    }
    req_path
        .strip_prefix(prefix)
        .map(|rest| rest.starts_with('/'))
        .unwrap_or(false)
}

fn extract_role_str(val: &Option<serde_json::Value>) -> Option<String> {
    match val {
        Some(serde_json::Value::String(s)) => Some(s.clone()),
        Some(serde_json::Value::Object(map)) => map
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        _ => None,
    }
}

impl<S, B> Service<ServiceRequest> for TenantAuthMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();

        let redis_client = self
            .redis_client
            .clone()
            .or_else(|| req.app_data::<web::Data<redis::Client>>().map(|d| d.get_ref().clone()));

        let jwk_set = self.jwk_set.clone();

        // Anchored public paths (segment-boundary matched)
        let mut public_paths: Vec<&str> = vec![
            "/health",
            "/healthz",
            "/readyz",
            "/api/v1/users/signup",
            "/api/v1/users/signin",
            "/api/v1/users/forgot-password",
            "/api/v1/users/reset-password",
            "/api/v1/users/verify-email",
            "/api/v1/users/refresh",
        ];

        // Only expose Swagger/OpenAPI publicly when explicitly enabled
        if std::env::var("ENABLE_SWAGGER").as_deref() == Ok("true") {
            public_paths.push("/api-docs");
            public_paths.push("/swagger-ui");
        }

        // Allow Prometheus scrape on /metrics only when explicitly opted-in for internal network
        if std::env::var("ALLOW_PUBLIC_METRICS").as_deref() == Ok("true") {
            public_paths.push("/metrics");
        }

        let req_path = req.path().to_string();
        let req_method = req.method().to_string();
        let is_public = public_paths.iter().any(|p| is_path_match(&req_path, p));
        if is_public {
            let fut = svc.call(req);
            return Box::pin(async move {
                let res = fut.await?;
                Ok(res.map_into_left_body())
            });
        }

        let trust_proxy = std::env::var("TRUST_PROXY_HEADERS").as_deref() == Ok("true");
        let client_ip = if trust_proxy {
            req.connection_info()
                .realip_remote_addr()
                .unwrap_or("")
                .to_string()
        } else {
            req.peer_addr()
                .map(|a| a.ip().to_string())
                .unwrap_or_default()
        };

        Box::pin(async move {
            let mut extracted_context: Option<TenantContext> = None;
            let mut jwt_mfa_verified = false;

            // 1. Try API Key auth via X-API-Key header OR Authorization: Bearer sk_/pk_/rk_...
            let api_key_str = req
                .headers()
                .get("X-API-Key")
                .and_then(|h| h.to_str().ok())
                .map(|s| s.to_string())
                .or_else(|| {
                    req.headers()
                        .get("Authorization")
                        .and_then(|h| h.to_str().ok())
                        .and_then(|h| h.strip_prefix("Bearer "))
                        .filter(|s| {
                            s.starts_with("sk_") || s.starts_with("pk_") || s.starts_with("rk_")
                        })
                        .map(|s| s.to_string())
                });

            if let Some(key) = api_key_str {
                let is_publishable = key.starts_with("pk_");
                let key_digest = hmac_api_key(&key);
                let mut found_record: Option<ApiKeyRecord> = None;

                if let Some(client) = &redis_client {
                    match client.get_multiplexed_async_connection().await {
                        Ok(mut conn) => {
                            let redis_key = format!("api_key:hmac:{}", key_digest);
                            let record_json: Result<Option<String>, _> = redis::cmd("GET")
                                .arg(&redis_key)
                                .query_async(&mut conn)
                                .await;

                            match record_json {
                                Ok(Some(json_str)) => {
                                    if let Ok(rec) = serde_json::from_str::<ApiKeyRecord>(&json_str) {
                                        if !rec.is_active {
                                            tracing::warn!(
                                                path = %req_path,
                                                client_ip = %client_ip,
                                                key_id = %rec.id,
                                                "Auth denied: inactive API key"
                                            );
                                            let (request, _) = req.into_parts();
                                            let response = HttpResponse::Unauthorized()
                                                .json(serde_json::json!({
                                                    "error": "Unauthorized",
                                                    "message": "API key inactive"
                                                }))
                                                .map_into_right_body();
                                            return Ok(ServiceResponse::new(request, response));
                                        }
                                        if let Some(exp) = rec.expires_at {
                                            if exp <= chrono::Utc::now() {
                                                tracing::warn!(
                                                    path = %req_path,
                                                    client_ip = %client_ip,
                                                    key_id = %rec.id,
                                                    "Auth denied: expired API key"
                                                );
                                                let (request, _) = req.into_parts();
                                                let response = HttpResponse::Unauthorized()
                                                    .json(serde_json::json!({
                                                        "error": "Unauthorized",
                                                        "message": "API key expired"
                                                    }))
                                                    .map_into_right_body();
                                                return Ok(ServiceResponse::new(request, response));
                                            }
                                        }
                                        found_record = Some(rec);
                                    }
                                }
                                Ok(None) => {}
                                Err(e) => {
                                    tracing::error!(error = %e, "Redis error looking up API key");
                                    let (request, _) = req.into_parts();
                                    let response = HttpResponse::ServiceUnavailable()
                                        .json(serde_json::json!({
                                            "error": "ServiceUnavailable",
                                            "message": "Authentication backend unavailable"
                                        }))
                                        .map_into_right_body();
                                    return Ok(ServiceResponse::new(request, response));
                                }
                            }
                        }
                        Err(e) => {
                            tracing::error!(error = %e, "Redis connection error during API key auth");
                            let (request, _) = req.into_parts();
                            let response = HttpResponse::ServiceUnavailable()
                                .json(serde_json::json!({
                                    "error": "ServiceUnavailable",
                                    "message": "Authentication backend unavailable"
                                }))
                                .map_into_right_body();
                            return Ok(ServiceResponse::new(request, response));
                        }
                    }
                }

                if let Some(rec) = found_record {
                    // Authoritative tier comes strictly from server-managed ApiKeyRecord, NEVER client headers!
                    let tier = rec.tier;
                    // Publishable keys (pk_) are strictly restricted to read-only scopes
                    let permissions = if is_publishable {
                        rec.permissions
                            .into_iter()
                            .filter(|p| p.ends_with(":read"))
                            .collect()
                    } else {
                        rec.permissions
                    };

                    let mut ctx = TenantContext::new(
                        rec.tenant_id,
                        None,
                        tier,
                        permissions,
                        AuthMethod::ApiKey,
                    );
                    if let Some(url) = rec.db_connection_url {
                        ctx = ctx.with_db_connection_url(url);
                    }
                    extracted_context = Some(ctx);
                } else {
                    tracing::warn!(
                        path = %req_path,
                        method = %req_method,
                        client_ip = %client_ip,
                        "Auth denied: invalid or unregistered API key"
                    );
                    let (request, _) = req.into_parts();
                    let response = HttpResponse::Unauthorized()
                        .json(serde_json::json!({
                            "error": "Unauthorized",
                            "message": "Invalid API key"
                        }))
                        .map_into_right_body();
                    return Ok(ServiceResponse::new(request, response));
                }
            }

            // 2. Try JWT auth via Authorization: Bearer <jwt>
            if extracted_context.is_none() {
                if let Some(token) = req
                    .headers()
                    .get("Authorization")
                    .and_then(|h| h.to_str().ok())
                    .and_then(|h| h.strip_prefix("Bearer "))
                {
                    if !token.is_empty() {
                        // Check token revocation in Redis (FAIL CLOSED if Redis is configured and unreachable!)
                        if let Some(client) = &redis_client {
                            match client.get_multiplexed_async_connection().await {
                                Ok(mut conn) => {
                                    let redis_key = format!("revoked_token:{}", hmac_api_key(token));
                                    let legacy_key = format!("revoked_token:{}", token);
                                    let revoked_hash: Result<bool, _> = redis::cmd("EXISTS")
                                        .arg(&redis_key)
                                        .query_async(&mut conn)
                                        .await;
                                    let revoked_legacy: Result<bool, _> = redis::cmd("EXISTS")
                                        .arg(&legacy_key)
                                        .query_async(&mut conn)
                                        .await;

                                    match (revoked_hash, revoked_legacy) {
                                        (Ok(true), _) | (_, Ok(true)) => {
                                            tracing::warn!(
                                                path = %req_path,
                                                client_ip = %client_ip,
                                                "Auth denied: revoked JWT"
                                            );
                                            let (request, _) = req.into_parts();
                                            let response = HttpResponse::Unauthorized()
                                                .json(serde_json::json!({
                                                    "error": "Unauthorized",
                                                    "message": "Token revoked"
                                                }))
                                                .map_into_right_body();
                                            return Ok(ServiceResponse::new(request, response));
                                        }
                                        (Err(e), _) | (_, Err(e)) => {
                                            tracing::error!(error = %e, "Redis revocation check failed (fail closed)");
                                            let (request, _) = req.into_parts();
                                            let response = HttpResponse::ServiceUnavailable()
                                                .json(serde_json::json!({
                                                    "error": "ServiceUnavailable",
                                                    "message": "Token verification unavailable"
                                                }))
                                                .map_into_right_body();
                                            return Ok(ServiceResponse::new(request, response));
                                        }
                                        (Ok(false), Ok(false)) => {}
                                    }
                                }
                                Err(e) => {
                                    tracing::error!(error = %e, "Redis connection failed during revocation check (fail closed)");
                                    let (request, _) = req.into_parts();
                                    let response = HttpResponse::ServiceUnavailable()
                                        .json(serde_json::json!({
                                            "error": "ServiceUnavailable",
                                            "message": "Token verification unavailable"
                                        }))
                                        .map_into_right_body();
                                    return Ok(ServiceResponse::new(request, response));
                                }
                            }
                        }

                        // STRICT ASYMMETRIC JWKS VERIFICATION (RS256 / ES256 / EdDSA ONLY — never HS256!)
                        let mut decoded_claims = None;

                        if let Some(jwks) = &jwk_set {
                            if let Ok(header) = decode_header(token) {
                                if let Some(kid) = header.kid {
                                    if let Some(jwk) = jwks.find(&kid) {
                                        let expected_alg = match &jwk.algorithm {
                                            AlgorithmParameters::RSA(_) => Some(Algorithm::RS256),
                                            AlgorithmParameters::EllipticCurve(_) => {
                                                Some(Algorithm::ES256)
                                            }
                                            AlgorithmParameters::OctetKeyPair(_) => {
                                                Some(Algorithm::EdDSA)
                                            }
                                            _ => None, // Reject symmetric OctetKey in JWKS
                                        };

                                        if let Some(alg) = expected_alg {
                                            if header.alg == alg {
                                                if let Ok(decoding_key) = DecodingKey::from_jwk(jwk)
                                                {
                                                    let mut validation = Validation::new(alg);
                                                    validation.validate_exp = true;
                                                    validation.validate_nbf = true;
                                                    if let Ok(iss) = std::env::var("JWT_ISSUER") {
                                                        if !iss.is_empty() {
                                                            validation.set_issuer(&[iss]);
                                                        }
                                                    }
                                                    if let Ok(aud) = std::env::var("JWT_AUDIENCE") {
                                                        if !aud.is_empty() {
                                                            validation.set_audience(&[aud]);
                                                        }
                                                    } else {
                                                        validation.validate_aud = false;
                                                    }

                                                    match decode::<JwtClaims>(
                                                        token,
                                                        &decoding_key,
                                                        &validation,
                                                    ) {
                                                        Ok(decoded) => decoded_claims = Some(decoded),
                                                        Err(e) => {
                                                            tracing::debug!(error = ?e, "JWT decode failed");
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                            tracing::error!(
                                "CRITICAL: JWKS is not configured in TenantAuthMiddleware. All JWTs will be rejected."
                            );
                        }

                        if let Some(decoded) = decoded_claims {
                            // Reject refresh tokens used on API endpoints
                            if decoded.claims.token_use.as_deref() == Some("refresh") {
                                tracing::warn!(
                                    path = %req_path,
                                    user_id = %decoded.claims.sub,
                                    "Auth denied: refresh token presented as access token"
                                );
                                let (request, _) = req.into_parts();
                                let response = HttpResponse::Unauthorized()
                                    .json(serde_json::json!({
                                        "error": "Unauthorized",
                                        "message": "Refresh token cannot be used for API access"
                                    }))
                                    .map_into_right_body();
                                return Ok(ServiceResponse::new(request, response));
                            }

                            // Require explicit non-nil tenant_id (NEVER fabricate via Uuid::new_v5)
                            let tenant_id = match decoded.claims.tenant_id {
                                Some(tid) if !tid.is_nil() => tid,
                                _ => {
                                    tracing::warn!(
                                        path = %req_path,
                                        user_id = %decoded.claims.sub,
                                        "Auth denied: JWT missing valid non-nil tenant_id claim"
                                    );
                                    let (request, _) = req.into_parts();
                                    let response = HttpResponse::Unauthorized()
                                        .json(serde_json::json!({
                                            "error": "Unauthorized",
                                            "message": "Invalid tenant claim in token"
                                        }))
                                        .map_into_right_body();
                                    return Ok(ServiceResponse::new(request, response));
                                }
                            };

                            jwt_mfa_verified = decoded.claims.mfa_verified.unwrap_or(false);
                            let user_id = Some(decoded.claims.sub);
                            let tier = decoded.claims.tier.unwrap_or(PricingTier::Free);

                            // Map verified role claim to least-privilege permissions (NEVER unconditional "*")
                            let role_str = extract_role_str(&decoded.claims.role);
                            let permissions = role_to_permissions(role_str.as_deref());

                            let mut ctx = TenantContext::new(
                                tenant_id,
                                user_id,
                                tier,
                                permissions,
                                AuthMethod::Jwt,
                            );
                            if let Some(url) = decoded.claims.db_connection_url {
                                ctx = ctx.with_db_connection_url(url);
                            }
                            extracted_context = Some(ctx);
                        } else {
                            tracing::warn!(
                                path = %req_path,
                                method = %req_method,
                                client_ip = %client_ip,
                                "Auth denied: invalid or expired JWT"
                            );
                            let (request, _) = req.into_parts();
                            let response = HttpResponse::Unauthorized()
                                .json(serde_json::json!({
                                    "error": "Unauthorized",
                                    "message": "Invalid or expired token"
                                }))
                                .map_into_right_body();
                            return Ok(ServiceResponse::new(request, response));
                        }
                    }
                }
            }

            // Must have valid TenantContext; otherwise 401 Unauthorized
            let tenant_ctx = match extracted_context {
                Some(ctx) => ctx,
                None => {
                    tracing::warn!(
                        path = %req_path,
                        method = %req_method,
                        client_ip = %client_ip,
                        "Auth denied: missing tenant credentials"
                    );
                    let (request, _) = req.into_parts();
                    let response = HttpResponse::Unauthorized()
                        .json(serde_json::json!({
                            "error": "Unauthorized",
                            "message": "Missing or invalid tenant authentication credentials"
                        }))
                        .map_into_right_body();
                    return Ok(ServiceResponse::new(request, response));
                }
            };

            // 2.5 IP Whitelisting Check & MFA Check (FAIL CLOSED when Redis is configured)
            if let Some(client) = &redis_client {
                match client.get_multiplexed_async_connection().await {
                    Ok(mut conn) => {
                        let security_key = format!("tenant:{}:security", tenant_ctx.tenant_id);
                        let ip_whitelist_enabled: Result<Option<String>, _> = redis::cmd("HGET")
                            .arg(&security_key)
                            .arg("ip_whitelist_enabled")
                            .query_async(&mut conn)
                            .await;

                        match ip_whitelist_enabled {
                            Ok(Some(enabled)) if enabled == "true" => {
                                let allowed_ips_key =
                                    format!("tenant:{}:allowed_ips", tenant_ctx.tenant_id);
                                let is_allowed: Result<bool, _> = redis::cmd("SISMEMBER")
                                    .arg(&allowed_ips_key)
                                    .arg(&client_ip)
                                    .query_async(&mut conn)
                                    .await;

                                match is_allowed {
                                    Ok(true) => {}
                                    Ok(false) => {
                                        tracing::warn!(
                                            tenant_id = %tenant_ctx.tenant_id,
                                            client_ip = %client_ip,
                                            path = %req_path,
                                            "Access denied: IP not whitelisted"
                                        );
                                        let (request, _) = req.into_parts();
                                        let response = HttpResponse::Forbidden()
                                            .json(serde_json::json!({
                                                "error": "Forbidden",
                                                "message": "IP address not allowed for this tenant"
                                            }))
                                            .map_into_right_body();
                                        return Ok(ServiceResponse::new(request, response));
                                    }
                                    Err(e) => {
                                        tracing::error!(error = %e, "IP whitelist Redis check failed (fail closed)");
                                        let (request, _) = req.into_parts();
                                        let response = HttpResponse::ServiceUnavailable()
                                            .json(serde_json::json!({
                                                "error": "ServiceUnavailable",
                                                "message": "Security policy check unavailable"
                                            }))
                                            .map_into_right_body();
                                        return Ok(ServiceResponse::new(request, response));
                                    }
                                }
                            }
                            Ok(_) => {}
                            Err(e) => {
                                tracing::error!(error = %e, "Tenant security policy Redis check failed (fail closed)");
                                let (request, _) = req.into_parts();
                                let response = HttpResponse::ServiceUnavailable()
                                    .json(serde_json::json!({
                                        "error": "ServiceUnavailable",
                                        "message": "Security policy check unavailable"
                                    }))
                                    .map_into_right_body();
                                return Ok(ServiceResponse::new(request, response));
                            }
                        }

                        // MFA Check on all sensitive routes (payments, security, finance, wallets, infrastructure)
                        let sensitive_prefixes = [
                            "/api/v1/payments",
                            "/api/v1/users/security",
                            "/api/v1/tenants/billing",
                            "/api/v1/security",
                            "/api/v1/commerce/finance",
                            "/api/v1/commerce/credit-terms",
                            "/api/v1/crm/wallets",
                            "/api/v1/infrastructure",
                        ];

                        let is_sensitive = sensitive_prefixes
                            .iter()
                            .any(|p| is_path_match(&req_path, p));

                        if is_sensitive && tenant_ctx.auth_method == AuthMethod::Jwt {
                            if let Some(user_id) = tenant_ctx.user_id {
                                let user_security_key = format!("user:{}:security", user_id);
                                let mfa_enabled: Result<Option<String>, _> = redis::cmd("HGET")
                                    .arg(&user_security_key)
                                    .arg("mfa_enabled")
                                    .query_async(&mut conn)
                                    .await;

                                match mfa_enabled {
                                    Ok(Some(val)) if val == "true" && !jwt_mfa_verified => {
                                        tracing::warn!(
                                            tenant_id = %tenant_ctx.tenant_id,
                                            user_id = %user_id,
                                            path = %req_path,
                                            "Access denied: MFA required"
                                        );
                                        let (request, _) = req.into_parts();
                                        let response = HttpResponse::Forbidden()
                                            .json(serde_json::json!({
                                                "error": "Forbidden",
                                                "message": "MFA required for this route"
                                            }))
                                            .map_into_right_body();
                                        return Ok(ServiceResponse::new(request, response));
                                    }
                                    Ok(_) => {}
                                    Err(e) => {
                                        tracing::error!(error = %e, "MFA Redis check failed (fail closed)");
                                        let (request, _) = req.into_parts();
                                        let response = HttpResponse::ServiceUnavailable()
                                            .json(serde_json::json!({
                                                "error": "ServiceUnavailable",
                                                "message": "MFA verification unavailable"
                                            }))
                                            .map_into_right_body();
                                        return Ok(ServiceResponse::new(request, response));
                                    }
                                }
                            }
                        }

                        // 3. Usage Metering Check via Redis Counter
                        let year_month = chrono::Utc::now().format("%Y-%m").to_string();
                        let redis_key = format!("usage:{}:{}", tenant_ctx.tenant_id, year_month);

                        let current_usage: Result<u64, _> = redis::cmd("INCR")
                            .arg(&redis_key)
                            .query_async(&mut conn)
                            .await;

                        if let Ok(usage) = current_usage {
                            let _: Result<(), _> = redis::cmd("EXPIRE")
                                .arg(&redis_key)
                                .arg(5184000)
                                .query_async(&mut conn)
                                .await;

                            let limit = tenant_ctx.tier.monthly_limit();
                            if usage > limit {
                                tracing::warn!(
                                    tenant_id = %tenant_ctx.tenant_id,
                                    tier = %tenant_ctx.tier,
                                    usage = usage,
                                    limit = limit,
                                    "Request blocked: monthly tier quota exceeded"
                                );
                                let err_payload = PaymentRequiredError {
                                    error: "Payment Required".to_string(),
                                    message: "Usage limit exceeded for current pricing tier"
                                        .to_string(),
                                    tier: tenant_ctx.tier.to_string(),
                                    limit,
                                    current_usage: usage,
                                };
                                let (request, _) = req.into_parts();
                                let response = HttpResponse::PaymentRequired()
                                    .json(err_payload)
                                    .map_into_right_body();
                                return Ok(ServiceResponse::new(request, response));
                            }
                        }
                    }
                    Err(e) => {
                        tracing::error!(error = %e, "Redis connection failed during security policy check (fail closed)");
                        let (request, _) = req.into_parts();
                        let response = HttpResponse::ServiceUnavailable()
                            .json(serde_json::json!({
                                "error": "ServiceUnavailable",
                                "message": "Security policy backend unavailable"
                            }))
                            .map_into_right_body();
                        return Ok(ServiceResponse::new(request, response));
                    }
                }
            }

            // Inject TenantContext into request extensions
            req.extensions_mut().insert(tenant_ctx);

            let res = svc.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}

impl FromRequest for TenantContext {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        match req.extensions().get::<TenantContext>() {
            Some(ctx) => ready(Ok(ctx.clone())),
            None => ready(Err(actix_web::error::ErrorUnauthorized(
                "TenantContext missing from request extensions",
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::middleware::RequirePermission;
    use actix_web::test;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use base64::Engine;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use ring::rand::SystemRandom;
    use ring::signature::{Ed25519KeyPair, KeyPair};

    fn ephemeral_eddsa_jwks() -> (EncodingKey, JwkSet, String) {
        let rng = SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
        let keypair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
        let x_b64 = URL_SAFE_NO_PAD.encode(keypair.public_key().as_ref());
        let kid = "test-ed25519-key".to_string();
        let jwks_json = serde_json::json!({
            "keys": [{
                "kty": "OKP",
                "crv": "Ed25519",
                "kid": kid,
                "alg": "EdDSA",
                "use": "sig",
                "x": x_b64
            }]
        });
        let jwks: JwkSet = serde_json::from_value(jwks_json).unwrap();
        let enc_key = EncodingKey::from_ed_der(pkcs8.as_ref());
        (enc_key, jwks, kid)
    }

    #[actix_web::test]
    async fn test_missing_auth_returns_401() {
        let app = test::init_service(
            actix_web::App::new()
                .wrap(TenantAuthMiddleware::new())
                .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
        )
        .await;

        let req = test::TestRequest::get().uri("/test").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn test_unauthenticated_x_tenant_id_returns_401() {
        let tenant_id = Uuid::new_v4();
        let app = test::init_service(
            actix_web::App::new()
                .wrap(TenantAuthMiddleware::new())
                .route("/test", web::get().to(|_: TenantContext| async { HttpResponse::Ok().finish() })),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("X-Tenant-Id", tenant_id.to_string()))
            .insert_header(("X-Tenant-Tier", "Enterprise"))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn test_public_path_boundary_not_bypassable() {
        let app = test::init_service(
            actix_web::App::new()
                .wrap(TenantAuthMiddleware::new())
                .route("/health", web::get().to(|| async { HttpResponse::Ok().finish() }))
                .route("/health-admin", web::get().to(|| async { HttpResponse::Ok().finish() })),
        )
        .await;

        let ok_resp = test::call_service(&app, test::TestRequest::get().uri("/health").to_request()).await;
        assert_eq!(ok_resp.status(), actix_web::http::StatusCode::OK);

        let blocked_resp = test::call_service(&app, test::TestRequest::get().uri("/health-admin").to_request()).await;
        assert_eq!(blocked_resp.status(), actix_web::http::StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn test_jwt_user_role_does_not_get_wildcard_admin() {
        let (enc_key, jwks, kid) = ephemeral_eddsa_jwks();
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let claims = JwtClaims {
            sub: user_id,
            role: Some(serde_json::json!("user")),
            exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
            tenant_id: Some(tenant_id),
            tier: Some(PricingTier::Growth),
            mfa_verified: None,
            token_use: Some("access".to_string()),
            nbf: None,
            iss: None,
            aud: None,
            db_connection_url: None,
        };
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(kid);
        let token = encode(&header, &claims, &enc_key).unwrap();

        let app = test::init_service(
            actix_web::App::new()
                .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
                .route(
                    "/read",
                    web::get()
                        .to(|_: TenantContext| async { HttpResponse::Ok().finish() })
                        .wrap(RequirePermission::new("analytics:read")),
                )
                .route(
                    "/admin",
                    web::delete()
                        .to(|_: TenantContext| async { HttpResponse::Ok().finish() })
                        .wrap(RequirePermission::new("security:admin")),
                ),
        )
        .await;

        let read_resp = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/read")
                .insert_header(("Authorization", format!("Bearer {}", token)))
                .to_request(),
        )
        .await;
        assert_eq!(read_resp.status(), actix_web::http::StatusCode::OK);

        let admin_resp = test::call_service(
            &app,
            test::TestRequest::delete()
                .uri("/admin")
                .insert_header(("Authorization", format!("Bearer {}", token)))
                .to_request(),
        )
        .await;
        assert_eq!(admin_resp.status(), actix_web::http::StatusCode::FORBIDDEN);
    }

    #[actix_web::test]
    async fn test_jwt_refresh_token_and_missing_tenant_rejected() {
        let (enc_key, jwks, kid) = ephemeral_eddsa_jwks();
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(kid);

        let refresh_claims = JwtClaims {
            sub: Uuid::new_v4(),
            role: Some(serde_json::json!("admin")),
            exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
            tenant_id: Some(Uuid::new_v4()),
            tier: Some(PricingTier::Growth),
            mfa_verified: None,
            token_use: Some("refresh".to_string()),
            nbf: None,
            iss: None,
            aud: None,
            db_connection_url: None,
        };
        let refresh_token = encode(&header, &refresh_claims, &enc_key).unwrap();

        let nil_tenant_claims = JwtClaims {
            sub: Uuid::new_v4(),
            role: Some(serde_json::json!("admin")),
            exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
            tenant_id: Some(Uuid::nil()),
            tier: Some(PricingTier::Growth),
            mfa_verified: None,
            token_use: Some("access".to_string()),
            nbf: None,
            iss: None,
            aud: None,
            db_connection_url: None,
        };
        let nil_token = encode(&header, &nil_tenant_claims, &enc_key).unwrap();

        let app = test::init_service(
            actix_web::App::new()
                .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
                .route("/test", web::get().to(|_: TenantContext| async { HttpResponse::Ok().finish() })),
        )
        .await;

        let r1 = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/test")
                .insert_header(("Authorization", format!("Bearer {}", refresh_token)))
                .to_request(),
        )
        .await;
        assert_eq!(r1.status(), actix_web::http::StatusCode::UNAUTHORIZED);
        let b1: serde_json::Value = test::read_body_json(r1).await;
        assert_eq!(
            b1["message"].as_str(),
            Some("Refresh token cannot be used for API access")
        );

        let r2 = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/test")
                .insert_header(("Authorization", format!("Bearer {}", nil_token)))
                .to_request(),
        )
        .await;
        assert_eq!(r2.status(), actix_web::http::StatusCode::UNAUTHORIZED);
        let b2: serde_json::Value = test::read_body_json(r2).await;
        assert_eq!(
            b2["message"].as_str(),
            Some("Invalid tenant claim in token")
        );
    }
}
