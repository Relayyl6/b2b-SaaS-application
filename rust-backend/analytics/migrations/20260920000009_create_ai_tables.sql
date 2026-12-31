-- Migration: 20260920000009_create_ai_tables.sql
-- Description: Central schema definition for AI & Machine Learning Domain, Forecasting, Digital Twins & Webhooks
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- 1. AI Pricing Rules
CREATE TABLE IF NOT EXISTS ai_pricing_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rule_name TEXT NOT NULL,
    category TEXT,
    min_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 15.0,
    max_discount_pct NUMERIC(5,2) NOT NULL DEFAULT 30.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_pricing_rules_tenant ON ai_pricing_rules (tenant_id, rule_name);
ALTER TABLE ai_pricing_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_pricing_rules ON ai_pricing_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 2. AI Volume Pricing Rules
CREATE TABLE IF NOT EXISTS ai_volume_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    min_quantity INT NOT NULL DEFAULT 10,
    discount_pct NUMERIC(5,2) NOT NULL DEFAULT 5.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_volume_rules_tenant ON ai_volume_rules (tenant_id, sku);
ALTER TABLE ai_volume_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_volume_rules ON ai_volume_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 3. AI Demand Forecasts
CREATE TABLE IF NOT EXISTS ai_demand_forecasts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    period TEXT NOT NULL DEFAULT '30d',
    forecasted_units INT NOT NULL DEFAULT 0,
    confidence_interval JSONB NOT NULL DEFAULT '{"lower": 0, "upper": 0}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260810_800_features_foundation.sql & ai_ml_engines.rs
ALTER TABLE ai_demand_forecasts ALTER COLUMN id DROP DEFAULT;
ALTER TABLE ai_demand_forecasts ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE ai_demand_forecasts ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS sku TEXT NOT NULL DEFAULT '';
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS period TEXT NOT NULL DEFAULT '30d';
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS forecasted_units INT NOT NULL DEFAULT 0;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS confidence_interval JSONB NOT NULL DEFAULT '{"lower": 0, "upper": 0}'::jsonb;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS product_id UUID;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS confidence_lower DOUBLE PRECISION;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS confidence_upper DOUBLE PRECISION;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS seasonality_factor DOUBLE PRECISION;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS trend_direction TEXT;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS growth_rate DOUBLE PRECISION;
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE ai_demand_forecasts ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'ai_demand_forecasts' AND column_name = 'category_id') THEN
        ALTER TABLE ai_demand_forecasts ALTER COLUMN category_id DROP NOT NULL;
        ALTER TABLE ai_demand_forecasts ALTER COLUMN projected_volume DROP NOT NULL;
        ALTER TABLE ai_demand_forecasts ALTER COLUMN confidence DROP NOT NULL;
        ALTER TABLE ai_demand_forecasts ALTER COLUMN model_version DROP NOT NULL;
    END IF;
END
$$;
CREATE INDEX IF NOT EXISTS idx_ai_demand_forecasts_tenant ON ai_demand_forecasts (tenant_id, sku);
ALTER TABLE ai_demand_forecasts ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_demand_forecasts ON ai_demand_forecasts
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 4. AI Inventory Forecasts
CREATE TABLE IF NOT EXISTS ai_inventory_forecasts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    warehouse_id TEXT NOT NULL,
    projected_stockout_date TIMESTAMPTZ,
    reorder_quantity INT NOT NULL DEFAULT 100,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260810_800_features_foundation.sql & ai_ml_engines.rs
ALTER TABLE ai_inventory_forecasts ALTER COLUMN id DROP DEFAULT;
ALTER TABLE ai_inventory_forecasts ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE ai_inventory_forecasts ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS warehouse_id TEXT NOT NULL DEFAULT 'default';
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS projected_stockout_date TIMESTAMPTZ;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS reorder_quantity INT NOT NULL DEFAULT 100;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS confidence_lower DOUBLE PRECISION;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS confidence_upper DOUBLE PRECISION;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS confidence_level DOUBLE PRECISION;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS horizon_days INT NOT NULL DEFAULT 30;
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE ai_inventory_forecasts ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'ai_inventory_forecasts' AND column_name = 'forecasted_demand') THEN
        ALTER TABLE ai_inventory_forecasts ALTER COLUMN forecasted_demand DROP NOT NULL;
        ALTER TABLE ai_inventory_forecasts ALTER COLUMN confidence DROP NOT NULL;
        ALTER TABLE ai_inventory_forecasts ALTER COLUMN model_version DROP NOT NULL;
    END IF;
END
$$;
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_inventory_forecasts_tenant_sku_horizon
    ON ai_inventory_forecasts (tenant_id, sku, horizon_days);
CREATE INDEX IF NOT EXISTS idx_ai_inventory_forecasts_tenant ON ai_inventory_forecasts (tenant_id, sku);
ALTER TABLE ai_inventory_forecasts ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_inventory_forecasts ON ai_inventory_forecasts
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 5. AI Churn Risk Assessments
CREATE TABLE IF NOT EXISTS ai_churn_assessments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    customer_id TEXT NOT NULL,
    risk_score NUMERIC(5,4) NOT NULL DEFAULT 0.0,
    risk_factors JSONB NOT NULL DEFAULT '[]'::jsonb,
    recommended_action TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_churn_assessments_tenant ON ai_churn_assessments (tenant_id, customer_id);
ALTER TABLE ai_churn_assessments ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_churn_assessments ON ai_churn_assessments
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 6. AI Fraud Risk Assessments & Features
CREATE TABLE IF NOT EXISTS ai_fraud_assessments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    transaction_id TEXT NOT NULL,
    risk_score NUMERIC(5,4) NOT NULL DEFAULT 0.0,
    flagged_rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    action_taken TEXT NOT NULL DEFAULT 'allow',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_fraud_assessments_tenant ON ai_fraud_assessments (tenant_id, transaction_id);
ALTER TABLE ai_fraud_assessments ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_fraud_assessments ON ai_fraud_assessments
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS ai_fraud_features (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    feature_name TEXT NOT NULL,
    feature_value JSONB NOT NULL DEFAULT '{}'::jsonb,
    entity_type TEXT NOT NULL DEFAULT 'user',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_fraud_features_tenant ON ai_fraud_features (tenant_id, feature_name);
ALTER TABLE ai_fraud_features ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_fraud_features ON ai_fraud_features
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 7. Digital Twin Simulations
CREATE TABLE IF NOT EXISTS ai_digital_twin_simulations (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    simulation_name TEXT NOT NULL,
    scenario_params JSONB NOT NULL DEFAULT '{}'::jsonb,
    results JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_digital_twin_tenant ON ai_digital_twin_simulations (tenant_id, created_at DESC);
ALTER TABLE ai_digital_twin_simulations ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_digital_twin ON ai_digital_twin_simulations
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 8. Autonomous Procurement Bots
CREATE TABLE IF NOT EXISTS ai_procurement_bots (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    bot_name TEXT NOT NULL,
    max_po_amount NUMERIC(14,2) NOT NULL DEFAULT 50000.0,
    autonomous_mode BOOLEAN NOT NULL DEFAULT false,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_procurement_bots_tenant ON ai_procurement_bots (tenant_id, bot_name);
ALTER TABLE ai_procurement_bots ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_procurement_bots ON ai_procurement_bots
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 9. AI Support Categories
CREATE TABLE IF NOT EXISTS ai_support_categories (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    priority TEXT NOT NULL DEFAULT 'medium',
    auto_assign_team TEXT,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_support_categories_tenant ON ai_support_categories (tenant_id, name);
ALTER TABLE ai_support_categories ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_ai_support_categories ON ai_support_categories
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 10. Webhooks Configuration & Delivery Logs
CREATE TABLE IF NOT EXISTS analytics_webhooks (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    url TEXT NOT NULL,
    events JSONB NOT NULL DEFAULT '[]'::jsonb,
    secret TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_webhooks_tenant ON analytics_webhooks (tenant_id, url);
ALTER TABLE analytics_webhooks ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_webhooks ON analytics_webhooks
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS analytics_webhook_deliveries (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    webhook_id VARCHAR(64) NOT NULL,
    event_type TEXT NOT NULL,
    status_code INT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    response_body TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_analytics_webhook_deliveries_tenant ON analytics_webhook_deliveries (tenant_id, webhook_id, created_at DESC);
ALTER TABLE analytics_webhook_deliveries ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_analytics_webhook_deliveries ON analytics_webhook_deliveries
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
