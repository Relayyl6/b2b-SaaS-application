-- Drop the old flawed materialized views
DROP MATERIALIZED VIEW IF EXISTS analytics.user_signups_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.orders_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.revenue_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.product_views_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.product_metrics_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.inventory_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.delivery_performance_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.payments_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.notifications_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.top_products_7d CASCADE;

-- Recreate WITH tenant_id!

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.revenue_daily
WITH (timescaledb.continuous)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS revenue
FROM analytics.events
WHERE event_type = 'order.shipped'
GROUP BY tenant_id, day;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.orders_daily
WITH (timescaledb.continuous)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    count(*) FILTER (WHERE event_type = 'order.created') AS orders_created,
    sum((data->>'quantity')::bigint) FILTER (WHERE event_type = 'order.created') AS items_ordered,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.created') AS gross_volume
FROM analytics.events
WHERE event_type = 'order.created'
GROUP BY tenant_id, day;

-- DROPSHIPPER SPECIFIC MATERIALIZATIONS

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.supplier_webhooks_daily
WITH (timescaledb.continuous)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'status') AS status,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.registered') AS webhooks_registered,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.delivered') AS deliveries_success,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.retried') AS deliveries_retried,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.failed') AS deliveries_failed
FROM analytics.events
WHERE event_type LIKE 'supplier.webhook.%'
GROUP BY tenant_id, status, day;

CREATE MATERIALIZED VIEW IF NOT EXISTS analytics.supplier_disputes_daily
WITH (timescaledb.continuous)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'reason') AS reason,
    count(*) FILTER (WHERE event_type = 'supplier.dispute.opened') AS disputes_opened,
    count(*) FILTER (WHERE event_type = 'supplier.dispute.resolved') AS disputes_resolved,
    sum((data->>'amount')::numeric) FILTER (WHERE event_type = 'supplier.dispute.opened') AS disputed_amount
FROM analytics.events
WHERE event_type LIKE 'supplier.dispute.%'
GROUP BY tenant_id, reason, day;
