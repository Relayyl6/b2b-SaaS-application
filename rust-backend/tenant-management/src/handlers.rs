use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;
use chrono::Utc;
use bcrypt::{hash, DEFAULT_COST};
use rand::distributions::Alphanumeric;
use rand::{thread_rng, Rng};
use crate::db::TenantRepo;
use crate::models::*;
use crate::events;

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Health check OK", body = HealthResponse)
    )
)]
pub async fn health() -> Result<impl Responder, crate::errors::TenantError> {
    Ok(HttpResponse::Ok().json(HealthResponse {
        status: "healthy".to_string(),
        service: "tenant-management".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }))
}

#[utoipa::path(
    post,
    path = "/v1/tenants",
    request_body = CreateTenantRequest,
    responses((status = 201, description = "Tenant created successfully", body = TenantResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn create_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, publisher: web::Data<platform::streams::StreamPublisher>, req: web::Json<CreateTenantRequest>) -> Result<impl Responder, crate::errors::TenantError> {
    let config = req.config.clone().unwrap_or(TenantConfig {
        stripe_connect_id: None, payment_config: None,
        feature_flags: Some(FeatureFlags { enable_analytics: true, enable_webhooks: true, enable_inventory_sync: true, enable_vector_search: true, enable_crdt_updates: true, enable_multi_currency: Some(false), enable_advanced_shipping: Some(false) }),
        ip_allowlist: Some(vec![]), webhook_timeout_ms: Some(30000), max_webhook_retries: Some(3), rate_limit_requests: Some(1000), rate_limit_window_seconds: Some(60),
    });
    match repo.create_tenant(&pool, &req.name, &req.slug, config).await {
        Ok(tenant) => { let _ = events::publish_tenant_created(&pool, &tenant, &publisher).await; Ok(HttpResponse::Created().json(TenantResponse::from(tenant))) }
        Err(e) => Err(crate::errors::TenantError::Database(e))
    }
}

#[utoipa::path(
    get,
    path = "/v1/tenants/{tenant_id}",
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 200, description = "Tenant found", body = TenantResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, path: web::Path<Uuid>) -> Result<impl Responder, crate::errors::TenantError> {
    match repo.get_tenant_by_id(&pool, &path.into_inner()).await {
        Ok(Some(tenant)) => Ok(HttpResponse::Ok().json(TenantResponse::from(tenant))),
        Ok(None) => Err(crate::errors::TenantError::NotFound),
        Err(e) => Err(crate::errors::TenantError::Database(e))
    }
}

#[utoipa::path(
    get,
    path = "/v1/tenants",
    params(("offset" = Option<i64>, Query, description = "Pagination offset"), ("limit" = Option<i64>, Query, description = "Pagination limit")),
    responses((status = 200, description = "List of tenants", body = ListTenantsResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn list_tenants(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, query: web::Query<serde_json::Value>) -> Result<impl Responder, crate::errors::TenantError> {
    let offset = query.get("offset").and_then(|v| v.as_i64()).unwrap_or(0);
    let limit = query.get("limit").and_then(|v| v.as_i64()).unwrap_or(20).min(100);
    match repo.list_tenants(&pool, offset, limit).await {
        Ok(tenants) => {
            let trs: Vec<TenantResponse> = tenants.into_iter().map(TenantResponse::from).collect();
            Ok(HttpResponse::Ok().json(ListTenantsResponse { total: trs.len() as i64, tenants: trs, offset, limit }))
        }
        Err(e) => Err(crate::errors::TenantError::Database(e))
    }
}

#[utoipa::path(
    put,
    path = "/v1/tenants/{tenant_id}",
    request_body = UpdateTenantRequest,
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 200, description = "Tenant updated successfully", body = TenantResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn update_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, publisher: web::Data<platform::streams::StreamPublisher>, path: web::Path<Uuid>, req: web::Json<UpdateTenantRequest>) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    let current = match repo.get_tenant_by_id(&pool, &tenant_id).await {
        Ok(Some(t)) => t,
        _ => return Err(crate::errors::TenantError::NotFound),
    };
    let mut config: TenantConfig = serde_json::from_value(current.config).unwrap_or(TenantConfig { stripe_connect_id: None, payment_config: None, feature_flags: None, ip_allowlist: None, webhook_timeout_ms: None, max_webhook_retries: None, rate_limit_requests: None, rate_limit_window_seconds: None });
    if let Some(new_config) = &req.config {
        if let Some(stripe_id) = &new_config.stripe_connect_id { config.stripe_connect_id = Some(stripe_id.clone()); }
        if let Some(payment) = &new_config.payment_config { config.payment_config = Some(payment.clone()); }
    }
    match repo.update_tenant(&pool, &tenant_id, req.name.clone(), req.slug.clone(), config).await {
        Ok(Some(tenant)) => { let _ = events::publish_tenant_updated(&pool, &tenant, &publisher).await; Ok(HttpResponse::Ok().json(TenantResponse::from(tenant))) }
        Err(e) => Err(crate::errors::TenantError::Database(e)),
        _ => Err(crate::errors::TenantError::Internal)
    }
}

#[utoipa::path(
    delete,
    path = "/v1/tenants/{tenant_id}",
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 204, description = "Tenant deleted successfully")),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn delete_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, publisher: web::Data<platform::streams::StreamPublisher>, path: web::Path<Uuid>) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    let tenant = repo.get_tenant_by_id(&pool, &tenant_id).await;
    match repo.soft_delete_tenant(&pool, &tenant_id).await {
        Ok(result) if result.rows_affected() > 0 => {
            if let Ok(Some(t)) = tenant { let _ = events::publish_tenant_deleted(&pool, &t, &publisher).await; }
            Ok(HttpResponse::NoContent().finish())
        }
        Err(e) => Err(crate::errors::TenantError::Database(e)),
        _ => Err(crate::errors::TenantError::NotFound)
    }
}

#[utoipa::path(
    get,
    path = "/v1/tenants/{tenant_id}/keys",
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 200, description = "List of API keys", body = ListApiKeysResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn list_api_keys(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, path: web::Path<Uuid>) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    match repo.list_api_keys(&pool, &tenant_id).await {
        Ok(keys) => {
            let key_responses: Vec<ApiKeyResponse> = keys.into_iter().map(|key| key.to_response(None)).collect();
            Ok(HttpResponse::Ok().json(ListApiKeysResponse { total: key_responses.len(), api_keys: key_responses }))
        }
        Err(e) => Err(crate::errors::TenantError::Database(e))
    }
}

#[utoipa::path(
    post,
    path = "/v1/tenants/{tenant_id}/keys",
    request_body = GenerateKeyRequest,
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 201, description = "API key generated successfully", body = GenerateKeyResponse)),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn generate_api_key(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, publisher: web::Data<platform::streams::StreamPublisher>, path: web::Path<Uuid>, req: web::Json<GenerateKeyRequest>) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    let auth_key = crate::auth::generate_api_key("csk", "live");

    match repo.generate_api_key(&pool, &tenant_id, &req.name, &auth_key.prefix, &auth_key.hash, req.scopes.clone(), req.expires_at).await {
        Ok(key) => {
            let _ = events::publish_api_key_generated(&pool, &key, &tenant_id, &publisher).await;
            Ok(HttpResponse::Created().json(GenerateKeyResponse { api_key: key.to_response(Some(&auth_key.plaintext)), plaintext_key: auth_key.plaintext.clone() }))
        }
        Err(e) => Err(crate::errors::TenantError::Database(e))
    }
}

#[utoipa::path(
    delete,
    path = "/v1/tenants/{tenant_id}/keys/{key_id}",
    params(("tenant_id" = Uuid, Path, description = "Tenant ID"), ("key_id" = Uuid, Path, description = "API Key ID")),
    responses((status = 204, description = "API key revoked successfully")),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn revoke_api_key(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, publisher: web::Data<platform::streams::StreamPublisher>, path: web::Path<(Uuid, Uuid)>) -> Result<impl Responder, crate::errors::TenantError> {
    let (tenant_id, key_id) = path.into_inner();
    let key = repo.get_api_key_by_id(&pool, &key_id, &tenant_id).await;
    match repo.revoke_api_key(&pool, &key_id, &tenant_id).await {
        Ok(result) if result.rows_affected() > 0 => {
            if let Ok(Some(k)) = key { let _ = events::publish_api_key_revoked(&pool, &k, &tenant_id, &publisher).await; }
            Ok(HttpResponse::NoContent().finish())
        }
        Err(e) => Err(crate::errors::TenantError::Database(e)),
        _ => Err(crate::errors::TenantError::NotFound)
    }
}


