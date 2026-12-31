-- AI Pricing Recommendations Table
-- Stores ML-computed pricing suggestions with full audit trail
CREATE TABLE IF NOT EXISTS ai_pricing_recommendations (
  id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  tenant_id UUID NOT NULL,
  product_id UUID NOT NULL,
  
  -- Decimal(10,2) → $9,999,999.99 range
  -- Persists as numeric in Postgres, mapped to rust_decimal::Decimal in Rust
  recommended_price NUMERIC(10, 2) NOT NULL,
  
  -- Model confidence [0.0 - 1.0]
  confidence FLOAT NOT NULL CHECK (confidence >= 0.0 AND confidence <= 1.0),
  
  -- Margin impact factor (e.g., 0.05 = 5% margin increase)
  margin_impact FLOAT NOT NULL CHECK (margin_impact >= 0.0),
  
  -- Model version for reproducibility & rollback tracing
  model_version VARCHAR(20) NOT NULL,
  
  -- Audit trail: creation timestamp (immutable)
  created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
  
  -- Soft delete flag for GDPR compliance (nullable)
  deleted_at TIMESTAMPTZ NULL,
  
  CONSTRAINT valid_price CHECK (recommended_price > 0)
  -- Note: we omit the cross-database foreign key check for microservice separation
  -- CONSTRAINT fk_tenant FOREIGN KEY (tenant_id) REFERENCES tenants(id) ON DELETE CASCADE
);

-- Reconcile columns when table was created earlier by 20260810_800_features_foundation.sql
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS recommended_price NUMERIC(10, 2);
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS confidence FLOAT DEFAULT 0.85;
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS margin_impact FLOAT DEFAULT 0.0;
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS model_version VARCHAR(20) DEFAULT 'v1';
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ NULL;

-- Query optimization indices
-- Primary: tenant_id + created_at (most common filter pattern)
CREATE INDEX IF NOT EXISTS idx_pricing_tenant_created 
  ON ai_pricing_recommendations (tenant_id, created_at DESC)
  WHERE deleted_at IS NULL;

-- Secondary: product lookups within tenant
CREATE INDEX IF NOT EXISTS idx_pricing_product_tenant 
  ON ai_pricing_recommendations (product_id, tenant_id, created_at DESC)
  WHERE deleted_at IS NULL;

-- Covering index for retrieval without table access
CREATE INDEX IF NOT EXISTS idx_pricing_covering 
  ON ai_pricing_recommendations (tenant_id, product_id)
  INCLUDE (recommended_price, confidence, model_version, created_at)
  WHERE deleted_at IS NULL;

-- Audit & compliance: track soft deletes
CREATE INDEX IF NOT EXISTS idx_pricing_deleted 
  ON ai_pricing_recommendations (tenant_id, deleted_at)
  WHERE deleted_at IS NOT NULL;
