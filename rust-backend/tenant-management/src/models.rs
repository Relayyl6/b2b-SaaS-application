use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use sqlx::FromRow;
use utoipa::ToSchema;
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct Tenant {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub config: Value, // JSONB field
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[derive(Clone)]
pub struct TenantConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stripe_connect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payment_config: Option<PaymentConfig>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feature_flags: Option<FeatureFlags>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_allowlist: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub webhook_timeout_ms: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_webhook_retries: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_requests: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_window_seconds: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct PaymentConfig {
    pub currency: String,
    pub payment_methods: Vec<String>,
    pub minimum_payout: Option<f64>,
    pub payout_frequency: String, // daily, weekly, monthly
}

#[derive(Debug, Serialize, Deserialize, ToSchema, Clone)]
pub struct FeatureFlags {
    pub enable_analytics: bool,
    pub enable_webhooks: bool,
    pub enable_inventory_sync: bool,
    pub enable_vector_search: bool,
    pub enable_crdt_updates: bool,
    pub enable_multi_currency: Option<bool>,
    pub enable_advanced_shipping: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, FromRow, ToSchema)]
pub struct ApiKey {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub prefix: String,
    #[serde(skip_serializing)]
    #[allow(dead_code)]
    pub hashed_key: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub deleted_at: Option<DateTime<Utc>>,
}

impl ApiKey {
    pub fn to_response(&self, plaintext_key: Option<&str>) -> ApiKeyResponse {
        ApiKeyResponse {
            id: self.id,
            tenant_id: self.tenant_id,
            name: self.name.clone(),
            prefix: self.prefix.clone(),
            key: plaintext_key.map(|k| k.to_string()),
            scopes: self.scopes.clone(),
            expires_at: self.expires_at,
            created_at: self.created_at,
            last_used_at: self.last_used_at,
            revoked_at: self.revoked_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ApiKeyResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub prefix: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    pub scopes: Vec<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTenantRequest {
    pub name: String,
    pub slug: String,
    pub config: Option<TenantConfig>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTenantRequest {
    pub name: Option<String>,
    pub slug: Option<String>,
    pub config: Option<TenantConfig>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct GenerateKeyRequest {
    pub name: String,
    pub scopes: Vec<String>,
    pub expires_at: Option<DateTime<Utc>>,
    pub key_type: String,
    pub environment: String,
    pub tenant_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct GenerateKeyResponse {
    pub api_key: ApiKeyResponse,
    pub plaintext_key: String,
    pub prefix: String,
    pub key_type: String,
    pub environment: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TenantResponse {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub config: TenantConfig,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Tenant> for TenantResponse {
    fn from(tenant: Tenant) -> Self {
        let config: TenantConfig = serde_json::from_value(tenant.config.clone())
            .unwrap_or(TenantConfig {
                stripe_connect_id: None, payment_config: None, feature_flags: None,
                ip_allowlist: None, webhook_timeout_ms: None, max_webhook_retries: None,
                rate_limit_requests: None, rate_limit_window_seconds: None,
            });
        Self {
            id: tenant.id, name: tenant.name, slug: tenant.slug,
            config, created_at: tenant.created_at, updated_at: tenant.updated_at,
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListTenantsResponse {
    pub tenants: Vec<TenantResponse>,
    pub total: i64,
    pub offset: i64,
    pub limit: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ListApiKeysResponse {
    pub api_keys: Vec<ApiKeyResponse>,
    pub total: usize,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct HealthResponse {
    pub status: String,
    pub service: String,
    pub version: String,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct CreateCustomFieldRequest {
    pub entity_type: String,
    pub field_name: String,
    pub field_type: String,
    pub is_required: bool,
}
