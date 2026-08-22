-- Auto-generated foundation from 800+ feature architecture blueprints

CREATE TABLE IF NOT EXISTS api_usage_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    api_key_id UUID NOT NULL,
    endpoint VARCHAR(255) NOT NULL,
    method VARCHAR(10) NOT NULL,
    latency_ms INT NOT NULL,
    status_code INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS explorer_history ( id UUID PRIMARY KEY DEFAULT gen_random_uuid(), request_payload JSONB NOT NULL, response_payload JSONB, executed_at TIMESTAMPTZ NOT NULL DEFAULT NOW() );

CREATE TABLE IF NOT EXISTS api_versions ( version_id VARCHAR(20) PRIMARY KEY, status VARCHAR(20) NOT NULL, sunset_date TIMESTAMPTZ );

CREATE TABLE IF NOT EXISTS core_resources ( id UUID PRIMARY KEY, is_livemode BOOLEAN NOT NULL DEFAULT true, data JSONB NOT NULL );

CREATE TABLE IF NOT EXISTS webhook_deliveries ( id UUID PRIMARY KEY, event_type VARCHAR(100), response_status INT );

CREATE TABLE IF NOT EXISTS cli_sessions ( id UUID PRIMARY KEY, session_token VARCHAR(255) UNIQUE NOT NULL );

CREATE TABLE IF NOT EXISTS spec_releases ( version VARCHAR(50) PRIMARY KEY, spec_hash VARCHAR(255) NOT NULL );

CREATE TABLE IF NOT EXISTS sdk_releases ( id UUID PRIMARY KEY, language VARCHAR(50), version VARCHAR(50) );

CREATE TYPE order_status AS ENUM ('pending', 'fulfilled');

CREATE TABLE IF NOT EXISTS changelog_entries ( id UUID PRIMARY KEY, change_type VARCHAR(20), content TEXT );

CREATE TABLE IF NOT EXISTS api_keys ( id UUID PRIMARY KEY, key_hash VARCHAR(255) NOT NULL, scopes TEXT[] );

CREATE TABLE IF NOT EXISTS api_request_logs ( request_id UUID PRIMARY KEY ) ENGINE = MergeTree();

CREATE TABLE IF NOT EXISTS rate_limit_tiers ( id UUID PRIMARY KEY, req_per_second INT );

CREATE TABLE IF NOT EXISTS error_code_registry ( code VARCHAR(100) PRIMARY KEY );

CREATE TABLE IF NOT EXISTS idempotency_keys ( key_val VARCHAR(255) PRIMARY KEY );

CREATE INDEX IF NOT EXISTS idx_customers_id_created ON customers (created_at DESC, id DESC);

CREATE TABLE IF NOT EXISTS ws_connections ( connection_id UUID PRIMARY KEY );

CREATE TABLE IF NOT EXISTS system_incidents ( id UUID PRIMARY KEY, status VARCHAR(20) );

CREATE TABLE IF NOT EXISTS sla_reports ( id UUID PRIMARY KEY, p99_latency INT );

CREATE TABLE IF NOT EXISTS sdk_migrations ( from_version VARCHAR(20), mapping_json JSONB );

CREATE TABLE IF NOT EXISTS developer_onboarding ( id UUID PRIMARY KEY, step VARCHAR(50) );

CREATE TABLE IF NOT EXISTS tunnels ( id UUID, domain VARCHAR );

CREATE TABLE IF NOT EXISTS load_tests ( id UUID, results JSONB );

CREATE TABLE IF NOT EXISTS community_posts ( id UUID, error_id VARCHAR, thread_url TEXT );

CREATE TABLE IF NOT EXISTS webhook_endpoints (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    url TEXT NOT NULL,
    secret_key VARCHAR(255) NOT NULL,
    events TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON webhook_endpoints (tenant_id);

CREATE TABLE IF NOT EXISTS idempotency_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    key_hash VARCHAR(64) NOT NULL,
    response_body JSONB,
    status VARCHAR(50) NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL
  );
  CREATE UNIQUE INDEX ON idempotency_keys (tenant_id, key_hash);

CREATE TABLE IF NOT EXISTS wasm_extensions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    trigger_event VARCHAR(100) NOT NULL,
    wasm_binary BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON wasm_extensions (tenant_id, trigger_event);

CREATE TABLE IF NOT EXISTS api_error_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    endpoint VARCHAR(255) NOT NULL,
    error_code VARCHAR(100) NOT NULL,
    payload JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON api_error_logs (tenant_id, error_code);

CREATE TABLE IF NOT EXISTS batch_operations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    total_requests INT NOT NULL,
    successful_requests INT DEFAULT 0,
    failed_requests INT DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON batch_operations (tenant_id);

-- ClickHouse DB
  CREATE TABLE IF NOT EXISTS api_requests (
    tenant_id UUID,
    endpoint String,
    method String,
    status_code UInt16,
    latency_ms UInt32,
    timestamp DateTime
  ) ENGINE = MergeTree()
  ORDER BY (tenant_id, timestamp);

CREATE TABLE IF NOT EXISTS sdk_releases (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    version VARCHAR(50) NOT NULL,
    language VARCHAR(50) NOT NULL,
    openapi_hash VARCHAR(64) NOT NULL,
    released_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS sandboxes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    parent_tenant_id UUID REFERENCES tenants(id),
    scenario VARCHAR(100) NOT NULL,
    status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS api_routes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    path_pattern VARCHAR(255) NOT NULL,
    target_service VARCHAR(100) NOT NULL,
    weight INT DEFAULT 100,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS api_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    key_prefix VARCHAR(10) NOT NULL,
    key_hash VARCHAR(255) NOT NULL,
    scopes TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON api_keys (key_prefix);

CREATE TABLE IF NOT EXISTS migration_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID,
    ddl_statement TEXT NOT NULL,
    execution_time_ms INT NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS sse_clients (
    client_id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    channels TEXT[] NOT NULL,
    connected_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS security_anomalies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    ip_address INET NOT NULL,
    risk_score FLOAT NOT NULL,
    details JSONB NOT NULL,
    detected_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON security_anomalies (tenant_id, risk_score);

-- Stored in Jaeger / ClickHouse (abstracted for API)
  CREATE TABLE IF NOT EXISTS traces (
    trace_id VARCHAR(32) NOT NULL,
    span_id VARCHAR(16) NOT NULL,
    parent_span_id VARCHAR(16),
    operation_name VARCHAR(100),
    start_time TIMESTAMPTZ,
    duration_ms INT
  );

CREATE TABLE IF NOT EXISTS audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    actor VARCHAR(255) NOT NULL,
    action VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    previous_hash VARCHAR(64) NOT NULL,
    current_hash VARCHAR(64) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON audit_logs (tenant_id, current_hash);

CREATE TABLE IF NOT EXISTS payload_stats (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    endpoint VARCHAR(255) NOT NULL,
    avg_uncompressed_bytes INT,
    avg_compressed_bytes INT,
    compression_ratio FLOAT
  );

CREATE TABLE IF NOT EXISTS api_versions (
    version VARCHAR(20) PRIMARY KEY,
    status VARCHAR(20) NOT NULL,
    sunset_date TIMESTAMPTZ,
    replacement_version VARCHAR(20)
  );

CREATE TABLE IF NOT EXISTS api_mocks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    path VARCHAR(255) NOT NULL,
    method VARCHAR(10) NOT NULL,
    response_status INT NOT NULL,
    response_body JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS tenant_regions (
    tenant_id UUID PRIMARY KEY,
    primary_region VARCHAR(50) NOT NULL,
    data_residency_enforced BOOLEAN DEFAULT true
  );

CREATE TABLE IF NOT EXISTS schema_changes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    commit_hash VARCHAR(40) NOT NULL,
    is_breaking BOOLEAN NOT NULL,
    change_log JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS graphql_limits (
    tenant_id UUID PRIMARY KEY,
    max_depth INT DEFAULT 5,
    max_complexity INT DEFAULT 1000
  );

CREATE TABLE IF NOT EXISTS custom_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    source VARCHAR(100) NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    ingested_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS query_profiles (
    request_id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    total_time_ms FLOAT NOT NULL,
    db_time_ms FLOAT NOT NULL,
    flamegraph_s3_url TEXT
  );

CREATE TABLE IF NOT EXISTS dev_tunnels (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    tunnel_id VARCHAR(50) UNIQUE NOT NULL,
    active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS api_documentation (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    version VARCHAR(20) NOT NULL,
    openapi_spec JSONB NOT NULL,
    html_content TEXT NOT NULL,
    published_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS karmada_federations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    target_clouds JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON karmada_federations (tenant_id);

CREATE TABLE IF NOT EXISTS ipv6_routes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    device_subnet CIDR NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON ipv6_routes (tenant_id);

CREATE TABLE IF NOT EXISTS spot_arbitrage_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    max_bid_price NUMERIC(10,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON spot_arbitrage_configs (tenant_id);

CREATE TABLE IF NOT EXISTS crdt_documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    state BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON crdt_documents (tenant_id);

CREATE TABLE IF NOT EXISTS ebpf_loadbalancers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    vip INET NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON ebpf_loadbalancers (tenant_id);

CREATE TABLE IF NOT EXISTS chaos_experiments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    fault_type VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON chaos_experiments (tenant_id);

CREATE TABLE IF NOT EXISTS slo_targets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    service_name VARCHAR(255) NOT NULL,
    target_slo NUMERIC(5,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON slo_targets (tenant_id);

CREATE TABLE IF NOT EXISTS telemetry_spans (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    trace_id VARCHAR(64) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON telemetry_spans (trace_id);

CREATE TABLE IF NOT EXISTS workload_identities (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    spiffe_id VARCHAR(255) NOT NULL,
    issued_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON workload_identities (spiffe_id);

CREATE TABLE IF NOT EXISTS gitops_syncs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    commit_sha VARCHAR(40) NOT NULL,
    drift_detected BOOLEAN NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

-- ClickHouse Syntax
  CREATE TABLE IF NOT EXISTS logs (
    timestamp DateTime64,
    tenant_id UUID,
    level String,
    message String
  ) ENGINE = MergeTree() ORDER BY (tenant_id, timestamp);

CREATE TABLE IF NOT EXISTS rate_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    base_rpm INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS canary_rollouts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name VARCHAR(100) NOT NULL,
    current_weight INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ephemeral_envs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pr_number INTEGER NOT NULL,
    namespace VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS redis_sync_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    key_name VARCHAR(255) NOT NULL,
    region VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS dlq_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    topic VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS cloud_costs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service VARCHAR(100) NOT NULL,
    amount NUMERIC(10,2) NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS scaling_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service VARCHAR(100) NOT NULL,
    predicted_load INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS pool_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    active_count INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS edge_functions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    wasm_payload BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS mesh_policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source VARCHAR(100) NOT NULL,
    destination VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS migrations_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    version VARCHAR(50) NOT NULL,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS storage_qos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    iops_limit INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS network_policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    pod_label VARCHAR(100) NOT NULL,
    allow_from VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS incident_runbooks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    alert_name VARCHAR(255) NOT NULL,
    script_payload TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS cache_invalidations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tags JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS node_attestations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id VARCHAR(100) NOT NULL,
    verified BOOLEAN NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS bgp_routes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    prefix CIDR NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS volume_snapshots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    volume_id VARCHAR(100) NOT NULL,
    s3_path VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS heap_profiles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name VARCHAR(100) NOT NULL,
    allocated_mb INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS trace_spans (
    span_id UUID PRIMARY KEY,
    trace_id UUID NOT NULL,
    parent_span_id UUID,
    name TEXT NOT NULL,
    start_time TIMESTAMPTZ NOT NULL,
    end_time TIMESTAMPTZ NOT NULL,
    service_name TEXT NOT NULL,
    attributes JSONB
  );
  SELECT create_hypertable('trace_spans', 'start_time');

CREATE TABLE IF NOT EXISTS slo_measurements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name TEXT NOT NULL,
    slo_name TEXT NOT NULL,
    total_events BIGINT NOT NULL,
    good_events BIGINT NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  SELECT create_hypertable('slo_measurements', 'recorded_at');

CREATE TABLE IF NOT EXISTS tenant_metric_rollups (
    tenant_id UUID NOT NULL,
    metric_name TEXT NOT NULL,
    value DOUBLE PRECISION NOT NULL,
    timestamp TIMESTAMPTZ NOT NULL
  );
  CREATE INDEX IF NOT EXISTS ON tenant_metric_rollups(tenant_id, timestamp);

-- Stored in Git, but audit trail in DB
  CREATE TABLE IF NOT EXISTS dashboard_deployments (
    commit_sha TEXT PRIMARY KEY,
    deployed_at TIMESTAMPTZ DEFAULT NOW(),
    deployed_by TEXT NOT NULL
  );

CREATE TABLE IF NOT EXISTS chaos_experiments (
    id UUID PRIMARY KEY,
    target_service TEXT NOT NULL,
    fault_type TEXT NOT NULL,
    status TEXT NOT NULL, -- running, passed, failed
    started_at TIMESTAMPTZ DEFAULT NOW(),
    ended_at TIMESTAMPTZ
  );

-- In-memory mostly, but historical state transitions logged
  CREATE TABLE IF NOT EXISTS circuit_breaker_events (
    id UUID PRIMARY KEY,
    breaker_name TEXT NOT NULL,
    previous_state TEXT NOT NULL,
    new_state TEXT NOT NULL,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS tenant_rate_limits (
    tenant_id UUID PRIMARY KEY,
    requests_per_second INT NOT NULL,
    burst_size INT NOT NULL
  );

CREATE TABLE IF NOT EXISTS tenant_traces (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    trace_id VARCHAR(64) NOT NULL,
    root_span_name VARCHAR(128) NOT NULL,
    duration_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON tenant_traces (tenant_id, duration_ms DESC);

CREATE TABLE IF NOT EXISTS slow_query_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    query_hash VARCHAR(64) NOT NULL,
    execution_time_ms INT NOT NULL,
    plan_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON slow_query_logs (tenant_id, execution_time_ms DESC);

CREATE TABLE IF NOT EXISTS rate_limit_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    endpoint VARCHAR(255) NOT NULL,
    predicted_exhaustion_time TIMESTAMPTZ NOT NULL,
    confidence FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON rate_limit_predictions (tenant_id, predicted_exhaustion_time);

CREATE TABLE IF NOT EXISTS tenant_migrations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    version VARCHAR(32) NOT NULL,
    status VARCHAR(32) NOT NULL,
    applied_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(tenant_id, version)
  );

CREATE TABLE IF NOT EXISTS custom_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    event_name VARCHAR(128) NOT NULL,
    tags JSONB NOT NULL,
    value FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS idx_metrics_tags ON custom_metrics USING GIN (tags);

CREATE TABLE IF NOT EXISTS tenant_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    log_level VARCHAR(16) NOT NULL,
    message TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON tenant_logs (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS webhook_health_stats (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    endpoint_url TEXT NOT NULL,
    success_rate FLOAT NOT NULL,
    ml_failure_probability FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON webhook_health_stats (tenant_id, ml_failure_probability DESC);

CREATE TABLE IF NOT EXISTS cache_storm_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    peak_eviction_rate INT NOT NULL,
    duration_seconds INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS pii_leak_incidents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    log_source VARCHAR(128) NOT NULL,
    redacted_pattern VARCHAR(64) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS dlq_replay_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    queue_name VARCHAR(128) NOT NULL,
    replayed_count INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS oom_prevention_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id VARCHAR(64) NOT NULL,
    peak_memory_mb INT NOT NULL,
    requests_rejected INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS db_pool_starvation_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    wait_queue_length INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS graphql_blocked_queries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    query_hash VARCHAR(64) NOT NULL,
    complexity_score INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS auto_rollback_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name VARCHAR(64) NOT NULL,
    failed_version VARCHAR(32) NOT NULL,
    restored_version VARCHAR(32) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS replication_lag_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    region VARCHAR(32) NOT NULL,
    lag_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS storage_cost_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    recommended_gb FLOAT NOT NULL,
    savings_usd FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS payload_anomalies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    endpoint VARCHAR(128) NOT NULL,
    size_bytes INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS runtime_bottleneck_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    node_id VARCHAR(64) NOT NULL,
    blocked_tasks_count INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS quarantined_webhooks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    endpoint_url TEXT NOT NULL,
    quarantined_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS dynamic_log_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    target_level VARCHAR(16) NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS db_lock_incidents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    blocking_query TEXT NOT NULL,
    duration_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS circuit_breaker_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name VARCHAR(64) NOT NULL,
    state_changed_to VARCHAR(16) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS job_latency_stats (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_type VARCHAR(64) NOT NULL,
    queue_time_ms INT NOT NULL,
    execution_time_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ON job_latency_stats (created_at DESC);

CREATE TABLE IF NOT EXISTS data_locality_audits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    region VARCHAR(32) NOT NULL,
    audit_hash VARCHAR(128) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS edge_function_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id),
    function_name VARCHAR(64) NOT NULL,
    init_duration_ms INT NOT NULL,
    execution_duration_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

