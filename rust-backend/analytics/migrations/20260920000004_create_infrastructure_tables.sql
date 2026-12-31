-- Migration: 20260920000004_create_infrastructure_tables.sql
-- Description: Central schema definition for Infrastructure & SRE Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- Compute Functions (Serverless execution units)
CREATE TABLE IF NOT EXISTS infra_compute_functions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    runtime TEXT NOT NULL DEFAULT 'nodejs20',
    handler TEXT NOT NULL DEFAULT 'index.handler',
    code_location TEXT NOT NULL,
    memory_mb INT NOT NULL DEFAULT 512,
    timeout_sec INT NOT NULL DEFAULT 30,
    environment_vars JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_compute_tenant ON infra_compute_functions (tenant_id);
ALTER TABLE infra_compute_functions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_compute ON infra_compute_functions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Virtual Data Warehouses
CREATE TABLE IF NOT EXISTS infra_warehouses (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    region TEXT NOT NULL DEFAULT 'us-east-1',
    capacity_tier TEXT NOT NULL DEFAULT 'standard_small',
    auto_suspend_mins INT NOT NULL DEFAULT 15,
    cluster_count INT NOT NULL DEFAULT 1,
    status TEXT NOT NULL DEFAULT 'online',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_warehouses_tenant ON infra_warehouses (tenant_id);
ALTER TABLE infra_warehouses ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_warehouses ON infra_warehouses
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Distributed Database Shards
CREATE TABLE IF NOT EXISTS infra_shards (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    shard_key TEXT NOT NULL,
    node_id TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'healthy',
    primary_range TEXT NOT NULL,
    replica_nodes JSONB NOT NULL DEFAULT '[]'::jsonb,
    record_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_shards_tenant ON infra_shards (tenant_id);
ALTER TABLE infra_shards ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_shards ON infra_shards
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Resource Quotas & Rate Throttling
CREATE TABLE IF NOT EXISTS infra_quotas (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    resource_name TEXT NOT NULL,
    limit_value BIGINT NOT NULL,
    current_usage BIGINT NOT NULL DEFAULT 0,
    reset_period TEXT NOT NULL DEFAULT 'monthly',
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_quotas_tenant ON infra_quotas (tenant_id, resource_name);
ALTER TABLE infra_quotas ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_quotas ON infra_quotas
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Transactional Outbox Event Engine
CREATE TABLE IF NOT EXISTS infra_outbox_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    aggregate_type TEXT NOT NULL,
    aggregate_id TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'pending',
    retry_count INT NOT NULL DEFAULT 0,
    last_error TEXT,
    processed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_outbox_status ON infra_outbox_jobs (tenant_id, status, created_at ASC);
ALTER TABLE infra_outbox_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_outbox ON infra_outbox_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Change Data Capture (CDC) Configurations
CREATE TABLE IF NOT EXISTS infra_cdc_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    destination_topic TEXT NOT NULL,
    capture_mode TEXT NOT NULL DEFAULT 'all',
    is_active BOOLEAN NOT NULL DEFAULT true,
    schema_version TEXT NOT NULL DEFAULT '1.0',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_cdc_tenant ON infra_cdc_configs (tenant_id, table_name);
ALTER TABLE infra_cdc_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_cdc ON infra_cdc_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Edge Sync Jobs (Point-of-Sale & Branch Hubs)
CREATE TABLE IF NOT EXISTS infra_edge_sync_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    edge_node_id TEXT NOT NULL,
    sync_target TEXT NOT NULL,
    direction TEXT NOT NULL DEFAULT 'bidirectional',
    status TEXT NOT NULL DEFAULT 'completed',
    records_synced INT NOT NULL DEFAULT 0,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_edge_sync_tenant ON infra_edge_sync_jobs (tenant_id, edge_node_id);
ALTER TABLE infra_edge_sync_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_edge ON infra_edge_sync_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Multi-Region Replication Configurations
CREATE TABLE IF NOT EXISTS infra_replication_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_region TEXT NOT NULL,
    target_region TEXT NOT NULL,
    lag_tolerance_ms INT NOT NULL DEFAULT 500,
    mode TEXT NOT NULL DEFAULT 'active-active',
    status TEXT NOT NULL DEFAULT 'in_sync',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_replication_tenant ON infra_replication_configs (tenant_id);
ALTER TABLE infra_replication_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_replication ON infra_replication_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Edge IoT Telemetry Devices & Gateways
CREATE TABLE IF NOT EXISTS infra_iot_devices (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_type TEXT NOT NULL,
    mac_address TEXT NOT NULL,
    firmware_version TEXT NOT NULL DEFAULT '1.0.0',
    status TEXT NOT NULL DEFAULT 'online',
    telemetry_interval_sec INT NOT NULL DEFAULT 60,
    last_heartbeat TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_iot_tenant ON infra_iot_devices (tenant_id, device_type);
ALTER TABLE infra_iot_devices ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_iot ON infra_iot_devices
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- High-Throughput ERP Ingestion Pipeline Jobs
CREATE TABLE IF NOT EXISTS infra_ingest_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_system TEXT NOT NULL,
    batch_id TEXT NOT NULL,
    record_count INT NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'completed',
    error_log JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_ingest_tenant ON infra_ingest_jobs (tenant_id);
ALTER TABLE infra_ingest_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_ingest ON infra_ingest_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Automated Database Index & Performance Tuning Rules
CREATE TABLE IF NOT EXISTS infra_db_tuning_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric_target TEXT NOT NULL,
    threshold DOUBLE PRECISION NOT NULL,
    action_script TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    last_triggered_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_infra_db_tuning_tenant ON infra_db_tuning_rules (tenant_id);
ALTER TABLE infra_db_tuning_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_infra_db_tuning ON infra_db_tuning_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
