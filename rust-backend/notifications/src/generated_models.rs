use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsRouteRequestPayload {
    pub invoice_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsRouteRequest {
    pub event_type: String,
    pub channels: Vec<String>,
    pub payload: NotificationsRouteRequestPayload,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsRouteResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsSmartSendRequest {
    pub recipient_id: String,
    pub template_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsSmartSendResponse {
    pub id: String,
    pub scheduled_for: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsDispatchRequest {
    pub idempotency_key: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsDispatchResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebsocketsBroadcastRequestPayload {
    pub sku: String,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebsocketsBroadcastRequest {
    pub topic: String,
    pub payload: WebsocketsBroadcastRequestPayload,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebsocketsBroadcastResponse {
    pub id: String,
    pub clients_reached: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetLimitsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetLimitsResponse {
    pub limit: i32,
    pub remaining: i32,
    pub reset_in_seconds: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsSendTransactionalRequest {
    pub to: String,
    pub subject: String,
    pub priority: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsSendTransactionalResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TemplatesRenderRequestContext {
    pub user_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TemplatesRenderRequest {
    pub template_id: String,
    pub context: TemplatesRenderRequestContext,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TemplatesRenderResponse {
    pub html: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsVerifyReputationRequest {
    pub email: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsVerifyReputationResponse {
    pub is_safe: bool,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsMarkReadRequest {
    pub region: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsMarkReadResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksVerifySignatureRequestPayload {
    pub order: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksVerifySignatureRequest {
    pub endpoint_id: String,
    pub payload: WebhooksVerifySignatureRequestPayload,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksVerifySignatureResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PushSendSilentRequest {
    pub device_token: String,
    pub sync_type: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PushSendSilentResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkflowsSubmitApprovalRequest {
    pub workflow_id: String,
    pub step_id: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WorkflowsSubmitApprovalResponse {
    pub next_step: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsTriggerRestockRequest {
    pub sku: String,
    pub quantity_added: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsTriggerRestockResponse {
    pub batches_scheduled: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VendorsSendSmsRequest {
    pub vendor_id: String,
    pub order_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VendorsSendSmsResponse {
    pub sms_sid: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsRequest {
    pub user_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsResponseLogItem {
    #[serde(rename = "type")]
    pub r#type: String,
    pub sent_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuditGetLogsResponse {
    pub logs: Vec<AuditGetLogsResponseLogItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsSendDigestableRequest {
    pub user_id: String,
    pub event: String,
    pub data: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsSendDigestableResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferencesUpdateRequest {
    pub invoice: Vec<String>,
    pub shipping: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferencesUpdateResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetInAppFeedRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetInAppFeedResponseDataItem {
    pub id: String,
    pub msg: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetInAppFeedResponse {
    pub data: Vec<NotificationsGetInAppFeedResponseDataItem>,
    pub next_cursor: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SequencesEnrollRequest {
    pub user_id: String,
    pub sequence_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SequencesEnrollResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsTriggerEscalationRequest {
    pub user_id: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsTriggerEscalationResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetTraceRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetTraceResponse {
    pub spans: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGenerateAttachmentLinkRequest {
    pub file_key: String,
    pub expires_in: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGenerateAttachmentLinkResponse {
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LocalizationTranslateRequest {
    pub key: String,
    pub locale: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct LocalizationTranslateResponse {
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsFireEmergencyRequest {
    pub message: String,
    pub bypass_dnd: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsFireEmergencyResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrganizationsBroadcastRequest {
    pub org_id: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrganizationsBroadcastResponse {
    pub status: String,
    pub estimated_reach: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegrationsSendSlackActionRequest {
    pub target: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegrationsSendSlackActionResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PushSubscribeWebRequestKeys {
    pub p256dh: String,
    pub auth: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PushSubscribeWebRequest {
    pub endpoint: String,
    pub keys: PushSubscribeWebRequestKeys,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PushSubscribeWebResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EventsIngestRequestData {
    pub tracking: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EventsIngestRequest {
    pub source: String,
    pub event_type: String,
    pub data: EventsIngestRequestData,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EventsIngestResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetAbTestStatsRequest {
    pub campaign_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetAbTestStatsResponseVariant_a {
    pub clicks: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetAbTestStatsResponseVariant_b {
    pub clicks: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetAbTestStatsResponse {
    pub variant_a: NotificationsGetAbTestStatsResponseVariant_a,
    pub variant_b: NotificationsGetAbTestStatsResponseVariant_b,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FirehoseSubscribeDeliveryStatusRequest {
    pub tenant_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsUpdateFallbackPrefsRequest {
    pub primary: String,
    pub fallback: String,
    pub timeout_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsUpdateFallbackPrefsResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksCreateSubscriptionRequest {
    pub target_url: String,
    pub events: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksCreateSubscriptionResponse {
    pub id: String,
    pub secret: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsListAnomaliesRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsListAnomaliesResponseDataItem {
    pub anomaly_id: String,
    pub metric: String,
    pub severity: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsListAnomaliesResponse {
    pub data: Vec<NotificationsListAnomaliesResponseDataItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TemplatesUpdateRequest {
    pub subject: String,
    pub body: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TemplatesUpdateResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsSendRequestAttachmentItem {
    pub filename: String,
    pub url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsSendRequest {
    pub to: String,
    pub template_id: String,
    pub attachments: Vec<EmailsSendRequestAttachmentItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmailsSendResponse {
    pub message_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DevicesRegisterRequest {
    pub device_token: String,
    pub platform: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DevicesRegisterResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SmsSendRequest {
    pub phone: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SmsSendResponse {
    pub provider_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantsUpdateLimitsRequest {
    pub email_per_second: i32,
    pub sms_per_second: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantsUpdateLimitsResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApprovalsRequestRequest {
    pub cart_id: String,
    pub manager_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ApprovalsRequestResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BroadcastsSendRequest {
    pub segment_id: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BroadcastsSendResponse {
    pub job_id: String,
    pub estimated_recipients: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SuppliersUpdateAlertConfigRequest {
    pub digest_frequency: String,
    pub events: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SuppliersUpdateAlertConfigResponse {
    pub status: String,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegrationsAddChatWebhookRequest {
    pub channel_id: String,
    pub webhook_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct IntegrationsAddChatWebhookResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlaGetBreachesResponseBreacheItem {
    pub order_id: String,
    pub hours_overdue: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SlaGetBreachesResponse {
    pub breaches: Vec<SlaGetBreachesResponseBreacheItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetOptimalChannelResponse {
    pub recommended_channel: String,
    pub confidence: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrdersUpdateStatusRequest {
    pub status: String,
    pub tracking_number: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OrdersUpdateStatusResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsSubscribeRestockRequest {
    pub sku: String,
    pub email: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AlertsSubscribeRestockResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RfqAddCommentRequest {
    pub text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RfqAddCommentResponse {
    pub id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsScheduleRequest {
    pub template_id: String,
    pub run_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsScheduleResponse {
    pub job_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UsersUpdateTimePreferencesRequest {
    pub timezone: String,
    pub quiet_hours_start: String,
    pub quiet_hours_end: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct UsersUpdateTimePreferencesResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetFailedResponseFailed_jobItem {
    pub id: String,
    pub attempts: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct NotificationsGetFailedResponse {
    pub failed_jobs: Vec<NotificationsGetFailedResponseFailed_jobItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TranslationsUploadRequest {
    pub locale: String,
    pub content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TranslationsUploadResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AuthGetDevicesRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantSetSmtpRequest {
    pub host: String,
    pub port: i32,
    pub user: String,
    pub pass: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct TenantSetSmtpResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksUpdateRedactionRulesRequest {
    pub redact_keys: Vec<String>,
    pub mask_char: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct WebhooksUpdateRedactionRulesResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferencesUnsubscribeRequest {
    pub email: String,
    pub category: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PreferencesUnsubscribeResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SiemSetupRequest {
    pub siem_endpoint: String,
    pub token: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SiemSetupResponse {
    pub status: String,
}

