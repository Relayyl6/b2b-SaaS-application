//! Canonical internal microservice ports & URL resolution helpers.
//! Aligns with `AGENTS.md` Section 3 (The 10 Core Services + API Gateway).

pub const API_GATEWAY_PORT: u16 = 8080;
pub const TENANT_MANAGEMENT_PORT: u16 = 3002;
pub const PRODUCT_CATALOG_PORT: u16 = 3003;
pub const USER_MANAGEMENT_PORT: u16 = 3004;
pub const ORDER_SERVICE_PORT: u16 = 3005;
pub const INVENTORY_MANAGEMENT_PORT: u16 = 3006;
pub const ANALYTICS_PORT: u16 = 3007;
pub const LOGISTICS_PORT: u16 = 3008;
pub const NOTIFICATIONS_PORT: u16 = 3009;
pub const PAYMENTS_PORT: u16 = 3010;
pub const SUPPLIER_MANAGEMENT_PORT: u16 = 3011;

/// Resolves an internal microservice URL from environment variables, falling back
/// to `http://127.0.0.1:<default_port>` for local development.
pub fn resolve_service_url(env_var: &str, default_port: u16) -> String {
    std::env::var(env_var)
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("http://127.0.0.1:{}", default_port))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_ports_match_architecture() {
        assert_eq!(API_GATEWAY_PORT, 8080);
        assert_eq!(ANALYTICS_PORT, 3007);
        assert_eq!(NOTIFICATIONS_PORT, 3009);
        assert_eq!(PAYMENTS_PORT, 3010);
        assert_eq!(SUPPLIER_MANAGEMENT_PORT, 3011);
    }
}
