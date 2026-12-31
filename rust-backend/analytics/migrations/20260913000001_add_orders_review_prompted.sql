ALTER TABLE orders ADD COLUMN IF NOT EXISTS review_prompted BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE orders ADD COLUMN IF NOT EXISTS delivered_at TIMESTAMPTZ;

CREATE INDEX IF NOT EXISTS idx_orders_review_sweep
    ON orders(status, delivered_at, review_prompted)
    WHERE status = 'delivered' AND review_prompted = false;
