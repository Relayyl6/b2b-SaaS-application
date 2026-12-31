-- Migration: 20260920000008_create_analytics_domain_tables.sql
-- Description: Central schema definition for Advanced Analytics, Dashboards, Cubes, RFM & LTV Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- 1. Dashboards
CREATE TABLE IF NOT EXISTS analytics_dashboards (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    layout JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_default BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_dashboards_tenant ON analytics_dashboards (tenant_id, created_at DESC);
ALTER TABLE analytics_dashboards ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_dashboards ON analytics_dashboards
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 2. Dashboard Subscriptions
CREATE TABLE IF NOT EXISTS analytics_dashboard_subscriptions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    dashboard_id VARCHAR(64) NOT NULL,
    user_id TEXT NOT NULL,
    schedule TEXT NOT NULL DEFAULT 'weekly',
    channel TEXT NOT NULL DEFAULT 'email',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_subscriptions_tenant ON analytics_dashboard_subscriptions (tenant_id, dashboard_id);
ALTER TABLE analytics_dashboard_subscriptions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_dashboard_subscriptions ON analytics_dashboard_subscriptions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 3. OLAP Cubes
CREATE TABLE IF NOT EXISTS analytics_cubes (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    dimensions JSONB NOT NULL DEFAULT '[]'::jsonb,
    measures JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'ready',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_cubes_tenant ON analytics_cubes (tenant_id, name);
ALTER TABLE analytics_cubes ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_cubes ON analytics_cubes
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 4. Transformations
CREATE TABLE IF NOT EXISTS analytics_transformations (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source_cube VARCHAR(64) NOT NULL,
    transformation_sql TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_transformations_tenant ON analytics_transformations (tenant_id);
ALTER TABLE analytics_transformations ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_transformations ON analytics_transformations
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 5. Materialized / Analytical Views
CREATE TABLE IF NOT EXISTS analytics_views (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    view_sql TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'deployed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_views_tenant ON analytics_views (tenant_id, name);
ALTER TABLE analytics_views ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_views ON analytics_views
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 6. Saved Reports
CREATE TABLE IF NOT EXISTS analytics_saved_reports (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    report_type TEXT NOT NULL DEFAULT 'gmv',
    parameters JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_saved_reports_tenant ON analytics_saved_reports (tenant_id, created_at DESC);
ALTER TABLE analytics_saved_reports ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_saved_reports ON analytics_saved_reports
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 7. Cache Prediction Jobs
CREATE TABLE IF NOT EXISTS analytics_cache_predict_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    model_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'completed',
    hit_rate NUMERIC(5,4) NOT NULL DEFAULT 0.942,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_analytics_cache_predict_tenant ON analytics_cache_predict_jobs (tenant_id, created_at DESC);
ALTER TABLE analytics_cache_predict_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_cache_predict_jobs ON analytics_cache_predict_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 8. RFM Clusters
CREATE TABLE IF NOT EXISTS analytics_rfm_clusters (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cluster_name TEXT NOT NULL,
    criteria JSONB NOT NULL DEFAULT '{}'::jsonb,
    customer_count INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_rfm_clusters_tenant ON analytics_rfm_clusters (tenant_id);
ALTER TABLE analytics_rfm_clusters ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_rfm_clusters ON analytics_rfm_clusters
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 9. RFM Scores
CREATE TABLE IF NOT EXISTS analytics_rfm_scores (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    customer_id TEXT NOT NULL,
    recency INT NOT NULL DEFAULT 0,
    frequency INT NOT NULL DEFAULT 0,
    monetary NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    rfm_segment TEXT NOT NULL DEFAULT 'Champions',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_rfm_scores_tenant ON analytics_rfm_scores (tenant_id, customer_id);
ALTER TABLE analytics_rfm_scores ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_rfm_scores ON analytics_rfm_scores
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 10. LTV Cohorts
CREATE TABLE IF NOT EXISTS analytics_ltv_cohorts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cohort_name TEXT NOT NULL,
    period TEXT NOT NULL DEFAULT '2026-Q1',
    avg_ltv NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    retention_rate NUMERIC(5,4) NOT NULL DEFAULT 0.85,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_ltv_cohorts_tenant ON analytics_ltv_cohorts (tenant_id, cohort_name);
ALTER TABLE analytics_ltv_cohorts ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_ltv_cohorts ON analytics_ltv_cohorts
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 11. Pricing Margins Configs
CREATE TABLE IF NOT EXISTS analytics_pricing_margin_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    category TEXT NOT NULL,
    target_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 25.0,
    min_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 10.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_pricing_margins_tenant ON analytics_pricing_margin_configs (tenant_id, category);
ALTER TABLE analytics_pricing_margin_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_pricing_margin_configs ON analytics_pricing_margin_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 12. Anomaly Rules
CREATE TABLE IF NOT EXISTS analytics_anomaly_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric TEXT NOT NULL,
    threshold_zscore NUMERIC(5,2) NOT NULL DEFAULT 3.0,
    sensitivity NUMERIC(5,4) NOT NULL DEFAULT 0.95,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_anomaly_rules_tenant ON analytics_anomaly_rules (tenant_id, metric);
ALTER TABLE analytics_anomaly_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_anomaly_rules ON analytics_anomaly_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 13. Retention Configurations
CREATE TABLE IF NOT EXISTS analytics_retention_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cohort_type TEXT NOT NULL DEFAULT 'monthly',
    time_interval TEXT NOT NULL DEFAULT '30d',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_retention_configs_tenant ON analytics_retention_configs (tenant_id);
ALTER TABLE analytics_retention_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_retention_configs ON analytics_retention_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 14. CLV Configurations
CREATE TABLE IF NOT EXISTS analytics_clv_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    model TEXT NOT NULL DEFAULT 'pareto_nbd',
    prediction_horizon_days INT NOT NULL DEFAULT 365,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_clv_configs_tenant ON analytics_clv_configs (tenant_id);
ALTER TABLE analytics_clv_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_clv_configs ON analytics_clv_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 15. Industry Benchmarks
CREATE TABLE IF NOT EXISTS analytics_benchmarks (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    industry TEXT NOT NULL,
    metric_name TEXT NOT NULL,
    percentile_50 NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    percentile_90 NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_benchmarks_tenant ON analytics_benchmarks (tenant_id, industry, metric_name);
ALTER TABLE analytics_benchmarks ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_benchmarks ON analytics_benchmarks
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 16. ML Feature Store
CREATE TABLE IF NOT EXISTS analytics_ml_features (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    feature_name TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    value_type TEXT NOT NULL DEFAULT 'float',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_ml_features_tenant ON analytics_ml_features (tenant_id, feature_name);
ALTER TABLE analytics_ml_features ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_ml_features ON analytics_ml_features
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 17. Quote Conversion Analytics
CREATE TABLE IF NOT EXISTS analytics_quote_conversions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    quote_id VARCHAR(64) NOT NULL,
    converted BOOLEAN NOT NULL DEFAULT true,
    value NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    conversion_time_hours NUMERIC(8,2) NOT NULL DEFAULT 24.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_quote_conv_tenant ON analytics_quote_conversions (tenant_id, quote_id);
ALTER TABLE analytics_quote_conversions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_quote_conversions ON analytics_quote_conversions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
