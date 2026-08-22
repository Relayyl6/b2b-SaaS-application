-- Supplier Promotions Table
CREATE TABLE IF NOT EXISTS supplier_promotions (
    id UUID PRIMARY KEY,
    supplier_id UUID NOT NULL REFERENCES suppliers(id) ON DELETE CASCADE,
    tenant_id UUID NOT NULL,
    promo_code VARCHAR(50) NOT NULL,
    discount_type VARCHAR(20) NOT NULL, -- e.g. 'percentage', 'fixed'
    discount_value DECIMAL(10,2) NOT NULL,
    start_date TIMESTAMPTZ NOT NULL,
    end_date TIMESTAMPTZ NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_supplier_promotions_tenant ON supplier_promotions(tenant_id);
CREATE INDEX IF NOT EXISTS idx_supplier_promotions_code ON supplier_promotions(promo_code);
