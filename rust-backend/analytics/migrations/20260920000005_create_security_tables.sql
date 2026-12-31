-- Migration: 20260920000005_create_security_tables.sql
-- Description: Central schema definition for Security & Compliance Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- Compliance Data Retention Policies
CREATE TABLE IF NOT EXISTS security_retention_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    policy_name TEXT NOT NULL,
    target_table TEXT NOT NULL,
    retention_days INT NOT NULL DEFAULT 365,
    action_type TEXT NOT NULL DEFAULT 'archive',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_retention_tenant ON security_retention_policies (tenant_id);
ALTER TABLE security_retention_policies ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_retention ON security_retention_policies
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Data Anonymization & Masking Jobs
CREATE TABLE IF NOT EXISTS security_masking_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    column_name TEXT NOT NULL,
    masking_rule TEXT NOT NULL DEFAULT 'hash_sha256',
    status TEXT NOT NULL DEFAULT 'completed',
    records_masked BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_masking_tenant ON security_masking_jobs (tenant_id);
ALTER TABLE security_masking_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_masking ON security_masking_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- KMS Envelope & Column Encryption Configurations
CREATE TABLE IF NOT EXISTS security_encryption_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    column_name TEXT NOT NULL,
    algorithm TEXT NOT NULL DEFAULT 'AES-256-GCM',
    key_version INT NOT NULL DEFAULT 1,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_encryption_tenant ON security_encryption_configs (tenant_id, table_name);
ALTER TABLE security_encryption_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_encryption ON security_encryption_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Zero-Trust Vault Tokens
CREATE TABLE IF NOT EXISTS security_vault_tokens (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    token_hash TEXT NOT NULL,
    token_type TEXT NOT NULL DEFAULT 'ephemeral',
    expiration TIMESTAMPTZ NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_vault_tenant ON security_vault_tokens (tenant_id);
ALTER TABLE security_vault_tokens ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_vault ON security_vault_tokens
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Universal Customer Identity Profiles
CREATE TABLE IF NOT EXISTS security_identity_profiles (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    primary_identifier TEXT NOT NULL,
    identity_type TEXT NOT NULL DEFAULT 'email',
    verified BOOLEAN NOT NULL DEFAULT false,
    traits JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_identity_tenant ON security_identity_profiles (tenant_id, primary_identifier);
ALTER TABLE security_identity_profiles ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_identity ON security_identity_profiles
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Customer Data Platform (CDP) Unified Profiles
CREATE TABLE IF NOT EXISTS security_cdp_profiles (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    external_id TEXT NOT NULL,
    segments JSONB NOT NULL DEFAULT '[]'::jsonb,
    audience_attributes JSONB NOT NULL DEFAULT '{}'::jsonb,
    consent_status TEXT NOT NULL DEFAULT 'granted',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_cdp_tenant ON security_cdp_profiles (tenant_id, external_id);
ALTER TABLE security_cdp_profiles ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_cdp ON security_cdp_profiles
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Data Residency & Cross-Border Sovereign Policies
CREATE TABLE IF NOT EXISTS security_residency_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    region TEXT NOT NULL,
    allowed_jurisdictions JSONB NOT NULL DEFAULT '[]'::jsonb,
    data_classification TEXT NOT NULL DEFAULT 'confidential',
    is_enforced BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_security_residency_tenant ON security_residency_policies (tenant_id, region);
ALTER TABLE security_residency_policies ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_security_residency ON security_residency_policies
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
