-- =====================================
-- SECTION: MATERIALIZED VIEWS & INDEXES
-- (Portable across PostgreSQL 16/17 + TimescaleDB Apache & Community/TSL)
-- =====================================

CREATE INDEX IF NOT EXISTS idx_events_time
    ON analytics.events (event_timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_events_type_time
    ON analytics.events (event_type, event_timestamp DESC);

CREATE INDEX IF NOT EXISTS idx_events_user_id
    ON analytics.events (((data->>'user_id')))
    WHERE event_type = 'user.created';
CREATE INDEX IF NOT EXISTS idx_events_product_id
    ON analytics.events (((data->>'product_id')))
    WHERE (event_type LIKE 'product.%' OR event_type LIKE 'order.%' OR event_type LIKE 'inventory.%');

-- Safe numeric cast helper (renamed reserved keyword param `default` -> `default_val`)
CREATE OR REPLACE FUNCTION derived.safe_numeric(j jsonb, key text, default_val numeric)
RETURNS numeric LANGUAGE sql IMMUTABLE AS $$
    SELECT COALESCE(NULLIF(j->>key, '')::numeric, default_val);
$$;

-- Indexes for user.created
CREATE INDEX IF NOT EXISTS idx_events_user_created_time
    ON analytics.events (event_timestamp DESC)
    WHERE event_type = 'user.created';
CREATE INDEX IF NOT EXISTS idx_events_user_country
    ON analytics.events ((data->>'country'))
    WHERE event_type = 'user.created';
CREATE INDEX IF NOT EXISTS idx_events_user_source
    ON analytics.events ((data->>'source'))
    WHERE event_type = 'user.created';

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.user_signups_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    data->>'source' AS signup_source,
    data->>'platform' AS signup_platform,
    data->>'country' AS country,
    count(*) AS signups,
    count(*) FILTER (WHERE data->>'referrer_id' IS NOT NULL) AS referred_signups
FROM analytics.events
WHERE event_type = 'user.created'
GROUP BY day, signup_source, signup_platform, country
WITH DATA;

CREATE INDEX IF NOT EXISTS idx_events_order_id
    ON analytics.events ((data->>'order_id'))
    WHERE event_type LIKE 'order.%';

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.orders_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'order_id')::text AS order_id_sample,
    count(*) FILTER (WHERE event_type = 'order.created') AS orders_created,
    sum((data->>'quantity')::bigint) FILTER (WHERE event_type = 'order.created') AS items_ordered,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.created') AS order_value_created,
    count(*) FILTER (WHERE event_type = 'order.shipped') AS orders_shipped,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS revenue_shipped
FROM analytics.events
WHERE event_type IN ('order.created', 'order.shipped')
GROUP BY day, order_id_sample
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.revenue_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS revenue
FROM analytics.events
WHERE event_type = 'order.shipped'
GROUP BY day
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.product_views_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'product_id')::text AS product_id,
    count(*) FILTER (WHERE event_type = 'product.viewed') AS views,
    count(*) FILTER (WHERE event_type = 'product.created') AS created_products
FROM analytics.events
WHERE event_type IN ('product.viewed', 'product.created')
GROUP BY day, product_id
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.product_metrics_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'product_id')::text AS product_id,
    sum((data->>'quantity')::bigint) FILTER (WHERE event_type = 'order.created') AS sold_qty,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.created') AS gross_sales,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS revenue_shipped,
    count(*) FILTER (WHERE event_type = 'product.viewed') AS views,
    sum((data->>'quantity')::bigint) FILTER (WHERE event_type = 'inventory.updated') AS inventory_delta
FROM analytics.events
WHERE event_type IN ('order.created', 'order.shipped', 'product.viewed', 'inventory.updated')
GROUP BY day, product_id
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.inventory_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'product_id')::text AS product_id,
    sum((data->>'quantity')::bigint)
        FILTER (WHERE event_type = 'inventory.updated' AND (data->>'change_type') = 'restock') AS restocked_qty,
    sum((data->>'quantity')::bigint)
        FILTER (WHERE event_type = 'inventory.updated' AND (data->>'change_type') = 'deduct') AS deducted_qty
FROM analytics.events
WHERE event_type = 'inventory.updated'
GROUP BY day, product_id
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.delivery_performance_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'carrier')::text AS carrier,
    count(*) FILTER (WHERE event_type = 'order.shipped') AS shipped_count,
    avg((data->>'transit_time_hours')::numeric)
        FILTER (WHERE event_type = 'order.shipped' AND (data->>'transit_time_hours') IS NOT NULL) AS avg_transit_hours,
    max((data->>'transit_time_hours')::numeric)
        FILTER (WHERE event_type = 'order.shipped' AND (data->>'transit_time_hours') IS NOT NULL) AS max_transit_hours
FROM analytics.events
WHERE event_type = 'order.shipped'
GROUP BY day, carrier
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.payments_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'payment_method')::text AS payment_method,
    count(*) FILTER (WHERE event_type = 'payment.initiated') AS payments_initiated,
    count(*) FILTER (WHERE event_type = 'payment.completed') AS payments_completed,
    sum((data->>'amount')::numeric) FILTER (WHERE event_type = 'payment.completed') AS volume_completed,
    count(*) FILTER (WHERE event_type = 'payment.failed') AS payments_failed,
    count(*) FILTER (WHERE event_type = 'chargeback.created') AS chargebacks
FROM analytics.events
WHERE event_type IN ('payment.completed', 'payment.failed', 'chargeback.created', 'payment.initiated')
GROUP BY day, payment_method
WITH DATA;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.notifications_daily AS
SELECT
    time_bucket('1 day', event_timestamp) AS day,
    data->>'channel' AS channel,
    count(*) FILTER (WHERE event_type = 'notification.sent') AS sent,
    count(*) FILTER (WHERE event_type = 'notification.delivered') AS delivered,
    count(*) FILTER (WHERE event_type = 'notification.opened') AS opened
FROM analytics.events
WHERE event_type IN ('notification.sent', 'notification.delivered', 'notification.opened')
GROUP BY day, channel
WITH DATA;

-- Enable TimescaleDB compression if running under TSL/Community license; gracefully skip on Apache-2.0 builds
DO $$
BEGIN
    ALTER TABLE analytics.events SET (
        timescaledb.compress,
        timescaledb.compress_segmentby = 'event_type'
    );
    PERFORM add_compression_policy(
        'analytics.events',
        INTERVAL '30 days',
        if_not_exists => TRUE
    );
EXCEPTION
    WHEN feature_not_supported THEN
        RAISE NOTICE 'TimescaleDB compression skipped (Apache-2.0 license build)';
END
$$;

CREATE OR REPLACE VIEW analytics.top_products_7d AS
SELECT product_id,
       sum(sold_qty) AS sold_last_7d,
       sum(views) AS views_last_7d,
       sum(gross_sales) AS gross_sales_last_7d,
       sum(inventory_delta) AS inventory_delta_last_7d
FROM analytics.product_metrics_daily
WHERE day >= NOW() - INTERVAL '7 days'
GROUP BY product_id
ORDER BY sold_last_7d DESC
LIMIT 100;

CREATE OR REPLACE VIEW analytics.signups_summary AS
SELECT '7d' AS window, SUM(signups) AS signups FROM analytics.user_signups_daily WHERE day >= NOW() - INTERVAL '7 days'
UNION ALL
SELECT '30d' AS window, SUM(signups) AS signups FROM analytics.user_signups_daily WHERE day >= NOW() - INTERVAL '30 days';
