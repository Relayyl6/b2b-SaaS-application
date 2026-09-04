use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityInitiatePqcSessionRequest {
    pub client_kem: String,
    pub client_sig: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityInitiatePqcSessionResponse {
    pub session_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetSriHashRequest {
    pub asset_path: String,
    pub version: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetSriHashResponse {
    pub id: String,
    pub hash_value: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddCorsOriginRequest {
    pub origin_url: String,
    pub is_active: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddCorsOriginResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityUpdateHstsPolicyRequest {
    pub max_age: i32,
    pub include_subdomains: bool,
    pub preload: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityUpdateHstsPolicyResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddEgressDomainRequest {
    pub domain_name: String,
    pub justification: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddEgressDomainResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityResolveExportAnomalyRequest {
    pub event_id: String,
    pub resolution: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityResolveExportAnomalyResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityVerifyAuditLogRequest {
    pub leaf_hash: String,
    pub proof_chain: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityVerifyAuditLogResponse {
    pub is_valid: bool,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityUpdateIamBoundaryRequest {
    pub aws_role_arn: String,
    pub policy_document: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityUpdateIamBoundaryResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGeneratePresignedUrlRequest {
    pub object_key: String,
    pub ttl_seconds: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGeneratePresignedUrlResponse {
    pub url: String,
    pub expires_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddPiiMaskingRuleRequest {
    pub regex_pattern: String,
    pub entity_type: String,
    pub mask_char: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddPiiMaskingRuleResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityVerifyEnclaveAttestationRequest {
    pub nonce: String,
    pub enclave_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityVerifyEnclaveAttestationResponse {
    pub id: String,
    pub pcr_measurements: Vec<String>,
    pub verified: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityLogCryptoMetricRequest {
    pub operation_type: String,
    pub execution_time_ns: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityLogCryptoMetricResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGenerateWsTicketRequest {
    pub origin: String,
    pub client_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGenerateWsTicketResponse {
    pub nonce: String,
    pub expires_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddMtlsPinRequest {
    pub service_name: String,
    pub cert_fingerprint: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAddMtlsPinResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetComplianceStatusRequest {
    pub framework: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetComplianceStatusResponseControlItem {
    pub control_id: String,
    pub status: String,
    pub last_checked: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetComplianceStatusResponse {
    pub controls: Vec<SecurityGetComplianceStatusResponseControlItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityTagDataClassificationRequest {
    pub table_name: String,
    pub column_name: String,
    pub classification_level: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityTagDataClassificationResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAssessVendorRiskRequest {
    pub vendor_name: String,
    pub soc2_report_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAssessVendorRiskResponse {
    pub id: String,
    pub risk_score: f64,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetTenantScoreRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetTenantScoreResponse {
    pub score_value: i32,
    pub vulnerability_count: i32,
    pub recommendations: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRevokeEmployeeAccessRequest {
    pub employee_id: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRevokeEmployeeAccessResponse {
    pub id: String,
    pub systems_cleared: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRotateServiceAccountRequest {
    pub client_id: String,
    pub overlap_duration_hours: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRotateServiceAccountResponse {
    pub new_client_secret: String,
    pub expires_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetDbAuditLogsRequest {
    pub start_time: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetDbAuditLogsResponseEventItem {
    pub statement: String,
    pub user: String,
    pub time: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetDbAuditLogsResponse {
    pub events: Vec<SecurityGetDbAuditLogsResponseEventItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetVerificationReportRequest {
    pub target: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetVerificationReportResponse {
    pub status: String,
    pub proof_coverage: String,
    pub last_run: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAcknowledgeEbpfAlertRequest {
    pub alert_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityAcknowledgeEbpfAlertResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecuritySubmitKeyShareRequest {
    pub ceremony_id: String,
    pub participant_id: String,
    pub key_share_hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecuritySubmitKeyShareResponse {
    pub status: String,
    pub shares_remaining: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRequestMpcSignatureRequest {
    pub message_hash: String,
    pub key_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityRequestMpcSignatureResponse {
    pub signature: String,
    pub participating_nodes: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetDashboardMetricsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetDashboardMetricsResponse {
    pub waf_blocks_24h: i32,
    pub failed_logins: i32,
    pub active_threat_level: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeaturesIsEnabledRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeaturesIsEnabledResponseFeatures {
    pub advanced_reporting: bool,
    pub beta_checkout: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FeaturesIsEnabledResponse {
    pub tenant_id: String,
    pub features: FeaturesIsEnabledResponseFeatures,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantCreateRequest {
    pub name: String,
    pub region: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantCreateResponse {
    pub id: String,
    pub region: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountsCreateBranchRequest {
    pub name: String,
    pub parent_account_id: String,
    pub credit_limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AccountsCreateBranchResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RolesGetOptimizationInsightsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RolesGetOptimizationInsightsResponseRecommendationItem {
    pub user_id: String,
    pub current_role: String,
    pub suggested_role: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RolesGetOptimizationInsightsResponse {
    pub recommendations: Vec<RolesGetOptimizationInsightsResponseRecommendationItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SsoConfigureRequest {
    pub provider: String,
    pub client_id: String,
    pub metadata_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SsoConfigureResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantUpdateRateLimitsRequest {
    pub requests_per_second: i32,
    pub burst_size: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantUpdateRateLimitsResponse {
    pub status: String,
    pub enforced_from: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantInitiateMigrationRequest {
    pub target_cluster: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantInitiateMigrationResponse {
    pub migration_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantCreateCloneRequest {
    pub ttl_hours: i32,
    pub anonymize_pii: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantCreateCloneResponse {
    pub clone_tenant_id: String,
    pub expires_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiKeysCreateRequest {
    pub name: String,
    pub scopes: Vec<String>,
    pub ip_restrictions: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApiKeysCreateResponse {
    pub key_id: String,
    pub token: String,
    pub scopes: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DelegationAssignAdminRequest {
    pub target_account_id: String,
    pub admin_user_id: String,
    pub permissions: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DelegationAssignAdminResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthEvaluateRiskRequest {
    pub user_id: String,
    pub ip_address: String,
    pub device_fingerprint: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthEvaluateRiskResponse {
    pub require_mfa: bool,
    pub risk_score: f64,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantConfigureByokRequest {
    pub kms_arn: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantConfigureByokResponse {
    pub status: String,
    pub encryption_enabled: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsRequest {
    pub start_date: String,
    pub end_date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsResponseLogItem {
    pub action: String,
    pub actor_id: String,
    pub hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsResponse {
    pub logs: Vec<AuditGetLogsResponseLogItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthInitiatePasswordResetRequest {
    pub email: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantGetQuotasRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantGetQuotasResponse {
    pub storage_bytes_used: i32,
    pub storage_bytes_limit: i32,
    pub products_count: i32,
    pub products_limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DataSharingCreateRequest {
    pub target_tenant_id: String,
    pub resource: String,
    pub permission: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DataSharingCreateResponse {
    pub share_id: String,
    pub status: String,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantSetJwtConfigRequestCustom_claims {
    pub erp_id: String,
    pub cost_center: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantSetJwtConfigRequest {
    pub custom_claims: TenantSetJwtConfigRequestCustom_claims,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantSetJwtConfigResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetLockoutEventsResponseEventItem {
    pub user_id: String,
    pub action: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SecurityGetLockoutEventsResponse {
    pub events: Vec<SecurityGetLockoutEventsResponseEventItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantUpdateIpAllowlistRequest {
    pub cidrs: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantUpdateIpAllowlistResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantRevokeAllSessionsRequest {
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantRevokeAllSessionsResponse {
    pub sessions_terminated: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthSwitchContextRequest {
    pub target_tenant_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthSwitchContextResponse {
    pub token: String,
    pub active_brand: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkflowsEvaluateOrderRequest {
    pub order_total: i32,
    pub user_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkflowsEvaluateOrderResponse {
    pub status: String,
    pub approver_roles: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlatformGetThreatIntelResponseThreatItem {
    pub ip: String,
    pub pattern: String,
    pub action_taken: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlatformGetThreatIntelResponse {
    pub threats: Vec<PlatformGetThreatIntelResponseThreatItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2mAssumeRoleRequest {
    pub service_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct M2mAssumeRoleResponse {
    pub access_token: String,
    pub expires_in: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksGetFailuresResponseFailureItem {
    pub webhook_id: String,
    pub event: String,
    pub endpoint: String,
    pub retry_count: i32,
    pub next_retry_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksGetFailuresResponse {
    pub failures: Vec<WebhooksGetFailuresResponseFailureItem>,
}

