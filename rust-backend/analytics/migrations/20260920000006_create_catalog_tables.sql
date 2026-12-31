-- Migration: 20260920000006_create_catalog_tables.sql
-- Description: Central schema definition for Catalog & Inventory Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- 3D CAD/STEP Asset Conversion & LOD Models
CREATE TABLE IF NOT EXISTS catalog_3d_assets (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source_url TEXT NOT NULL,
    target_formats JSONB NOT NULL DEFAULT '["gltf", "usdz"]'::jsonb,
    lod_levels JSONB NOT NULL DEFAULT '[1, 2, 3]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_3d_tenant ON catalog_3d_assets (tenant_id);
ALTER TABLE catalog_3d_assets ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_3d ON catalog_3d_assets
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Neural Radiance Field & Synthetic Photo Renders
CREATE TABLE IF NOT EXISTS catalog_neural_renders (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    asset_id VARCHAR(64) NOT NULL,
    prompt TEXT NOT NULL,
    camera_angle TEXT NOT NULL DEFAULT 'front',
    resolution TEXT NOT NULL DEFAULT '1024x1024',
    status TEXT NOT NULL DEFAULT 'completed',
    render_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_neural_tenant ON catalog_neural_renders (tenant_id, asset_id);
ALTER TABLE catalog_neural_renders ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_neural ON catalog_neural_renders
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Automated Categorization & Product Tag Rules
CREATE TABLE IF NOT EXISTS catalog_tag_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rule_name TEXT NOT NULL,
    category TEXT NOT NULL,
    keywords JSONB NOT NULL DEFAULT '[]'::jsonb,
    target_tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_tag_rules_tenant ON catalog_tag_rules (tenant_id, category);
ALTER TABLE catalog_tag_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_tag_rules ON catalog_tag_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Semantic Vector Search & Search Configurations
CREATE TABLE IF NOT EXISTS catalog_search_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    index_name TEXT NOT NULL,
    embedding_model TEXT NOT NULL DEFAULT 'all-MiniLM-L6-v2',
    dimensions INT NOT NULL DEFAULT 384,
    similarity_metric TEXT NOT NULL DEFAULT 'cosine',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_search_configs_tenant ON catalog_search_configs (tenant_id);
ALTER TABLE catalog_search_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_search_configs ON catalog_search_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- B2B Personalized Indices & Customer-Specific Catalogs
CREATE TABLE IF NOT EXISTS catalog_personalized_indices (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_group TEXT NOT NULL,
    ranking_factors JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_personalized_tenant ON catalog_personalized_indices (tenant_id, buyer_group);
ALTER TABLE catalog_personalized_indices ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_personalized ON catalog_personalized_indices
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- Dynamic Multi-Tenant Catalog Partitioning Policies
CREATE TABLE IF NOT EXISTS catalog_partition_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    partition_strategy TEXT NOT NULL DEFAULT 'hash',
    partition_key TEXT NOT NULL DEFAULT 'tenant_id',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_partition_tenant ON catalog_partition_policies (tenant_id, table_name);
ALTER TABLE catalog_partition_policies ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_catalog_partition ON catalog_partition_policies
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
