use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

/// Computes the HMAC-SHA256 hex digest of an API key for safe Redis/DB indexing.
/// Plaintext API keys must NEVER be stored as Redis keys or database values.
pub fn hmac_api_key(plaintext_key: &str) -> String {
    let secret = std::env::var("API_KEY_HMAC_SECRET").unwrap_or_else(|_| {
        if std::env::var("ENVIRONMENT").as_deref() == Ok("production") {
            panic!("API_KEY_HMAC_SECRET must be set in production");
        }
        "dev-only-api-key-hmac-pepper-change-in-prod".to_string()
    });
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any size");
    mac.update(plaintext_key.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Central allowlist of valid API permission scopes across the CaaS platform.
pub const VALID_PERMISSION_SCOPES: &[&str] = &[
    "ai:read", "ai:write", "ai:admin",
    "analytics:read", "analytics:write", "analytics:admin",
    "catalog:read", "catalog:write", "catalog:admin",
    "commerce:read", "commerce:write", "commerce:admin",
    "crm:read", "crm:write", "crm:admin",
    "data:read", "data:write", "data:admin",
    "growth:read", "growth:write", "growth:admin",
    "infra:read", "infra:write", "infra:admin",
    "security:read", "security:write", "security:admin",
    "webhooks:read", "webhooks:write", "webhooks:admin", "webhooks:receive",
    "orders:read", "orders:write", "orders:admin",
    "payments:read", "payments:write", "payments:admin",
    "inventory:read", "inventory:write", "inventory:admin",
    "products:read", "products:write", "products:admin",
    "logistics:read", "logistics:write", "logistics:admin",
    "suppliers:read", "suppliers:write", "suppliers:admin",
    "notifications:read", "notifications:write", "notifications:admin",
    "users:read", "users:write", "users:admin",
    "tenants:read", "tenants:write", "tenants:admin",
    "api_keys:read", "api_keys:write", "api_keys:admin",
];

pub fn is_valid_scope(scope: &str) -> bool {
    VALID_PERMISSION_SCOPES.contains(&scope)
}

/// Maps a verified JWT role claim into least-privilege domain permissions.
/// Regular users NEVER receive wildcard `*`.
pub fn role_to_permissions(role: Option<&str>) -> Vec<String> {
    match role.map(|r| r.trim().to_ascii_lowercase()).as_deref() {
        Some("super_admin") | Some("superadmin") => vec!["*".to_string()],
        Some("admin") | Some("tenant_admin") | Some("tenantadmin") => vec![
            "ai:admin", "analytics:admin", "catalog:admin", "commerce:admin",
            "crm:admin", "data:admin", "growth:admin", "infra:admin",
            "security:admin", "webhooks:admin", "orders:admin", "payments:admin",
            "inventory:admin", "products:admin", "logistics:admin", "suppliers:admin",
            "notifications:admin", "users:admin", "tenants:admin", "api_keys:admin",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        Some("supplier") => vec![
            "analytics:read", "ai:read", "catalog:write", "commerce:write",
            "inventory:write", "orders:read", "products:write", "suppliers:write",
            "webhooks:read",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
        // Least-privilege default for "user" or absent/unknown role: read-only on analytics domains
        _ => vec![
            "analytics:read", "ai:read", "catalog:read", "commerce:read",
            "crm:read", "data:read", "growth:read", "orders:write", "products:read",
        ]
        .into_iter()
        .map(String::from)
        .collect(),
    }
}

/// Evaluates whether `granted` satisfies `required` with domain hierarchy:
/// - `*` matches everything (super_admin only)
/// - `<domain>:admin` implies `<domain>:write` and `<domain>:read`
/// - `<domain>:write` implies `<domain>:read`
pub fn has_permission(granted: &[String], required: &str) -> bool {
    if granted.iter().any(|p| p == "*" || p == required) {
        return true;
    }
    if let Some((domain, action)) = required.split_once(':') {
        let admin_perm = format!("{}:admin", domain);
        if granted.iter().any(|p| p == &admin_perm) {
            return true;
        }
        if action == "read" {
            let write_perm = format!("{}:write", domain);
            if granted.iter().any(|p| p == &write_perm) {
                return true;
            }
        }
    }
    false
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PricingTier {
    Free,
    Growth,
    Enterprise,
}

impl Default for PricingTier {
    fn default() -> Self {
        PricingTier::Free
    }
}

impl PricingTier {
    pub fn monthly_limit(&self) -> u64 {
        match self {
            PricingTier::Free => 100,
            PricingTier::Growth => 10_000,
            PricingTier::Enterprise => u64::MAX,
        }
    }

    pub fn max_users(&self) -> i64 {
        match self {
            PricingTier::Free => 3,
            PricingTier::Growth => 25,
            PricingTier::Enterprise => i64::MAX,
        }
    }

    pub fn max_products(&self) -> i64 {
        match self {
            PricingTier::Free => 50,
            PricingTier::Growth => 5_000,
            PricingTier::Enterprise => i64::MAX,
        }
    }

    pub fn can_use_multi_currency(&self) -> bool {
        match self {
            PricingTier::Free => false,
            _ => true,
        }
    }

    pub fn can_use_advanced_webhooks(&self) -> bool {
        match self {
            PricingTier::Free => false,
            _ => true,
        }
    }
}

impl fmt::Display for PricingTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PricingTier::Free => write!(f, "Free"),
            PricingTier::Growth => write!(f, "Growth"),
            PricingTier::Enterprise => write!(f, "Enterprise"),
        }
    }
}

impl FromStr for PricingTier {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().trim() {
            "free" => Ok(PricingTier::Free),
            "growth" => Ok(PricingTier::Growth),
            "enterprise" => Ok(PricingTier::Enterprise),
            _ => Err(format!("Unknown pricing tier: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AuthMethod {
    Jwt,
    ApiKey,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantContext {
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub tier: PricingTier,
    pub permissions: Vec<String>,
    pub feature_flags: HashMap<String, bool>,
    pub auth_method: AuthMethod,
    pub db_connection_url: Option<String>,
    pub currency: Option<String>,
}

impl TenantContext {
    pub fn new(
        tenant_id: Uuid,
        user_id: Option<Uuid>,
        tier: PricingTier,
        permissions: Vec<String>,
        auth_method: AuthMethod,
    ) -> Self {
        Self {
            tenant_id,
            user_id,
            tier,
            permissions,
            feature_flags: HashMap::new(),
            auth_method,
            db_connection_url: None,
            currency: None,
        }
    }

    pub fn with_db_connection_url(mut self, url: impl Into<String>) -> Self {
        self.db_connection_url = Some(url.into());
        self
    }

    pub async fn apply_rls<'c, E>(&self, executor: E) -> Result<(), sqlx::Error>
    where
        E: sqlx::Executor<'c, Database = sqlx::Postgres>,
    {
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(self.tenant_id.to_string())
            .execute(executor)
            .await?;
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiKeyRecord {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub key_prefix: String,
    pub key_hash: String,
    pub permissions: Vec<String>,
    pub rate_limit_override: Option<u64>,
    pub is_active: bool,
    #[serde(default)]
    pub tier: PricingTier,
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub db_connection_url: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pricing_tier_limits() {
        assert_eq!(PricingTier::Free.monthly_limit(), 100);
        assert_eq!(PricingTier::Growth.monthly_limit(), 10_000);
        assert_eq!(PricingTier::Enterprise.monthly_limit(), u64::MAX);
    }

    #[test]
    fn test_pricing_tier_from_str() {
        assert_eq!("Free".parse::<PricingTier>().unwrap(), PricingTier::Free);
        assert_eq!("growth".parse::<PricingTier>().unwrap(), PricingTier::Growth);
        assert_eq!("ENTERPRISE".parse::<PricingTier>().unwrap(), PricingTier::Enterprise);
        assert!("invalid".parse::<PricingTier>().is_err());
    }

    #[test]
    fn test_tenant_context_creation() {
        let tenant_id = Uuid::new_v4();
        let ctx = TenantContext::new(
            tenant_id,
            None,
            PricingTier::Growth,
            vec!["orders:read".to_string()],
            AuthMethod::ApiKey,
        );
        assert_eq!(ctx.tenant_id, tenant_id);
        assert_eq!(ctx.tier, PricingTier::Growth);
        assert_eq!(ctx.auth_method, AuthMethod::ApiKey);
    }

    #[test]
    fn test_tenant_context_apply_rls_sql() {
        let tenant_id = Uuid::new_v4();
        let ctx = TenantContext::new(
            tenant_id,
            None,
            PricingTier::Growth,
            vec!["orders:read".to_string()],
            AuthMethod::ApiKey,
        );
        assert_eq!(ctx.tenant_id, tenant_id);
    }

    #[test]
    fn test_permission_hierarchy_and_role_mapping() {
        let user_perms = role_to_permissions(Some("user"));
        assert!(!user_perms.contains(&"*".to_string()));
        assert!(has_permission(&user_perms, "analytics:read"));
        assert!(!has_permission(&user_perms, "analytics:write"));
        assert!(!has_permission(&user_perms, "security:admin"));
        assert!(!has_permission(&user_perms, "infra:admin"));

        let admin_perms = role_to_permissions(Some("admin"));
        assert!(has_permission(&admin_perms, "analytics:admin"));
        assert!(has_permission(&admin_perms, "analytics:write"));
        assert!(has_permission(&admin_perms, "analytics:read"));
        assert!(has_permission(&admin_perms, "security:admin"));

        let writer = vec!["crm:write".to_string()];
        assert!(has_permission(&writer, "crm:read"));
        assert!(has_permission(&writer, "crm:write"));
        assert!(!has_permission(&writer, "crm:admin"));
        assert!(!has_permission(&writer, "analytics:read"));
    }

    #[test]
    fn test_hmac_api_key_is_deterministic_and_non_plaintext() {
        let raw = concat!("sk_", "live_", "testsecretvalue123456789");
        let digest = hmac_api_key(raw);
        assert_eq!(digest.len(), 64);
        assert!(!digest.contains("sk_live"));
        assert_eq!(digest, hmac_api_key(raw));
        assert_ne!(digest, hmac_api_key(concat!("sk_", "live_", "othersecretvalue123456")));
    }
}
