-- Reversible Down Migration for 20260925000001_audit_remediation.sql
-- Run manually if rolling back the audit remediation migration.

SELECT remove_retention_policy('analytics.events', if_exists => TRUE);
SELECT remove_retention_policy('iot_telemetry', if_exists => TRUE);
SELECT remove_retention_policy('inventory_events', if_exists => TRUE);
SELECT remove_retention_policy('inventory_levels', if_exists => TRUE);

DROP INDEX IF EXISTS uq_supplier_inventory_tenant_sup_prod;
DROP INDEX IF EXISTS uq_commerce_credit_terms_tenant_buyer;
DROP INDEX IF EXISTS idx_security_vault_tokens_tenant_hash;
DROP INDEX IF EXISTS idx_analytics_events_tenant_ts;
DROP INDEX IF EXISTS idx_orders_tenant_created;
DROP INDEX IF EXISTS idx_customers_tenant_created;
DROP INDEX IF EXISTS idx_rfq_requests_tenant_created;
DROP INDEX IF EXISTS idx_rfq_audit_logs_tenant_rfq;

DROP TABLE IF EXISTS ai_generated_pos;
DROP TABLE IF EXISTS ai_triage_log;
DROP TABLE IF EXISTS tickets;
DROP TABLE IF EXISTS support_agents;
DROP TABLE IF EXISTS support_response_templates;
DROP TABLE IF EXISTS support_categories;
DROP TABLE IF EXISTS cart_items;
DROP TABLE IF EXISTS carts;
DROP TABLE IF EXISTS user_ml_features;
DROP TABLE IF EXISTS product_ml_features;
DROP TABLE IF EXISTS product_interactions;
DROP TABLE IF EXISTS inventory_items;
DROP TABLE IF EXISTS crm_interactions;
DROP TABLE IF EXISTS commerce_quotes;
DROP TABLE IF EXISTS security_audit_logs;
DROP TABLE IF EXISTS analytics_event_dedup;
DROP TABLE IF EXISTS outbox;
