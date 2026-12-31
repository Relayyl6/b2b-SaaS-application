-- Migration: 20260920000002_create_data_tables.sql
-- Description: Central schema definition for Data Engineering Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

CREATE TABLE IF NOT EXISTS data_etl_pipelines (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source TEXT NOT NULL,
    destination TEXT NOT NULL,
    schedule TEXT,
    batch_size INT NOT NULL DEFAULT 5000,
    routing_rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'ready',
    last_run_status TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_etl_pipelines_tenant ON data_etl_pipelines (tenant_id);
ALTER TABLE data_etl_pipelines ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_etl_pipelines ON data_etl_pipelines
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_event_schemas (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    event_type TEXT NOT NULL,
    schema_definition JSONB NOT NULL DEFAULT '{}'::jsonb,
    version TEXT NOT NULL DEFAULT '1.0.0',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_event_schemas_tenant ON data_event_schemas (tenant_id, event_type);
ALTER TABLE data_event_schemas ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_event_schemas ON data_event_schemas
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_schema_registry (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    entity_name TEXT NOT NULL,
    fields JSONB NOT NULL DEFAULT '[]'::jsonb,
    compatibility_mode TEXT NOT NULL DEFAULT 'backward',
    version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_schema_registry_tenant ON data_schema_registry (tenant_id, entity_name);
ALTER TABLE data_schema_registry ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_schema_registry ON data_schema_registry
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_segments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    criteria JSONB NOT NULL DEFAULT '{}'::jsonb,
    member_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_segments_tenant ON data_segments (tenant_id);
ALTER TABLE data_segments ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_segments ON data_segments
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_lake_exports (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    dataset TEXT NOT NULL,
    format TEXT NOT NULL DEFAULT 'parquet',
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260810_800_features_foundation.sql
ALTER TABLE data_lake_exports ALTER COLUMN id DROP DEFAULT;
ALTER TABLE data_lake_exports ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE data_lake_exports ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE data_lake_exports ADD COLUMN IF NOT EXISTS format TEXT NOT NULL DEFAULT 'parquet';
ALTER TABLE data_lake_exports ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'data_lake_exports' AND column_name = 's3_uri') THEN
        ALTER TABLE data_lake_exports ALTER COLUMN s3_uri DROP NOT NULL;
    END IF;
END
$$;
CREATE INDEX IF NOT EXISTS idx_data_lake_exports_tenant ON data_lake_exports (tenant_id);
ALTER TABLE data_lake_exports ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_lake_exports ON data_lake_exports
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_ingested_events (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_ingested_events_tenant ON data_ingested_events (tenant_id, created_at DESC);
ALTER TABLE data_ingested_events ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_ingested_events ON data_ingested_events
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_lineage_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_table TEXT NOT NULL,
    target_table TEXT NOT NULL,
    transformation_logic TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_lineage_rules_tenant ON data_lineage_rules (tenant_id);
ALTER TABLE data_lineage_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_lineage_rules ON data_lineage_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_cleanse_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    target_table TEXT NOT NULL,
    rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_cleanse_jobs_tenant ON data_cleanse_jobs (tenant_id);
ALTER TABLE data_cleanse_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_cleanse_jobs ON data_cleanse_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_tokens (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    token_reference TEXT NOT NULL,
    original_field TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_tokens_tenant ON data_tokens (tenant_id);
ALTER TABLE data_tokens ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_tokens ON data_tokens
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_archive_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    retention_days INT NOT NULL DEFAULT 90,
    status TEXT NOT NULL DEFAULT 'scheduled',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_archive_jobs_tenant ON data_archive_jobs (tenant_id);
ALTER TABLE data_archive_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_archive_jobs ON data_archive_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_quality_scans (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    target_dataset TEXT NOT NULL,
    assertions JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'passed',
    score DOUBLE PRECISION NOT NULL DEFAULT 100.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_quality_scans_tenant ON data_quality_scans (tenant_id);
ALTER TABLE data_quality_scans ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_quality_scans ON data_quality_scans
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_federated_queries (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    query_sql TEXT NOT NULL,
    data_sources JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    execution_time_ms INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_federated_queries_tenant ON data_federated_queries (tenant_id);
ALTER TABLE data_federated_queries ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_federated_queries ON data_federated_queries
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS data_anomalies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric_name TEXT NOT NULL,
    sensitivity DOUBLE PRECISION NOT NULL DEFAULT 0.95,
    status TEXT NOT NULL DEFAULT 'monitoring',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_data_anomalies_tenant ON data_anomalies (tenant_id);
ALTER TABLE data_anomalies ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_data_anomalies ON data_anomalies
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
