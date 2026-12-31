use sqlx::{PgPool, postgres::PgQueryResult};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde_json::Value;
use crate::models::{Tenant, TenantConfig, ApiKey};

pub struct TenantRepo;

impl TenantRepo {
    pub fn new() -> Self {
        Self
    }

    pub async fn create_tenant(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        name: &str,
        slug: &str,
        config: TenantConfig,
    ) -> Result<Tenant, sqlx::Error> {
        let config_json = serde_json::to_value(&config).unwrap_or(Value::Null);
        
        let row = sqlx::query_as::<_, Tenant>(
            r#"
            INSERT INTO tenants (id, name, email, tier, payment_config, feature_flags, ip_allowlist, webhook_config, rate_limit_override, created_at, updated_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW(), NOW())
            RETURNING id, name, email as slug, tier, payment_config as config, created_at, updated_at, NULL as deleted_at
            "#
        )
        .bind(Uuid::new_v4())
        .bind(name)
        .bind(slug)
        .bind("enterprise")
        .bind(&config_json)
        .bind(&config_json)
        .bind(Vec::<String>::new())
        .bind(&config_json)
        .bind(1000)
        .fetch_one(&mut **tx)
        .await?;

        Ok(row)
    }

    pub async fn get_tenant_by_id(
        &self,
        pool: &PgPool,
        tenant_id: &Uuid,
    ) -> Result<Option<Tenant>, sqlx::Error> {
        let row = sqlx::query_as::<_, Tenant>(
            r#"
            SELECT id, name, email as slug, payment_config as config, created_at, updated_at, NULL as deleted_at
            FROM tenants
            WHERE id = $1
            "#
        )
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

        Ok(row)
    }

    pub async fn list_tenants(
        &self,
        pool: &PgPool,
        offset: i64,
        limit: i64,
    ) -> Result<Vec<Tenant>, sqlx::Error> {
        let rows = sqlx::query_as::<_, Tenant>(
            r#"
            SELECT id, name, email as slug, payment_config as config, created_at, updated_at, NULL as deleted_at
            FROM tenants
            ORDER BY created_at DESC
            LIMIT $1 OFFSET $2
            "#
        )
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

        Ok(rows)
    }

    pub async fn update_tenant(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        tenant_id: &Uuid,
        name: Option<String>,
        slug: Option<String>,
        config: TenantConfig,
    ) -> Result<Option<Tenant>, sqlx::Error> {
        let config_json = serde_json::to_value(&config).unwrap_or(Value::Null);
        
        let row = sqlx::query_as::<_, Tenant>(
            r#"
            UPDATE tenants
            SET 
                name = COALESCE($1, name),
                email = COALESCE($2, email),
                payment_config = $3, 
                updated_at = NOW()
            WHERE id = $4
            RETURNING id, name, email as slug, payment_config as config, created_at, updated_at, NULL as deleted_at
            "#
        )
        .bind(name)
        .bind(slug)
        .bind(&config_json)
        .bind(tenant_id)
        .fetch_optional(&mut **tx)
        .await?;

        Ok(row)
    }

    pub async fn soft_delete_tenant(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        tenant_id: &Uuid,
    ) -> Result<PgQueryResult, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE tenants
            SET deleted_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(tenant_id)
        .execute(&mut **tx)
        .await?;

        Ok(result)
    }

    pub async fn list_api_keys(
        &self,
        pool: &PgPool,
        tenant_id: &Uuid,
    ) -> Result<Vec<ApiKey>, sqlx::Error> {
        let rows = sqlx::query_as::<_, ApiKey>(
            r#"
            SELECT id, tenant_id, name, key_prefix as prefix, key_hash as hashed_key, scopes, expires_at, created_at, last_used_at, NULL as revoked_at, NULL as deleted_at
            FROM api_keys
            WHERE tenant_id = $1 AND is_active = TRUE
            ORDER BY created_at DESC
            "#
        )
        .bind(tenant_id)
        .fetch_all(pool)
        .await?;

        Ok(rows)
    }

    pub async fn generate_api_key(
        &self,
        pool: &PgPool,
        tenant_id: &Uuid,
        name: &str,
        prefix: &str,
        hashed_key: &str,
        key_type: &str,
        environment: &str,
        scopes: Vec<String>,
        expires_at: Option<DateTime<Utc>>,
        new_id: Uuid,
    ) -> Result<ApiKey, sqlx::Error> {
        let scopes_json = serde_json::to_value(&scopes).unwrap_or(Value::Null);
        let row = sqlx::query_as::<_, ApiKey>(
            r#"
            INSERT INTO api_keys (id, tenant_id, name, key_prefix, key_hash, key_type, environment, scopes, expires_at, created_at, last_used_at, is_active)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW(), NULL, TRUE)
            RETURNING id, tenant_id, name, key_prefix as prefix, key_hash as hashed_key, scopes, expires_at, created_at, last_used_at, NULL as revoked_at, NULL as deleted_at
            "#
        )
        .bind(new_id)
        .bind(tenant_id)
        .bind(name)
        .bind(prefix)
        .bind(hashed_key)
        .bind(key_type)
        .bind(environment)
        .bind(&scopes_json)
        .bind(expires_at)
        .fetch_one(pool)
        .await?;

        Ok(row)
    }

    pub async fn revoke_api_key(
        &self,
        pool: &PgPool,
        key_id: &Uuid,
        tenant_id: &Uuid,
    ) -> Result<Option<String>, sqlx::Error> {
        let key_hash = sqlx::query_scalar::<_, String>(
            r#"
            UPDATE api_keys
            SET is_active = FALSE
            WHERE id = $1 AND tenant_id = $2
            RETURNING key_hash
            "#
        )
        .bind(key_id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

        Ok(key_hash)
    }

    pub async fn get_api_key_by_id(
        &self,
        pool: &PgPool,
        key_id: &Uuid,
        tenant_id: &Uuid,
    ) -> Result<Option<ApiKey>, sqlx::Error> {
        let row = sqlx::query_as::<_, ApiKey>(
            r#"
            SELECT id, tenant_id, name, key_prefix as prefix, key_hash as hashed_key, scopes, expires_at, created_at, last_used_at, NULL as revoked_at, NULL as deleted_at
            FROM api_keys
            WHERE id = $1 AND tenant_id = $2 AND is_active = TRUE
            "#
        )
        .bind(key_id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

        Ok(row)
    }
}