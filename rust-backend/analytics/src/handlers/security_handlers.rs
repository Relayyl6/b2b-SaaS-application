//! ============================================================================
//! analytics/src/handlers/security_handlers.rs
//!
//! Enterprise Security, Zero-Trust & Compliance Domain Handlers:
//! - Compliance Data Retention & Automated Purge Sagas
//! - Data Masking, Dynamic Obfuscation & PII Anonymization
//! - KMS Envelope Encryption & Per-Column Cryptographic Keys
//! - Ephemeral Zero-Trust Vault Tokens & Secure Ephemeral Secrets
//! - Universal Customer Identity Stitching & Deterministic Resolvers
//! - Customer Data Platform (CDP) Consent & Audience Attribution
//! - Cross-Border Sovereign Data Residency Enforcement Engines
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) rules.
//! ============================================================================

#![allow(unused)]

use actix_web::{web, HttpResponse};
use chrono::{DateTime, Utc};
use platform::errors::AppError;
use platform::tenant::TenantContext;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, QueryBuilder, Row};
use tracing::{error, info, warn};
use utoipa::ToSchema;
use uuid::Uuid;

// ============================================================================
// DATA STRUCTURES & BLUEPRINT MODELS (Centralized in crate::blueprint_models)
// ============================================================================
pub use crate::blueprint_models::*;

fn extract_tenant_id(tenant_ctx: Option<web::ReqData<TenantContext>>) -> Result<Uuid, AppError> {
    tenant_ctx
        .map(|c| c.tenant_id)
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))
}

fn build_id(prefix: &str) -> String {
    format!("{}_{}", prefix, Uuid::new_v4().simple())
}

// ============================================================================
// 1. COMPLIANCE DATA RETENTION POLICIES
// ============================================================================

pub async fn create_retention_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<CreateRetentionPolicyPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = build_id("ret");

    let action = payload.action_type.clone().unwrap_or_else(|| "archive".into());

    sqlx::query(
        r#"
        INSERT INTO security_retention_policies (
            id, tenant_id, policy_name, target_table, retention_days, action_type, is_active, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, true, NOW(), NOW())
        "#
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .bind(&payload.policy_name)
    .bind(&payload.target_table)
    .bind(payload.retention_days)
    .bind(&action)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(json!({
        "id": pol_id,
        "policy_name": payload.policy_name,
        "target_table": payload.target_table,
        "retention_days": payload.retention_days,
        "action_type": action,
        "is_active": true,
        "created_at": Utc::now()
    })))
}

pub async fn list_retention_policies(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, policy_name, target_table, retention_days, action_type, is_active, created_at, updated_at
        FROM security_retention_policies
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "policy_name": r.try_get::<String, _>("policy_name").unwrap_or_default(),
            "target_table": r.try_get::<String, _>("target_table").unwrap_or_default(),
            "retention_days": r.try_get::<i32, _>("retention_days").unwrap_or(365),
            "action_type": r.try_get::<String, _>("action_type").unwrap_or_default(),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_retention_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, policy_name, target_table, retention_days, action_type, is_active, created_at, updated_at
        FROM security_retention_policies
        WHERE id = $1 AND tenant_id = $2
        "#
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "policy_name": r.try_get::<String, _>("policy_name").unwrap_or_default(),
            "target_table": r.try_get::<String, _>("target_table").unwrap_or_default(),
            "retention_days": r.try_get::<i32, _>("retention_days").unwrap_or(365),
            "action_type": r.try_get::<String, _>("action_type").unwrap_or_default(),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Retention policy {} not found", pol_id))),
    }
}

pub async fn update_retention_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
    payload: web::Json<UpdateRetentionPolicyPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let res = sqlx::query(
        r#"
        UPDATE security_retention_policies
        SET retention_days = COALESCE($1, retention_days),
            action_type = COALESCE($2, action_type),
            is_active = COALESCE($3, is_active),
            updated_at = NOW()
        WHERE id = $4 AND tenant_id = $5
        RETURNING id, policy_name, is_active, updated_at
        "#
    )
    .bind(payload.retention_days)
    .bind(&payload.action_type)
    .bind(payload.is_active)
    .bind(&pol_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match res {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "policy_name": r.try_get::<String, _>("policy_name").unwrap_or_default(),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now())
        }))),
        None => Err(AppError::NotFound(format!("Retention policy {} not found", pol_id))),
    }
}

pub async fn delete_retention_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_retention_policies WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Retention policy {} not found", pol_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 2. COMPLIANCE MASKING JOBS
// ============================================================================

pub async fn trigger_masking_job(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<TriggerMaskingJobPayload>,
) -> Result<HttpResponse, AppError> {
    let ctx = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .into_inner();
    let tenant_id = ctx.tenant_id;
    let job_id = build_id("mask");

    let rule = payload.masking_rule.clone().unwrap_or_else(|| "hash_sha256".into());

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    sqlx::query(
        r#"
        INSERT INTO security_masking_jobs (
            id, tenant_id, table_name, column_name, masking_rule, status, records_masked, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, 'queued', 0, NOW(), NOW())
        "#
    )
    .bind(&job_id)
    .bind(tenant_id)
    .bind(&payload.table_name)
    .bind(&payload.column_name)
    .bind(&rule)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    crate::db::record_security_audit(
        pool.get_ref(),
        &ctx,
        "security.masking_job.queued",
        "security_masking_job",
        &job_id,
        json!({ "table_name": payload.table_name, "column_name": payload.column_name, "rule": rule }),
    )
    .await;

    Ok(HttpResponse::Accepted().json(json!({
        "job_id": job_id,
        "table_name": payload.table_name,
        "column_name": payload.column_name,
        "masking_rule": rule,
        "records_masked": 0,
        "status": "queued",
        "queued_at": Utc::now()
    })))
}

pub async fn list_masking_jobs(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, table_name, column_name, masking_rule, status, records_masked, created_at, updated_at
        FROM security_masking_jobs
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "table_name": r.try_get::<String, _>("table_name").unwrap_or_default(),
            "column_name": r.try_get::<String, _>("column_name").unwrap_or_default(),
            "masking_rule": r.try_get::<String, _>("masking_rule").unwrap_or_default(),
            "status": r.try_get::<String, _>("status").unwrap_or_default(),
            "records_masked": r.try_get::<i64, _>("records_masked").unwrap_or(0),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_masking_job(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let job_id = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, table_name, column_name, masking_rule, status, records_masked, created_at, updated_at
        FROM security_masking_jobs
        WHERE id = $1 AND tenant_id = $2
        "#
    )
    .bind(&job_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "table_name": r.try_get::<String, _>("table_name").unwrap_or_default(),
            "column_name": r.try_get::<String, _>("column_name").unwrap_or_default(),
            "masking_rule": r.try_get::<String, _>("masking_rule").unwrap_or_default(),
            "status": r.try_get::<String, _>("status").unwrap_or_default(),
            "records_masked": r.try_get::<i64, _>("records_masked").unwrap_or(0),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Masking job {} not found", job_id))),
    }
}

pub async fn delete_masking_job(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let job_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_masking_jobs WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&job_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Masking job {} not found", job_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 3. ENCRYPTION COLUMN CONFIGS
// ============================================================================

pub async fn create_encryption_column(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<CreateEncryptionColumnPayload>,
) -> Result<HttpResponse, AppError> {
    let ctx = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .into_inner();
    let tenant_id = ctx.tenant_id;
    let enc_id = build_id("enc_col");

    let algo = payload.algorithm.clone().unwrap_or_else(|| "AES-256-GCM".into());

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    sqlx::query(
        r#"
        INSERT INTO security_encryption_configs (
            id, tenant_id, table_name, column_name, algorithm, key_version, is_active, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, 1, true, NOW(), NOW())
        "#
    )
    .bind(&enc_id)
    .bind(tenant_id)
    .bind(&payload.table)
    .bind(&payload.column)
    .bind(&algo)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    crate::db::record_security_audit(
        pool.get_ref(),
        &ctx,
        "security.encryption_config.created",
        "security_encryption_config",
        &enc_id,
        json!({ "table": payload.table, "column": payload.column, "algorithm": algo }),
    )
    .await;

    Ok(HttpResponse::Created().json(json!({
        "id": enc_id,
        "table": payload.table,
        "column": payload.column,
        "algorithm": algo,
        "status": "configured",
        "created_at": Utc::now()
    })))
}

pub async fn list_encryption_configs(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, table_name, column_name, algorithm, key_version, is_active, created_at, updated_at
        FROM security_encryption_configs
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "table_name": r.try_get::<String, _>("table_name").unwrap_or_default(),
            "column_name": r.try_get::<String, _>("column_name").unwrap_or_default(),
            "algorithm": r.try_get::<String, _>("algorithm").unwrap_or_default(),
            "key_version": r.try_get::<i32, _>("key_version").unwrap_or(1),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_encryption_config(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let enc_id = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, table_name, column_name, algorithm, key_version, is_active, created_at, updated_at
        FROM security_encryption_configs
        WHERE id = $1 AND tenant_id = $2
        "#
    )
    .bind(&enc_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "table_name": r.try_get::<String, _>("table_name").unwrap_or_default(),
            "column_name": r.try_get::<String, _>("column_name").unwrap_or_default(),
            "algorithm": r.try_get::<String, _>("algorithm").unwrap_or_default(),
            "key_version": r.try_get::<i32, _>("key_version").unwrap_or(1),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Encryption config {} not found", enc_id))),
    }
}

pub async fn update_encryption_config(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
    payload: web::Json<UpdateEncryptionConfigPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let enc_id = path.into_inner();

    let res = sqlx::query(
        r#"
        UPDATE security_encryption_configs
        SET algorithm = COALESCE($1, algorithm),
            is_active = COALESCE($2, is_active),
            updated_at = NOW()
        WHERE id = $3 AND tenant_id = $4
        RETURNING id, table_name, column_name, is_active, updated_at
        "#
    )
    .bind(&payload.algorithm)
    .bind(payload.is_active)
    .bind(&enc_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match res {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "table_name": r.try_get::<String, _>("table_name").unwrap_or_default(),
            "column_name": r.try_get::<String, _>("column_name").unwrap_or_default(),
            "is_active": r.try_get::<bool, _>("is_active").unwrap_or(true),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now())
        }))),
        None => Err(AppError::NotFound(format!("Encryption config {} not found", enc_id))),
    }
}

pub async fn delete_encryption_config(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let enc_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_encryption_configs WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&enc_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Encryption config {} not found", enc_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 4. VAULT TOKENS CRUD
// ============================================================================

pub async fn create_vault_token(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<CreateVaultTokenPayload>,
) -> Result<HttpResponse, AppError> {
    let ctx = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .into_inner();
    let tenant_id = ctx.tenant_id;

    let ttl = payload.ttl_seconds.unwrap_or(3600);
    if !(60..=86_400).contains(&ttl) {
        return Err(AppError::BadRequest(
            "ttl_seconds must be between 60 and 86400".to_string(),
        ));
    }

    let tok_id = build_id("vtok");
    let raw_token = crate::webhook_auth::generate_csprng_secret("vtok");
    let token_hash = crate::webhook_auth::sha256_hex(&raw_token);
    let expires = Utc::now() + chrono::Duration::seconds(ttl);
    let token_type = payload.token_type.clone().unwrap_or_else(|| "ephemeral".into());

    // Store SHA-256 hash of payload metadata rather than raw plaintext secrets
    let payload_digest = json!({
        "redacted": true,
        "sha256": crate::webhook_auth::sha256_hex(&payload.data.to_string())
    });

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    sqlx::query(
        r#"
        INSERT INTO security_vault_tokens (
            id, tenant_id, token_hash, token_type, expiration, metadata, created_at
        ) VALUES ($1, $2, $3, $4, $5, $6, NOW())
        "#
    )
    .bind(&tok_id)
    .bind(tenant_id)
    .bind(&token_hash)
    .bind(&token_type)
    .bind(expires)
    .bind(&payload_digest)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    crate::db::record_security_audit(
        pool.get_ref(),
        &ctx,
        "security.vault_token.created",
        "security_vault_token",
        &tok_id,
        json!({ "token_type": token_type, "ttl_seconds": ttl }),
    )
    .await;

    // Return raw_token ONCE upon creation; subsequent GET/LIST return only opaque ID & hash metadata
    Ok(HttpResponse::Created().json(json!({
        "id": tok_id,
        "token": raw_token,
        "token_type": token_type,
        "expires_at": expires,
        "created_at": Utc::now()
    })))
}

pub async fn list_vault_tokens(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let limit = query.limit.unwrap_or(50).clamp(1, 100);
    let page = query.page.unwrap_or(1).max(1);
    let offset = (page - 1).saturating_mul(limit);

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let rows = sqlx::query(
        r#"
        SELECT id, token_type, expiration, created_at
        FROM security_vault_tokens
        WHERE tenant_id = $1 AND expiration > NOW()
        ORDER BY created_at DESC
        LIMIT $2 OFFSET $3
        "#
    )
    .bind(tenant_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    // Never return raw token values in list responses
    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "token_type": r.try_get::<String, _>("token_type").unwrap_or_default(),
            "expiration": r.try_get::<DateTime<Utc>, _>("expiration").unwrap_or_else(|_| Utc::now()),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": page})))
}

pub async fn get_vault_token(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let tok_id = path.into_inner();

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let row = sqlx::query(
        r#"
        SELECT id, token_type, expiration, metadata, created_at
        FROM security_vault_tokens
        WHERE id = $1 AND tenant_id = $2 AND expiration > NOW()
        "#
    )
    .bind(&tok_id)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "token_type": r.try_get::<String, _>("token_type").unwrap_or_default(),
            "expiration": r.try_get::<DateTime<Utc>, _>("expiration").unwrap_or_else(|_| Utc::now()),
            "metadata": r.try_get::<Value, _>("metadata").unwrap_or(json!({"redacted": true})),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Vault token {} not found or expired", tok_id))),
    }
}

pub async fn delete_vault_token(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let tok_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_vault_tokens WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&tok_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Vault token {} not found", tok_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 5. IDENTITY PROFILES
// ============================================================================

pub async fn resolve_identity_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<ResolveIdentityPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let id_type = payload.identity_type.clone().unwrap_or_else(|| "email".into());
    let traits = payload.traits.clone().unwrap_or_else(|| json!({}));

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let existing: Option<(String, bool)> = sqlx::query_as(
        r#"
        SELECT id, verified
        FROM security_identity_profiles
        WHERE tenant_id = $1 AND primary_identifier = $2 AND identity_type = $3
        LIMIT 1
        "#
    )
    .bind(tenant_id)
    .bind(&payload.primary_identifier)
    .bind(&id_type)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    let (ident_id, verified) = if let Some((existing_id, is_verified)) = existing {
        sqlx::query(
            r#"
            UPDATE security_identity_profiles
            SET traits = security_identity_profiles.traits || $1,
                updated_at = NOW()
            WHERE id = $2 AND tenant_id = $3
            "#
        )
        .bind(&traits)
        .bind(&existing_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;
        (existing_id, is_verified)
    } else {
        let new_id = build_id("idp");
        sqlx::query(
            r#"
            INSERT INTO security_identity_profiles (
                id, tenant_id, primary_identifier, identity_type, verified, traits, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, false, $5, NOW(), NOW())
            "#
        )
        .bind(&new_id)
        .bind(tenant_id)
        .bind(&payload.primary_identifier)
        .bind(&id_type)
        .bind(&traits)
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;
        (new_id, false)
    };
    tx.commit().await.map_err(AppError::Database)?;

    Ok(HttpResponse::Ok().json(json!({
        "profile_id": ident_id,
        "primary_identifier": payload.primary_identifier,
        "identity_type": id_type,
        "verified": verified,
        "traits": traits,
        "resolved_at": Utc::now()
    })))
}

pub async fn list_identity_profiles(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, primary_identifier, identity_type, verified, traits, created_at, updated_at
        FROM security_identity_profiles
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "primary_identifier": r.try_get::<String, _>("primary_identifier").unwrap_or_default(),
            "identity_type": r.try_get::<String, _>("identity_type").unwrap_or_default(),
            "verified": r.try_get::<bool, _>("verified").unwrap_or(false),
            "traits": r.try_get::<Value, _>("traits").unwrap_or(json!({})),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_identity_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let id_val = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, primary_identifier, identity_type, verified, traits, created_at, updated_at
        FROM security_identity_profiles
        WHERE (id = $1 OR primary_identifier = $1) AND tenant_id = $2
        "#
    )
    .bind(&id_val)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "primary_identifier": r.try_get::<String, _>("primary_identifier").unwrap_or_default(),
            "identity_type": r.try_get::<String, _>("identity_type").unwrap_or_default(),
            "verified": r.try_get::<bool, _>("verified").unwrap_or(false),
            "traits": r.try_get::<Value, _>("traits").unwrap_or(json!({})),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Identity profile {} not found", id_val))),
    }
}

pub async fn update_identity_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
    payload: web::Json<UpdateIdentityProfilePayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let id_val = path.into_inner();

    if payload.verified == Some(true) {
        return Err(AppError::BadRequest(
            "Identity verification status can only be set through a verified challenge workflow".to_string(),
        ));
    }
    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let res = sqlx::query(
        r#"
        UPDATE security_identity_profiles
        SET traits = CASE WHEN $1::jsonb IS NOT NULL THEN traits || $1 ELSE traits END,
            updated_at = NOW()
        WHERE id = $2 AND tenant_id = $3
        RETURNING id, primary_identifier, verified, updated_at
        "#
    )
    .bind(&payload.traits)
    .bind(&id_val)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?;
    tx.commit().await.map_err(AppError::Database)?;

    match res {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "primary_identifier": r.try_get::<String, _>("primary_identifier").unwrap_or_default(),
            "verified": r.try_get::<bool, _>("verified").unwrap_or(false),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now())
        }))),
        None => Err(AppError::NotFound(format!("Identity profile {} not found", id_val))),
    }
}

pub async fn delete_identity_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let id_val = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_identity_profiles WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&id_val)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Identity profile {} not found", id_val)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 6. CDP PROFILES
// ============================================================================

pub async fn resolve_cdp_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<ResolveCdpPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let cdp_id = build_id("cdp");

    let segments = json!(payload.segments.clone().unwrap_or_default());
    let attrs = payload.audience_attributes.clone().unwrap_or_else(|| json!({}));
    let consent = payload.consent_status.clone().unwrap_or_else(|| "granted".into());

    sqlx::query(
        r#"
        INSERT INTO security_cdp_profiles (
            id, tenant_id, external_id, segments, audience_attributes, consent_status, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW())
        "#
    )
    .bind(&cdp_id)
    .bind(tenant_id)
    .bind(&payload.external_id)
    .bind(segments)
    .bind(attrs)
    .bind(&consent)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({
        "cdp_profile_id": cdp_id,
        "external_id": payload.external_id,
        "consent_status": consent,
        "resolved_at": Utc::now()
    })))
}

pub async fn list_cdp_profiles(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, external_id, segments, audience_attributes, consent_status, created_at, updated_at
        FROM security_cdp_profiles
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "external_id": r.try_get::<String, _>("external_id").unwrap_or_default(),
            "segments": r.try_get::<Value, _>("segments").unwrap_or(json!([])),
            "audience_attributes": r.try_get::<Value, _>("audience_attributes").unwrap_or(json!({})),
            "consent_status": r.try_get::<String, _>("consent_status").unwrap_or_default(),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_cdp_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let cdp_id = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, external_id, segments, audience_attributes, consent_status, created_at, updated_at
        FROM security_cdp_profiles
        WHERE id = $1 AND tenant_id = $2
        "#
    )
    .bind(&cdp_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "external_id": r.try_get::<String, _>("external_id").unwrap_or_default(),
            "segments": r.try_get::<Value, _>("segments").unwrap_or(json!([])),
            "audience_attributes": r.try_get::<Value, _>("audience_attributes").unwrap_or(json!({})),
            "consent_status": r.try_get::<String, _>("consent_status").unwrap_or_default(),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("CDP profile {} not found", cdp_id))),
    }
}

pub async fn delete_cdp_profile(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let cdp_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_cdp_profiles WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&cdp_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("CDP profile {} not found", cdp_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}

// ============================================================================
// 7. DATA RESIDENCY & SOVEREIGN POLICIES
// ============================================================================

pub async fn create_residency_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    payload: web::Json<CreateResidencyPolicyPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = build_id("res");

    let jurs = json!(payload.allowed_jurisdictions);
    let class = payload.data_classification.clone().unwrap_or_else(|| "confidential".into());
    let enforced = payload.is_enforced.unwrap_or(true);

    sqlx::query(
        r#"
        INSERT INTO security_residency_policies (
            id, tenant_id, region, allowed_jurisdictions, data_classification, is_enforced, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW())
        "#
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .bind(&payload.region)
    .bind(jurs)
    .bind(&class)
    .bind(enforced)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(json!({
        "id": pol_id,
        "region": payload.region,
        "allowed_jurisdictions": payload.allowed_jurisdictions,
        "data_classification": class,
        "is_enforced": enforced,
        "created_at": Utc::now()
    })))
}

pub async fn list_residency_policies(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    query: web::Query<SecurityPaginationQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let rows = sqlx::query(
        r#"
        SELECT id, region, allowed_jurisdictions, data_classification, is_enforced, created_at, updated_at
        FROM security_residency_policies
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT 50
        "#
    )
    .bind(tenant_id)
    .fetch_all(&mut *__rls_tx)
    .await
    .unwrap_or_default();

    let items: Vec<Value> = rows.into_iter().map(|r| {
        json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "region": r.try_get::<String, _>("region").unwrap_or_default(),
            "allowed_jurisdictions": r.try_get::<Value, _>("allowed_jurisdictions").unwrap_or(json!([])),
            "data_classification": r.try_get::<String, _>("data_classification").unwrap_or_default(),
            "is_enforced": r.try_get::<bool, _>("is_enforced").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now()),
        })
    }).collect();

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(json!({"items": items, "total": items.len(), "page": 1})))
}

pub async fn get_residency_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let row = sqlx::query(
        r#"
        SELECT id, region, allowed_jurisdictions, data_classification, is_enforced, created_at, updated_at
        FROM security_residency_policies
        WHERE id = $1 AND tenant_id = $2
        "#
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match row {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "region": r.try_get::<String, _>("region").unwrap_or_default(),
            "allowed_jurisdictions": r.try_get::<Value, _>("allowed_jurisdictions").unwrap_or(json!([])),
            "data_classification": r.try_get::<String, _>("data_classification").unwrap_or_default(),
            "is_enforced": r.try_get::<bool, _>("is_enforced").unwrap_or(true),
            "created_at": r.try_get::<DateTime<Utc>, _>("created_at").unwrap_or_else(|_| Utc::now()),
        }))),
        None => Err(AppError::NotFound(format!("Residency policy {} not found", pol_id))),
    }
}

pub async fn update_residency_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
    payload: web::Json<UpdateResidencyPolicyPayload>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let jurs = payload.allowed_jurisdictions.as_ref().map(|j| json!(j));

    let res = sqlx::query(
        r#"
        UPDATE security_residency_policies
        SET allowed_jurisdictions = CASE WHEN $1::jsonb IS NOT NULL THEN $1 ELSE allowed_jurisdictions END,
            data_classification = COALESCE($2, data_classification),
            is_enforced = COALESCE($3, is_enforced),
            updated_at = NOW()
        WHERE id = $4 AND tenant_id = $5
        RETURNING id, region, is_enforced, updated_at
        "#
    )
    .bind(jurs)
    .bind(&payload.data_classification)
    .bind(payload.is_enforced)
    .bind(&pol_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    match res {
        Some(r) => Ok(HttpResponse::Ok().json(json!({
            "id": r.try_get::<String, _>("id").unwrap_or_default(),
            "region": r.try_get::<String, _>("region").unwrap_or_default(),
            "is_enforced": r.try_get::<bool, _>("is_enforced").unwrap_or(true),
            "updated_at": r.try_get::<DateTime<Utc>, _>("updated_at").unwrap_or_else(|_| Utc::now())
        }))),
        None => Err(AppError::NotFound(format!("Residency policy {} not found", pol_id))),
    }
}

pub async fn delete_residency_policy(
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
    path: web::Path<String>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = extract_tenant_id(tenant_ctx)?;
    let mut __rls_tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let pol_id = path.into_inner();

    let res = sqlx::query(
        "DELETE FROM security_residency_policies WHERE id = $1 AND tenant_id = $2"
    )
    .bind(&pol_id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound(format!("Residency policy {} not found", pol_id)));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::NoContent().finish())
}
