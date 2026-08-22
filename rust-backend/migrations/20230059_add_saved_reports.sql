-- Saved Reports Configuration
CREATE TABLE IF NOT EXISTS saved_reports (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    report_type VARCHAR(50) NOT NULL, -- e.g., 'sales', 'inventory', 'funnel'
    configuration JSONB NOT NULL DEFAULT '{}'::jsonb,
    schedule VARCHAR(100), -- cron expression if scheduled
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_saved_reports_tenant ON saved_reports(tenant_id);
