//! ============================================================================
//! analytics/src/routes/security.rs
//!
//! Enterprise Security, Zero-Trust & Compliance Domain Routes:
//! - Compliance Data Retention Policies
//! - PII Masking & Obfuscation Jobs
//! - KMS Column Encryption Configurations
//! - Ephemeral Zero-Trust Vault Tokens
//! - Identity Resolution & Graph Stitching
//! - CDP Audience & Consent Profiles
//! - Sovereign Data Residency Policies
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) isolation.
//! ============================================================================

#![allow(unused)]

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::security_handlers::*;

/// Configure all Security, Compliance, KMS Encryption, Vault & Sovereign Residency endpoints.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/security")
            // ── Compliance Retention Policies CRUD ─────────────────────────
            .service(
                web::scope("/compliance/retention")
                    .route("", web::post().to(create_retention_policy).wrap(RequirePermission::new("security:admin")))
                    .route("", web::get().to(list_retention_policies).wrap(RequirePermission::new("security:read")))
                    .route("/{id}", web::get().to(get_retention_policy).wrap(RequirePermission::new("security:read")))
                    .route("/{id}", web::patch().to(update_retention_policy).wrap(RequirePermission::new("security:admin")))
                    .route("/{id}", web::put().to(update_retention_policy).wrap(RequirePermission::new("security:admin")))
                    .route("/{id}", web::delete().to(delete_retention_policy).wrap(RequirePermission::new("security:admin"))),
            )
            // ── Compliance Masking Jobs CRUD ───────────────────────────────
            .route("/compliance/mask", web::post().to(trigger_masking_job).wrap(RequirePermission::new("security:admin")))
            .route("/compliance/mask/jobs", web::get().to(list_masking_jobs).wrap(RequirePermission::new("security:read")))
            .route("/compliance/mask/jobs/{id}", web::get().to(get_masking_job).wrap(RequirePermission::new("security:read")))
            .route("/compliance/mask/jobs/{id}", web::delete().to(delete_masking_job).wrap(RequirePermission::new("security:admin")))
            // ── Encryption Column Configs CRUD ─────────────────────────────
            .route("/encryption/columns", web::post().to(create_encryption_column).wrap(RequirePermission::new("security:admin")))
            .route("/encryption/configs", web::get().to(list_encryption_configs).wrap(RequirePermission::new("security:read")))
            .route("/encryption/configs/{id}", web::get().to(get_encryption_config).wrap(RequirePermission::new("security:read")))
            .route("/encryption/configs/{id}", web::patch().to(update_encryption_config).wrap(RequirePermission::new("security:admin")))
            .route("/encryption/configs/{id}", web::put().to(update_encryption_config).wrap(RequirePermission::new("security:admin")))
            .route("/encryption/configs/{id}", web::delete().to(delete_encryption_config).wrap(RequirePermission::new("security:admin")))
            // ── Vault Tokens CRUD ──────────────────────────────────────────
            .route("/vault/tokenize", web::post().to(create_vault_token).wrap(RequirePermission::new("security:write")))
            .route("/vault/tokens", web::get().to(list_vault_tokens).wrap(RequirePermission::new("security:read")))
            .route("/vault/tokens/{id}", web::get().to(get_vault_token).wrap(RequirePermission::new("security:read")))
            .route("/vault/tokens/{id}", web::delete().to(delete_vault_token).wrap(RequirePermission::new("security:admin")))
            // ── Identity Profiles CRUD ─────────────────────────────────────
            .route("/identity/resolve", web::post().to(resolve_identity_profile).wrap(RequirePermission::new("security:write")))
            .route("/identity/profiles", web::get().to(list_identity_profiles).wrap(RequirePermission::new("security:read")))
            .route("/identity/profiles/{id}", web::get().to(get_identity_profile).wrap(RequirePermission::new("security:read")))
            .route("/identity/profiles/{id}", web::patch().to(update_identity_profile).wrap(RequirePermission::new("security:admin")))
            .route("/identity/profiles/{id}", web::put().to(update_identity_profile).wrap(RequirePermission::new("security:admin")))
            .route("/identity/profiles/{id}", web::delete().to(delete_identity_profile).wrap(RequirePermission::new("security:admin")))
            // ── CDP Profiles CRUD ──────────────────────────────────────────
            .route("/cdp/resolve", web::post().to(resolve_cdp_profile).wrap(RequirePermission::new("security:write")))
            .route("/cdp/profiles", web::get().to(list_cdp_profiles).wrap(RequirePermission::new("security:read")))
            .route("/cdp/profiles/{id}", web::get().to(get_cdp_profile).wrap(RequirePermission::new("security:read")))
            .route("/cdp/profiles/{id}", web::delete().to(delete_cdp_profile).wrap(RequirePermission::new("security:admin")))
            // ── Residency Policies CRUD ────────────────────────────────────
            .service(
                web::scope("/residency/policies")
                    .route("", web::post().to(create_residency_policy).wrap(RequirePermission::new("security:admin")))
                    .route("", web::get().to(list_residency_policies).wrap(RequirePermission::new("security:read")))
                    .route("/{id}", web::get().to(get_residency_policy).wrap(RequirePermission::new("security:read")))
                    .route("/{id}", web::patch().to(update_residency_policy).wrap(RequirePermission::new("security:admin")))
                    .route("/{id}", web::put().to(update_residency_policy).wrap(RequirePermission::new("security:admin")))
                    .route("/{id}", web::delete().to(delete_residency_policy).wrap(RequirePermission::new("security:admin"))),
            ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};

    #[actix_web::test]
    async fn test_security_routes_registration() {
        let app = test::init_service(
            App::new().configure(configure)
        ).await;

        let req = test::TestRequest::get().uri("/security/compliance/retention").to_request();
        let resp = test::call_service(&app, req).await;
        // Verify endpoint route exists (not 404)
        assert!(resp.status().as_u16() != 404);
    }

    #[actix_web::test]
    async fn test_vault_routes_registration() {
        let app = test::init_service(
            App::new().configure(configure)
        ).await;

        let req = test::TestRequest::get().uri("/security/vault/tokens").to_request();
        let resp = test::call_service(&app, req).await;
        assert!(resp.status().as_u16() != 404);
    }
}
