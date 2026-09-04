use actix_web::{web, HttpResponse, Responder};
use crate::generated_models::*;

pub async fn security_initiate_pqc_session(_req: web::Json<SecurityInitiatePqcSessionRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityInitiatePqcSessionResponse = serde_json::from_str(r#"{"session_id":"84a7b3-uuid","status":"pqc_established"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_sri_hash(_req: web::Json<SecurityGetSriHashRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetSriHashResponse = serde_json::from_str(r#"{"id":"e98fb1-uuid","hash_value":"sha384-oqVuAfXRKap7fdgcCY5uykM6+R9GqQ8K/uxy9rx7HNQlGYl1kPzQho1wx4JwY8wC","status":"active"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_add_cors_origin(_req: web::Json<SecurityAddCorsOriginRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAddCorsOriginResponse = serde_json::from_str(r#"{"id":"c1a2b3-uuid","status":"configured"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_update_hsts_policy(_req: web::Json<SecurityUpdateHstsPolicyRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityUpdateHstsPolicyResponse = serde_json::from_str(r#"{"id":"7b8c9d-uuid","status":"enforced"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_add_egress_domain(_req: web::Json<SecurityAddEgressDomainRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAddEgressDomainResponse = serde_json::from_str(r#"{"id":"e2f4a1-uuid","status":"approved"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_resolve_export_anomaly(_req: web::Json<SecurityResolveExportAnomalyRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityResolveExportAnomalyResponse = serde_json::from_str(r#"{"id":"a1b2c3-uuid","status":"resolved"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_verify_audit_log(_req: web::Json<SecurityVerifyAuditLogRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityVerifyAuditLogResponse = serde_json::from_str(r#"{"is_valid":true,"status":"verified"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_update_iam_boundary(_req: web::Json<SecurityUpdateIamBoundaryRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityUpdateIamBoundaryResponse = serde_json::from_str(r#"{"id":"a9b8c7-uuid","status":"attached"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_generate_presigned_url(_req: web::Json<SecurityGeneratePresignedUrlRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGeneratePresignedUrlResponse = serde_json::from_str(r#"{"url":"https://s3.../Q-10294.pdf?X-Amz-Signature=...","expires_at":"2024-05-20T10:05:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_add_pii_masking_rule(_req: web::Json<SecurityAddPiiMaskingRuleRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAddPiiMaskingRuleResponse = serde_json::from_str(r#"{"id":"f5e4d3-uuid","status":"active"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_verify_enclave_attestation(_req: web::Json<SecurityVerifyEnclaveAttestationRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityVerifyEnclaveAttestationResponse = serde_json::from_str(r#"{"id":"b7c6d5-uuid","pcr_measurements":["01a...","02b..."],"verified":true}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_log_crypto_metric(_req: web::Json<SecurityLogCryptoMetricRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityLogCryptoMetricResponse = serde_json::from_str(r#"{"id":"c1d2e3-uuid","status":"logged"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_generate_ws_ticket(_req: web::Json<SecurityGenerateWsTicketRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGenerateWsTicketResponse = serde_json::from_str(r#"{"nonce":"ws_tkt_a1b2c3","expires_at":"2024-05-20T10:05:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_add_mtls_pin(_req: web::Json<SecurityAddMtlsPinRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAddMtlsPinResponse = serde_json::from_str(r#"{"id":"f1e2d3-uuid","status":"pinned"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_compliance_status(_req: web::Json<SecurityGetComplianceStatusRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetComplianceStatusResponse = serde_json::from_str(r#"{"controls":[{"control_id":"CC6.1","status":"passing","last_checked":"2024-05-20T10:00:00Z"}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_tag_data_classification(_req: web::Json<SecurityTagDataClassificationRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityTagDataClassificationResponse = serde_json::from_str(r#"{"id":"e9f8g7-uuid","status":"classified"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_assess_vendor_risk(_req: web::Json<SecurityAssessVendorRiskRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAssessVendorRiskResponse = serde_json::from_str(r#"{"id":"v1r2s3-uuid","risk_score":92.5,"status":"assessed"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_tenant_score(_req: web::Json<SecurityGetTenantScoreRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetTenantScoreResponse = serde_json::from_str(r#"{"score_value":85,"vulnerability_count":3,"recommendations":["Enable MFA for user_492"]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_revoke_employee_access(_req: web::Json<SecurityRevokeEmployeeAccessRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityRevokeEmployeeAccessResponse = serde_json::from_str(r#"{"id":"r1e2v3-uuid","systems_cleared":14,"status":"revoked"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_rotate_service_account(_req: web::Json<SecurityRotateServiceAccountRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityRotateServiceAccountResponse = serde_json::from_str(r#"{"new_client_secret":"sk_live_...","expires_at":"2024-11-20T10:00:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_db_audit_logs(_req: web::Json<SecurityGetDbAuditLogsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetDbAuditLogsResponse = serde_json::from_str(r#"{"events":[{"statement":"SELECT *","user":"admin_db","time":"..."}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_verification_report(_req: web::Json<SecurityGetVerificationReportRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetVerificationReportResponse = serde_json::from_str(r#"{"status":"success","proof_coverage":"100%","last_run":"2024-05-20T12:00:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_acknowledge_ebpf_alert(_req: web::Json<SecurityAcknowledgeEbpfAlertRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityAcknowledgeEbpfAlertResponse = serde_json::from_str(r#"{"id":"e9b8f7-uuid","status":"acknowledged"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_submit_key_share(_req: web::Json<SecuritySubmitKeyShareRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecuritySubmitKeyShareResponse = serde_json::from_str(r#"{"status":"accepted","shares_remaining":2}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_request_mpc_signature(_req: web::Json<SecurityRequestMpcSignatureRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityRequestMpcSignatureResponse = serde_json::from_str(r#"{"signature":"3045022100d8...","participating_nodes":["node-A","node-C","node-D"]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_dashboard_metrics(_req: web::Json<SecurityGetDashboardMetricsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetDashboardMetricsResponse = serde_json::from_str(r#"{"waf_blocks_24h":1502,"failed_logins":45,"active_threat_level":"LOW"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn features_is_enabled(_req: web::Json<FeaturesIsEnabledRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: FeaturesIsEnabledResponse = serde_json::from_str(r#"{"tenant_id":"uuid","features":{"advanced_reporting":true,"beta_checkout":false}}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_create(_req: web::Json<TenantCreateRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantCreateResponse = serde_json::from_str(r#"{"id":"e6a2c262-b134-4f04-9844-30d8d0cf3b12","region":"eu-central-1","status":"provisioning"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn accounts_create_branch(_req: web::Json<AccountsCreateBranchRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: AccountsCreateBranchResponse = serde_json::from_str(r#"{"id":"19a8232f-923f-4e2b-a132-2391290321a","status":"created"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn roles_get_optimization_insights(_req: web::Json<RolesGetOptimizationInsightsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: RolesGetOptimizationInsightsResponse = serde_json::from_str(r#"{"recommendations":[{"user_id":"uuid","current_role":"Admin","suggested_role":"Editor","reason":"User has not accessed billing or configuration modules in 90 days."}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn sso_configure(_req: web::Json<SsoConfigureRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SsoConfigureResponse = serde_json::from_str(r#"{"id":"uuid","status":"configured"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_update_rate_limits(_req: web::Json<TenantUpdateRateLimitsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantUpdateRateLimitsResponse = serde_json::from_str(r#"{"status":"updated","enforced_from":"2023-10-01T00:00:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_initiate_migration(_req: web::Json<TenantInitiateMigrationRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantInitiateMigrationResponse = serde_json::from_str(r#"{"migration_id":"uuid","status":"in_progress"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_create_clone(_req: web::Json<TenantCreateCloneRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantCreateCloneResponse = serde_json::from_str(r#"{"clone_tenant_id":"uuid","expires_at":"2023-10-02T00:00:00Z"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn api_keys_create(_req: web::Json<ApiKeysCreateRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: ApiKeysCreateResponse = serde_json::from_str(r#"{"key_id":"uuid","token":"sk_live_...","scopes":["orders:read","shipments:write"]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn delegation_assign_admin(_req: web::Json<DelegationAssignAdminRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: DelegationAssignAdminResponse = serde_json::from_str(r#"{"id":"uuid","status":"delegated"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn auth_evaluate_risk(_req: web::Json<AuthEvaluateRiskRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: AuthEvaluateRiskResponse = serde_json::from_str(r#"{"require_mfa":true,"risk_score":85.5,"reason":"New IP location and anomalous time of day."}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_configure_byok(_req: web::Json<TenantConfigureByokRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantConfigureByokResponse = serde_json::from_str(r#"{"status":"key_linked","encryption_enabled":true}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn audit_get_logs(_req: web::Json<AuditGetLogsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: AuditGetLogsResponse = serde_json::from_str(r#"{"logs":[{"action":"delete_user","actor_id":"uuid","hash":"a1b2c3d4..."}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn auth_initiate_password_reset(_req: web::Json<AuthInitiatePasswordResetRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: AuthInitiatePasswordResetResponse = serde_json::from_str(r#"{}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_get_quotas(_req: web::Json<TenantGetQuotasRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantGetQuotasResponse = serde_json::from_str(r#"{"storage_bytes_used":104857600,"storage_bytes_limit":5368709120,"products_count":45000,"products_limit":50000}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn data_sharing_create(_req: web::Json<DataSharingCreateRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: DataSharingCreateResponse = serde_json::from_str(r#"{"share_id":"uuid","status":"active"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn sso_create_jit_mapping(_req: web::Json<SsoCreateJitMappingRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SsoCreateJitMappingResponse = serde_json::from_str(r#"{}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_set_jwt_config(_req: web::Json<TenantSetJwtConfigRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantSetJwtConfigResponse = serde_json::from_str(r#"{"status":"updated"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn security_get_lockout_events(_req: web::Json<SecurityGetLockoutEventsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: SecurityGetLockoutEventsResponse = serde_json::from_str(r#"{"events":[{"user_id":"uuid","action":"account_locked","reason":"Velocity algorithm detected impossible travel between US and China in 5 minutes."}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_update_ip_allowlist(_req: web::Json<TenantUpdateIpAllowlistRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantUpdateIpAllowlistResponse = serde_json::from_str(r#"{"status":"active"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn tenant_revoke_all_sessions(_req: web::Json<TenantRevokeAllSessionsRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: TenantRevokeAllSessionsResponse = serde_json::from_str(r#"{"sessions_terminated":1450,"status":"revoked"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn auth_switch_context(_req: web::Json<AuthSwitchContextRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: AuthSwitchContextResponse = serde_json::from_str(r#"{"token":"eyJhbG...","active_brand":"Brand B"}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn workflows_evaluate_order(_req: web::Json<WorkflowsEvaluateOrderRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: WorkflowsEvaluateOrderResponse = serde_json::from_str(r#"{"status":"requires_approval","approver_roles":["regional_manager"]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn platform_get_threat_intel(_req: web::Json<PlatformGetThreatIntelRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: PlatformGetThreatIntelResponse = serde_json::from_str(r#"{"threats":[{"ip":"198.51.100.2","pattern":"Sequential brute force across 45 tenants","action_taken":"ip_banned_globally"}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn m2m_assume_role(_req: web::Json<M2mAssumeRoleRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: M2mAssumeRoleResponse = serde_json::from_str(r#"{"access_token":"eyJhb...","expires_in":300}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub async fn webhooks_get_failures(_req: web::Json<WebhooksGetFailuresRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: WebhooksGetFailuresResponse = serde_json::from_str(r#"{"failures":[{"webhook_id":"uuid","event":"order.created","endpoint":"https://erp.tenant.com/hook","retry_count":4,"next_retry_at":"2023-10-01T12:00:00Z"}]}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.route("/api/v1/security/pqc-negotiation", web::post().to(security_initiate_pqc_session));
    cfg.route("/api/v1/security/sri-hashes", web::post().to(security_get_sri_hash));
    cfg.route("/api/v1/security/cors-origins", web::post().to(security_add_cors_origin));
    cfg.route("/api/v1/security/hsts-policies", web::post().to(security_update_hsts_policy));
    cfg.route("/api/v1/security/egress-allowlist", web::post().to(security_add_egress_domain));
    cfg.route("/api/v1/security/export-anomalies/resolve", web::post().to(security_resolve_export_anomaly));
    cfg.route("/api/v1/security/audit-ledger/verify", web::post().to(security_verify_audit_log));
    cfg.route("/api/v1/security/iam-boundaries", web::post().to(security_update_iam_boundary));
    cfg.route("/api/v1/security/presigned-urls", web::post().to(security_generate_presigned_url));
    cfg.route("/api/v1/security/pii-masking-rules", web::post().to(security_add_pii_masking_rule));
    cfg.route("/api/v1/security/enclave-attestation", web::post().to(security_verify_enclave_attestation));
    cfg.route("/api/v1/security/crypto-metrics", web::post().to(security_log_crypto_metric));
    cfg.route("/api/v1/security/ws-tickets", web::post().to(security_generate_ws_ticket));
    cfg.route("/api/v1/security/mtls-pins", web::post().to(security_add_mtls_pin));
    cfg.route("/api/v1/security/compliance-status", web::get().to(security_get_compliance_status));
    cfg.route("/api/v1/security/data-classification", web::post().to(security_tag_data_classification));
    cfg.route("/api/v1/security/vendor-risk", web::post().to(security_assess_vendor_risk));
    cfg.route("/api/v1/security/tenant-score", web::get().to(security_get_tenant_score));
    cfg.route("/api/v1/security/access-revocation", web::post().to(security_revoke_employee_access));
    cfg.route("/api/v1/security/service-accounts/rotate", web::post().to(security_rotate_service_account));
    cfg.route("/api/v1/security/db-audit-logs", web::get().to(security_get_db_audit_logs));
    cfg.route("/api/v1/security/formal-verification", web::get().to(security_get_verification_report));
    cfg.route("/api/v1/security/ebpf-alerts/acknowledge", web::post().to(security_acknowledge_ebpf_alert));
    cfg.route("/api/v1/security/key-ceremony/submit-share", web::post().to(security_submit_key_share));
    cfg.route("/api/v1/security/mpc-sign", web::post().to(security_request_mpc_signature));
    cfg.route("/api/v1/security/dashboard/metrics", web::get().to(security_get_dashboard_metrics));
    cfg.route("/api/v1/tenants/features", web::get().to(features_is_enabled));
    cfg.route("/api/v1/tenants", web::post().to(tenant_create));
    cfg.route("/api/v1/accounts", web::post().to(accounts_create_branch));
    cfg.route("/api/v1/roles/insights", web::get().to(roles_get_optimization_insights));
    cfg.route("/api/v1/auth/sso/configure", web::post().to(sso_configure));
    cfg.route("/api/v1/tenant/rate-limits", web::put().to(tenant_update_rate_limits));
    cfg.route("/api/v1/tenant/migrate", web::post().to(tenant_initiate_migration));
    cfg.route("/api/v1/tenant/clone", web::post().to(tenant_create_clone));
    cfg.route("/api/v1/api-keys", web::post().to(api_keys_create));
    cfg.route("/api/v1/delegations", web::post().to(delegation_assign_admin));
    cfg.route("/api/v1/auth/evaluate-mfa", web::post().to(auth_evaluate_risk));
    cfg.route("/api/v1/tenant/encryption-keys", web::post().to(tenant_configure_byok));
    cfg.route("/api/v1/audit-logs", web::get().to(audit_get_logs));
    cfg.route("/api/v1/auth/password-reset/initiate", web::post().to(auth_initiate_password_reset));
    cfg.route("/api/v1/tenant/quotas", web::get().to(tenant_get_quotas));
    cfg.route("/api/v1/data-shares", web::post().to(data_sharing_create));
    cfg.route("/api/v1/sso/callback", web::post().to(sso_create_jit_mapping));
    cfg.route("/api/v1/tenant/jwt-config", web::post().to(tenant_set_jwt_config));
    cfg.route("/api/v1/auth/security-events", web::get().to(security_get_lockout_events));
    cfg.route("/api/v1/tenant/ip-allowlist", web::put().to(tenant_update_ip_allowlist));
    cfg.route("/api/v1/tenant/revoke-all-sessions", web::post().to(tenant_revoke_all_sessions));
    cfg.route("/api/v1/auth/switch-context", web::post().to(auth_switch_context));
    cfg.route("/api/v1/workflows/evaluate", web::post().to(workflows_evaluate_order));
    cfg.route("/api/v1/platform/threat-intel", web::get().to(platform_get_threat_intel));
    cfg.route("/api/v1/auth/m2m/token", web::post().to(m2m_assume_role));
    cfg.route("/api/v1/webhooks/failures", web::get().to(webhooks_get_failures));
}
