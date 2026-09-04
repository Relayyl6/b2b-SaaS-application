-- migrations/20260904_add_tenant_id_to_inventory_daily.sql

ALTER TABLE analytics.inventory_daily
    ADD COLUMN tenant_id UUID;

-- Backfill from products, since inventory rows presumably link to a product
-- that already has a tenant. Adjust the join to your actual FK — this
-- assumes inventory_daily.product_id references products.id.
UPDATE analytics.inventory_daily d
SET tenant_id = p.tenant_id
FROM products p
WHERE d.product_id = p.id
  AND d.tenant_id IS NULL;

-- Only enforce NOT NULL once you've confirmed the backfill caught every row —
-- run this SELECT first and expect 0 rows before adding the constraint:
--   SELECT COUNT(*) FROM analytics.inventory_daily WHERE tenant_id IS NULL;
ALTER TABLE analytics.inventory_daily
    ALTER COLUMN tenant_id SET NOT NULL;

CREATE INDEX idx_inventory_daily_tenant_product
    ON analytics.inventory_daily (tenant_id, product_id, day);