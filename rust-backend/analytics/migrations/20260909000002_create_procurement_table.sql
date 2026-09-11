-- Migration: AI Generated Purchase Orders Table

CREATE TABLE IF NOT EXISTS ai_generated_pos (
    id                    UUID             PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id             UUID             NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    supplier_id           UUID             NOT NULL,
    total_estimated_cost  DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    status                VARCHAR(50)      NOT NULL DEFAULT 'draft',
    urgency               VARCHAR(20)      NOT NULL DEFAULT 'normal',
    line_items            INTEGER          NOT NULL DEFAULT 0,
    external_po_ref       VARCHAR(255),
    notes                 TEXT,
    created_at            TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    updated_at            TIMESTAMPTZ      NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS ai_generated_pos_tenant_idx   ON ai_generated_pos(tenant_id);
CREATE INDEX IF NOT EXISTS ai_generated_pos_status_idx   ON ai_generated_pos(tenant_id, status);
CREATE INDEX IF NOT EXISTS ai_generated_pos_supplier_idx ON ai_generated_pos(supplier_id);
