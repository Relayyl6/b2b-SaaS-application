-- Add ai_recommendation_configs table
CREATE TABLE IF NOT EXISTS ai_recommendation_configs (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name VARCHAR(255) NOT NULL,
    algorithm VARCHAR(100) NOT NULL,
    target_audience JSONB DEFAULT '{}'::jsonb,
    status VARCHAR(50) DEFAULT 'active',
    metadata JSONB DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Apply RLS policy for tenant isolation
ALTER TABLE ai_recommendation_configs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_policy ON ai_recommendation_configs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE INDEX idx_ai_rec_configs_tenant ON ai_recommendation_configs(tenant_id);
