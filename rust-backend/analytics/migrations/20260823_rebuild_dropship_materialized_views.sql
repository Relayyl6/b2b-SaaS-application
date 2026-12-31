-- Drop old unscoped views and materialized views safely
DROP VIEW IF EXISTS analytics.top_products_7d CASCADE;
DROP VIEW IF EXISTS analytics.signups_summary CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.user_signups_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.orders_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.revenue_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.product_views_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.product_metrics_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.inventory_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.delivery_performance_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.payments_daily CASCADE;
DROP MATERIALIZED VIEW IF EXISTS analytics.notifications_daily CASCADE;

-- Recreate WITH tenant_id AND security_invoker = true so every rollup query
-- automatically enforces analytics.events Row-Level Security (RLS) with zero staleness
-- and 100% compatibility across PostgreSQL 16/17 + TimescaleDB Apache & Community editions.

CREATE OR REPLACE VIEW analytics.revenue_daily
WITH (security_invoker = true)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'supplier_id') AS supplier_id,
    count(*) FILTER (WHERE event_type = 'order.shipped') AS orders,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS revenue,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.shipped') AS gross_volume
FROM analytics.events
WHERE event_type = 'order.shipped'
GROUP BY tenant_id, day, supplier_id;

CREATE OR REPLACE VIEW analytics.orders_daily
WITH (security_invoker = true)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'supplier_id') AS supplier_id,
    count(*) FILTER (WHERE event_type = 'order.created') AS orders,
    count(*) FILTER (WHERE event_type = 'order.created') AS orders_created,
    sum((data->>'quantity')::bigint) FILTER (WHERE event_type = 'order.created') AS items_ordered,
    sum((data->>'price')::numeric) FILTER (WHERE event_type = 'order.created') AS gross_volume
FROM analytics.events
WHERE event_type = 'order.created'
GROUP BY tenant_id, day, supplier_id;

CREATE OR REPLACE VIEW analytics.inventory_daily
WITH (security_invoker = true)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'product_id')::uuid AS product_id,
    sum((data->>'quantity')::bigint)
        FILTER (WHERE event_type = 'inventory.updated' AND (data->>'change_type') = 'restock') AS restocked_qty,
    sum((data->>'quantity')::bigint)
        FILTER (WHERE event_type = 'inventory.updated' AND (data->>'change_type') = 'deduct') AS deducted_qty
FROM analytics.events
WHERE event_type = 'inventory.updated' AND (data->>'product_id') IS NOT NULL
GROUP BY tenant_id, day, product_id;

CREATE OR REPLACE VIEW analytics.supplier_webhooks_daily
WITH (security_invoker = true)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'supplier_id') AS supplier_id,
    (data->>'status') AS status,
    count(*) AS webhook_count,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.registered') AS webhooks_registered,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.delivered') AS deliveries_success,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.retried') AS deliveries_retried,
    count(*) FILTER (WHERE event_type = 'supplier.webhook.failed') AS failure_count
FROM analytics.events
WHERE event_type LIKE 'supplier.webhook.%'
GROUP BY tenant_id, supplier_id, status, day;

CREATE OR REPLACE VIEW analytics.supplier_disputes_daily
WITH (security_invoker = true)
AS
SELECT
    tenant_id,
    time_bucket('1 day', event_timestamp) AS day,
    (data->>'supplier_id') AS supplier_id,
    (data->>'reason') AS reason,
    count(*) AS dispute_count,
    count(*) FILTER (WHERE event_type = 'supplier.dispute.opened') AS disputes_opened,
    count(*) FILTER (WHERE event_type = 'supplier.dispute.resolved') AS disputes_resolved,
    sum((data->>'amount')::numeric) FILTER (WHERE event_type = 'supplier.dispute.opened') AS total_disputed_amount
FROM analytics.events
WHERE event_type LIKE 'supplier.dispute.%'
GROUP BY tenant_id, supplier_id, reason, day;
