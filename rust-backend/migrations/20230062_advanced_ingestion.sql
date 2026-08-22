
CREATE TABLE IF NOT EXISTS analytics.shipment_sla_breaches (
    shipment_id TEXT PRIMARY KEY,
    tenant_id UUID,
    breach_reason TEXT,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS analytics.user_ml_features (
    user_id TEXT PRIMARY KEY,
    tenant_id UUID,
    last_active TIMESTAMPTZ,
    interaction_count INT DEFAULT 0,
    churn_risk_score NUMERIC(5,2) DEFAULT 0.0
);

CREATE TABLE IF NOT EXISTS analytics.refund_metrics (
    payment_id TEXT PRIMARY KEY,
    tenant_id UUID,
    requested_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status TEXT
);

