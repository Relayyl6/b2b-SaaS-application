CREATE TABLE IF NOT EXISTS product_ml_features (
    product_id      UUID NOT NULL,
    tenant_id       UUID NOT NULL,
    feature_vector  vector(384),  -- all-MiniLM-L6-v2 output dim
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (product_id, tenant_id)
);

CREATE INDEX IF NOT EXISTS idx_product_ml_features_tenant
    ON product_ml_features(tenant_id);
