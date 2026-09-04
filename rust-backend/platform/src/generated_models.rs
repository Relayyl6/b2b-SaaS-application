use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetTenantTracesRequest {
    pub tenant_id: String,
    pub min_duration_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetTenantTracesResponseTraceItem {
    pub trace_id: String,
    pub duration_ms: i32,
    pub endpoint: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetTenantTracesResponse {
    pub traces: Vec<OpsGetTenantTracesResponseTraceItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetSlowQueriesRequest {
    pub threshold_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetSlowQueriesResponseQuerieItem {
    pub query_hash: String,
    pub avg_ms: i32,
    pub calls: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetSlowQueriesResponse {
    pub queries: Vec<OpsGetSlowQueriesResponseQuerieItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetRateLimitPredictionsRequest {
    pub tenant_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetRateLimitPredictionsResponse {
    pub predicted_exhaustion_in_mins: i32,
    pub confidence_score: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetMigrationStatusRequest {
    pub version: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetMigrationStatusResponse {
    pub completed_tenants: i32,
    pub pending_tenants: i32,
    pub failed_tenants: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsTrackEventRequestTags {
    pub customer_group: String,
    pub gateway: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsTrackEventRequest {
    pub event_name: String,
    pub tags: OpsTrackEventRequestTags,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsTrackEventResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetLogsRequest {
    pub tenant_id: String,
    pub level: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetLogsResponseLogItem {
    pub timestamp: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetLogsResponse {
    pub logs: Vec<OpsGetLogsResponseLogItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetWebhookHealthRequest {
    pub endpoint_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetWebhookHealthResponse {
    pub health_score: f64,
    pub failure_probability: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetCacheStatusRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetCacheStatusResponse {
    pub eviction_rate_sec: i32,
    pub storm_detected: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPiiIncidentsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPiiIncidentsResponseIncidentItem {
    pub field: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPiiIncidentsResponse {
    pub incidents: Vec<OpsGetPiiIncidentsResponseIncidentItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsReplayDlqRequest {
    pub queue_name: String,
    pub message_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsReplayDlqResponse {
    pub replayed_count: i32,
    pub failed_count: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetMemoryHealthRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetMemoryHealthResponse {
    pub memory_usage_mb: i32,
    pub status: String,
    pub rejecting_new_requests: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetDbPoolStatsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetDbPoolStatsResponse {
    pub idle_connections: i32,
    pub in_use_connections: i32,
    pub wait_queue_length: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsAnalyzeGraphqlQueryRequest {
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsAnalyzeGraphqlQueryResponse {
    pub complexity_score: i32,
    pub allowed: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsTriggerRollbackRequest {
    pub service: String,
    pub reason: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsTriggerRollbackResponse {
    pub status: String,
    pub previous_version: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetReplicationLagRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetReplicationLagResponse {
    pub eu_west_1_lag_ms: i32,
    pub ap_south_1_lag_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetTieringPredictionRequest {
    pub tenant_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetTieringPredictionResponse {
    pub recommended_cold_migration_gb: i32,
    pub estimated_savings_usd: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPayloadAnomaliesRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPayloadAnomaliesResponseAnomalieItem {
    pub endpoint: String,
    pub typical_size_kb: i32,
    pub detected_size_kb: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetPayloadAnomaliesResponse {
    pub anomalies: Vec<OpsGetPayloadAnomaliesResponseAnomalieItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetRuntimeTasksRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetRuntimeTasksResponse {
    pub active_tasks: i32,
    pub blocked_tasks: i32,
    pub longest_blocked_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetQuarantinedWebhooksRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetQuarantinedWebhooksResponseEndpointItem {
    pub url: String,
    pub failed_attempts: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetQuarantinedWebhooksResponse {
    pub endpoints: Vec<OpsGetQuarantinedWebhooksResponseEndpointItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsSetDynamicLogLevelRequest {
    pub tenant_id: String,
    pub level: String,
    pub duration_mins: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsSetDynamicLogLevelResponse {
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetDbLocksRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetDbLocksResponse {
    pub blocking_pid: i32,
    pub blocked_pids: Vec<i32>,
    pub query: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetCircuitBreakerStatusRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetCircuitBreakerStatusResponse {
    pub service: String,
    pub state: String,
    pub trips_last_hour: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetJobHeatmapRequest {
    pub timeframe: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetJobHeatmapResponseBucketItem {
    pub time: String,
    pub avg_latency_ms: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetJobHeatmapResponse {
    pub buckets: Vec<OpsGetJobHeatmapResponseBucketItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetLocalityAuditRequest {
    pub tenant_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetLocalityAuditResponse {
    pub region: String,
    pub verified: bool,
    pub last_audit: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetEdgeColdStartsRequest {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct OpsGetEdgeColdStartsResponse {
    pub function_name: String,
    pub init_ms: i32,
    pub exec_ms: i32,
}

