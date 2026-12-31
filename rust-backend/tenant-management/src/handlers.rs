use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;
use chrono::Utc;
use crate::db::TenantRepo;
use crate::models::*;
use crate::events;
use crate::auth;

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
pub async fn create_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, req: web::Json<CreateTenantRequest>) -> Result<impl Responder, crate::errors::TenantError> {
    let config = req.config.clone().unwrap_or(TenantConfig {
        stripe_connect_id: None, payment_config: None,
        feature_flags: Some(FeatureFlags { enable_analytics: true, enable_webhooks: true, enable_inventory_sync: true, enable_vector_search: true, enable_crdt_updates: true, enable_multi_currency: Some(false), enable_advanced_shipping: Some(false) }),
        ip_allowlist: Some(vec![]), webhook_timeout_ms: Some(30000), max_webhook_retries: Some(3), rate_limit_requests: Some(1000), rate_limit_window_seconds: Some(60),
    });
    
    let mut tx = pool.begin().await.map_err(crate::errors::TenantError::Database)?;
    match repo.create_tenant(&mut tx, &req.name, &req.slug, config).await {
        Ok(tenant) => { 
            if let Err(e) = events::publish_tenant_created(&mut tx, &tenant).await {
                tracing::error!("Failed to publish tenant.created: {}", e);
            }
            tx.commit().await.map_err(crate::errors::TenantError::Database)?;
            Ok(HttpResponse::Created().json(TenantResponse::from(tenant))) 
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
        }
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
        Err(e) => Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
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
        Err(e) => Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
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
pub async fn update_tenant(
    ctx: web::ReqData<platform::tenant::TenantContext>,
    repo: web::Data<TenantRepo>, 
    pool: web::Data<sqlx::PgPool>, 
    path: web::Path<Uuid>, 
    req: web::Json<UpdateTenantRequest>
) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    let current = match repo.get_tenant_by_id(&pool, &tenant_id).await {
        Ok(Some(t)) => t,
        _ => return Err(crate::errors::TenantError::NotFound),
    };
    let mut config: TenantConfig = serde_json::from_value(current.config).unwrap_or(TenantConfig { stripe_connect_id: None, payment_config: None, feature_flags: None, ip_allowlist: None, webhook_timeout_ms: None, max_webhook_retries: None, rate_limit_requests: None, rate_limit_window_seconds: None });
    
    if let Some(new_config) = &req.config {
        if let Some(stripe_id) = &new_config.stripe_connect_id { config.stripe_connect_id = Some(stripe_id.clone()); }
        if let Some(payment) = &new_config.payment_config { config.payment_config = Some(payment.clone()); }
        if let Some(flags) = &new_config.feature_flags {
            if flags.enable_webhooks && !ctx.tier.can_use_advanced_webhooks() {
                return Err(crate::errors::TenantError::Validation(format!("Webhooks are not available on the {} tier.", ctx.tier)));
            }
            if flags.enable_multi_currency.unwrap_or(false) && !ctx.tier.can_use_multi_currency() {
                return Err(crate::errors::TenantError::Validation(format!("Multi-currency is not available on the {} tier.", ctx.tier)));
            }
            config.feature_flags = Some(flags.clone());
        }
    }

    let mut tx = pool.begin().await.map_err(crate::errors::TenantError::Database)?;
    match repo.update_tenant(&mut tx, &tenant_id, req.name.clone(), req.slug.clone(), config).await {
        Ok(Some(tenant)) => { 
            if let Err(e) = events::publish_tenant_updated(&mut tx, &tenant).await {
                tracing::error!("Failed to publish tenant.updated: {}", e);
            }
            tx.commit().await.map_err(crate::errors::TenantError::Database)?;
            Ok(HttpResponse::Ok().json(TenantResponse::from(tenant))) 
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
        }
        _ => {
            let _ = tx.rollback().await;
            Err(crate::errors::TenantError::Internal)
        }
    }
}

#[utoipa::path(
    delete,
    path = "/v1/tenants/{tenant_id}",
    params(("tenant_id" = Uuid, Path, description = "Tenant ID")),
    responses((status = 204, description = "Tenant deleted successfully")),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn delete_tenant(repo: web::Data<TenantRepo>, pool: web::Data<sqlx::PgPool>, path: web::Path<Uuid>) -> Result<impl Responder, crate::errors::TenantError> {
    let tenant_id = path.into_inner();
    let tenant = repo.get_tenant_by_id(&pool, &tenant_id).await;
    
    let mut tx = pool.begin().await.map_err(crate::errors::TenantError::Database)?;
    match repo.soft_delete_tenant(&mut tx, &tenant_id).await {
        Ok(result) if result.rows_affected() > 0 => {
            if let Ok(Some(t)) = tenant { 
                if let Err(e) = events::publish_tenant_deleted(&mut tx, &t).await {
                    tracing::error!("Failed to publish tenant.deleted: {}", e);
                }
            }
            tx.commit().await.map_err(crate::errors::TenantError::Database)?;
            Ok(HttpResponse::NoContent().finish())
        }
        Err(e) => {
            let _ = tx.rollback().await;
            Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
        }
        _ => {
            let _ = tx.rollback().await;
            Err(crate::errors::TenantError::NotFound)
        }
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
        Err(e) => Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) })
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
pub async fn generate_api_key(
    repo: web::Data<TenantRepo>,
    pool: web::Data<sqlx::PgPool>,
    redis_client: web::Data<redis::Client>,
    req: web::Json<GenerateKeyRequest>,
) -> impl Responder {
    // Validate scopes against the central permission allowlist (blocks arbitrary "*" self-grant)
    for scope in &req.scopes {
        if !platform::tenant::is_valid_scope(scope) {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "invalid_scope",
                "message": format!("Unsupported API key scope: {}", scope)
            }));
        }
    }

    let api_key = auth::generate_api_key(&req.key_type, &req.environment);
    let new_id = uuid::Uuid::new_v4();

    let row = repo.generate_api_key(
        pool.as_ref(),
        &req.tenant_id,
        &req.name,
        &api_key.prefix,
        &api_key.hash,
        &req.key_type,
        &req.environment,
        req.scopes.clone(),
        req.expires_at,
        new_id
    ).await;

    if row.is_err() {
        return HttpResponse::InternalServerError().body("Database error");
    }

    // Resolve authoritative tenant pricing tier from DB (never trust client headers)
    let tenant_tier = sqlx::query_scalar::<_, Option<String>>(
        "SELECT tier FROM tenants WHERE id = $1"
    )
    .bind(&req.tenant_id)
    .fetch_optional(pool.as_ref())
    .await
    .ok()
    .flatten()
    .flatten()
    .and_then(|t| t.parse::<platform::tenant::PricingTier>().ok())
    .unwrap_or(platform::tenant::PricingTier::Free);

    // 2. Write-Through Cache to Redis indexed strictly by HMAC-SHA256 hash (NEVER plaintext key)
    let record = serde_json::json!({
        "id": new_id,
        "tenant_id": req.tenant_id,
        "key_prefix": api_key.prefix,
        "key_hash": api_key.hash,
        "permissions": req.scopes,
        "rate_limit_override": None::<u64>,
        "is_active": true,
        "tier": tenant_tier,
        "expires_at": req.expires_at
    });

    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        let redis_key = format!("api_key:hmac:{}", api_key.hash);
        let _: Result<(), _> = redis::cmd("SET")
            .arg(&redis_key)
            .arg(record.to_string())
            .query_async(&mut conn)
            .await;
    }

    // 3. Return plaintext key exactly once to the user
    HttpResponse::Created().json(GenerateKeyResponse {
        api_key: ApiKeyResponse {
            id: new_id,
            tenant_id: req.tenant_id,
            name: req.name.clone(),
            prefix: api_key.prefix.clone(),
            key: None,
            scopes: req.scopes.clone(),
            expires_at: req.expires_at,
            created_at: Utc::now(),
            last_used_at: None,
            revoked_at: None,
        },
        prefix: api_key.prefix,
        key_type: req.key_type.clone(),
        environment: req.environment.clone(),
        plaintext_key: api_key.plaintext,
    })
}



#[utoipa::path(
    post,
    path = "/v1/tenants/fields",
    request_body = CreateCustomFieldRequest,
    responses((status = 201, description = "Custom field created"))
)]
pub async fn create_custom_field(
    pool: web::Data<sqlx::PgPool>,
    req: web::Json<CreateCustomFieldRequest>,
) -> Result<impl Responder, crate::errors::TenantError> {
    // In a real app, tenant_id comes from auth context. Using a dummy/default for simplicity here, 
    // or you can extract it from headers/middleware.
    let tenant_id = Uuid::new_v4(); // Placeholder

    sqlx::query::<sqlx::Postgres>(
        "INSERT INTO tenant_field_schemas (tenant_id, entity_type, field_name, field_type, is_required)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant_id, entity_type, field_name) DO UPDATE 
         SET field_type = EXCLUDED.field_type, is_required = EXCLUDED.is_required"
    )
    .bind(tenant_id)
    .bind(&req.entity_type)
    .bind(&req.field_name)
    .bind(&req.field_type)
    .bind(req.is_required)
    .execute(pool.get_ref())
    .await
    .map_err(|e| crate::errors::TenantError::Validation(e.to_string()))?;

    Ok(HttpResponse::Created().json(serde_json::json!({"status": "success"})))
}

#[utoipa::path(
    get,
    path = "/v1/tenants/fields/{entity_type}",
    responses((status = 200, description = "List of custom fields"))
)]
pub async fn get_custom_fields(
    pool: web::Data<sqlx::PgPool>,
    path: web::Path<String>,
) -> Result<impl Responder, crate::errors::TenantError> {
    let entity_type = path.into_inner();
    let tenant_id = Uuid::new_v4(); // Placeholder

    let fields_rows = sqlx::query::<sqlx::Postgres>(
        "SELECT entity_type, field_name, field_type, is_required FROM tenant_field_schemas WHERE tenant_id = $1 AND entity_type = $2"
    )
    .bind(tenant_id)
    .bind(&entity_type)
    .fetch_all(pool.get_ref())
    .await
    .map_err(|e| crate::errors::TenantError::Validation(e.to_string()))?;

    use sqlx::Row;
    let fields = fields_rows.into_iter().map(|row| {
        platform::metadata::CustomFieldSchema {
            entity_type: row.get("entity_type"),
            field_name: row.get("field_name"),
            field_type: row.get("field_type"),
            is_required: row.get("is_required"),
        }
    }).collect::<Vec<_>>();

    Ok(HttpResponse::Ok().json(fields))
}




#[utoipa::path(
    delete,
    path = "/v1/tenants/{tenant_id}/keys/{key_id}",
    responses((status = 204, description = "API Key revoked"))
)]
pub async fn revoke_api_key(
    repo: web::Data<crate::db::TenantRepo>,
    pool: web::Data<sqlx::PgPool>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<impl actix_web::Responder, crate::errors::TenantError> {
    let (tenant_id, key_id) = path.into_inner();
    let revoked_hash = repo
        .revoke_api_key(pool.as_ref(), &key_id, &tenant_id)
        .await
        .map_err(|e| crate::errors::TenantError::Validation(e.to_string()))?;

    let Some(key_hash) = revoked_hash else {
        return Err(crate::errors::TenantError::NotFound);
    };

    // Immediately evict hashed key from Redis so revocation takes effect at once
    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        let redis_key = format!("api_key:hmac:{}", key_hash);
        let _: Result<(), _> = redis::cmd("DEL")
            .arg(&redis_key)
            .query_async(&mut conn)
            .await;
    }

    Ok(actix_web::HttpResponse::NoContent().finish())
}

#[derive(serde::Deserialize)]
pub struct UpdateAgentRequest {
    pub team: String,
    pub available: bool,
}

pub async fn update_agent_profile(
    path: actix_web::web::Path<(uuid::Uuid, uuid::Uuid)>,
    req: actix_web::web::Json<UpdateAgentRequest>,
    publisher: actix_web::web::Data<platform::streams::StreamPublisher>,
) -> actix_web::HttpResponse {
    let (tenant_id, user_id) = path.into_inner();
    
    // In a real implementation, we would persist this config to a tenant_agent_settings table here.
    // For now, we instantly publish the state change to the event bus for Analytics to consume.
    
    crate::events::publish_agent_updated(
        tenant_id,
        user_id,
        &req.team,
        req.available,
        &publisher
    ).await;

    actix_web::HttpResponse::Ok().json(serde_json::json!({
        "status": "success",
        "message": "Agent profile updated and event published"
    }))
}

pub async fn get_api_key(
    repo: web::Data<TenantRepo>,
    pool: web::Data<sqlx::PgPool>,
    path: web::Path<(uuid::Uuid, uuid::Uuid)>,
) -> Result<impl Responder, crate::errors::TenantError> {
    let (tenant_id, key_id) = path.into_inner();

    match repo.get_api_key_by_id(pool.as_ref(), &key_id, &tenant_id).await {
        Ok(Some(key)) => Ok(HttpResponse::Ok().json(key.to_response(None))),
        Ok(None) => Err(crate::errors::TenantError::NotFound),
        Err(e) => Err(if let sqlx::Error::Database(db_err) = &e { if db_err.constraint() == Some("tenants_slug_key") || db_err.is_unique_violation() { crate::errors::TenantError::Conflict } else { crate::errors::TenantError::Database(e) } } else { crate::errors::TenantError::Database(e) }),
    }
}


