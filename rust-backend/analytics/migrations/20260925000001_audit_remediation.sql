-- ============================================================================
-- Analytics Audit Remediation Migration (AUD-01, AUD-10, AUD-11, AUD-25, AUD-26)
-- ============================================================================
-- 1. Creates missing tables referenced by Rust handlers/workers.
-- 2. Reconciles column drift across shadowed/evolved tables.
-- 3. Enforces tenant-scoped composite UNIQUE constraints & hot-path indexes.
-- 4. Enables AND FORCES Row-Level Security (USING + WITH CHECK) across EVERY
--    multi-tenant table in `public` and `analytics` schemas.
-- 5. Configures TimescaleDB retention policies & least-privilege `analytics_app` grants.
-- ============================================================================

CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS vector;

-- ----------------------------------------------------------------------------
-- 1. Missing Tables Referenced by Codebase
-- ----------------------------------------------------------------------------

-- Active tenant directory (UUID-only, no PII/tenant data) so background sweepers
-- and the outbox worker iterate tenants strictly inside per-tenant FORCE RLS transactions.
CREATE TABLE IF NOT EXISTS analytics_active_tenants (
    id UUID PRIMARY KEY,
    last_seen_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Transactional Outbox (aligned with platform::streams::insert_outbox_event & outbox worker)
CREATE TABLE IF NOT EXISTS outbox (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    event_type VARCHAR(128) NOT NULL,
    payload JSONB NOT NULL,
    published BOOLEAN NOT NULL DEFAULT false,
    retries INT NOT NULL DEFAULT 0,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    published_at TIMESTAMPTZ
);
ALTER TABLE outbox ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE outbox ADD COLUMN IF NOT EXISTS published BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE outbox ADD COLUMN IF NOT EXISTS retries INT NOT NULL DEFAULT 0;
ALTER TABLE outbox ADD COLUMN IF NOT EXISTS last_error TEXT;
ALTER TABLE outbox ADD COLUMN IF NOT EXISTS published_at TIMESTAMPTZ;
CREATE INDEX IF NOT EXISTS idx_outbox_unpublished ON outbox (published, created_at ASC) WHERE published = false;
CREATE INDEX IF NOT EXISTS idx_outbox_tenant_created ON outbox (tenant_id, created_at DESC);

-- Per-tenant atomic event ingestion deduplication table (AUD-04)
CREATE TABLE IF NOT EXISTS analytics_event_dedup (
    tenant_id UUID NOT NULL,
    source_event_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    processed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, source_event_id)
);
CREATE INDEX IF NOT EXISTS idx_analytics_event_dedup_processed ON analytics_event_dedup (processed_at);

-- Append-only Security Audit Log (AUD-27)
CREATE TABLE IF NOT EXISTS security_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    actor_user_id UUID,
    auth_method VARCHAR(32) NOT NULL DEFAULT 'unknown',
    action VARCHAR(128) NOT NULL,
    resource_type VARCHAR(128) NOT NULL,
    resource_id TEXT NOT NULL,
    details JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE security_audit_logs ADD COLUMN IF NOT EXISTS auth_method VARCHAR(32) NOT NULL DEFAULT 'unknown';
CREATE INDEX IF NOT EXISTS idx_security_audit_logs_tenant_ts ON security_audit_logs (tenant_id, created_at DESC);

-- Commerce Quotes (AUD-11)
CREATE TABLE IF NOT EXISTS commerce_quotes (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rfq_id VARCHAR(64),
    buyer_id VARCHAR(128),
    supplier_id VARCHAR(128),
    line_items JSONB NOT NULL DEFAULT '[]'::jsonb,
    total_amount NUMERIC(15, 2) NOT NULL DEFAULT 0,
    currency VARCHAR(16) NOT NULL DEFAULT 'USD',
    status VARCHAR(32) NOT NULL DEFAULT 'pending',
    notes TEXT,
    valid_until TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_commerce_quotes_tenant_created ON commerce_quotes (tenant_id, created_at DESC);

-- CRM Interactions (referenced by crm_handlers & lead_scoring)
CREATE TABLE IF NOT EXISTS crm_interactions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id VARCHAR(64),
    contact_id VARCHAR(64),
    company_domain VARCHAR(255),
    type VARCHAR(64) NOT NULL DEFAULT 'interaction',
    channel VARCHAR(64) NOT NULL DEFAULT 'email',
    summary TEXT,
    sentiment_score DOUBLE PRECISION,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_interactions_tenant_created ON crm_interactions (tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_crm_interactions_tenant_domain ON crm_interactions (tenant_id, company_domain);

-- Inventory Items read model (referenced by procurement_handlers)
CREATE TABLE IF NOT EXISTS inventory_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    sku VARCHAR(255),
    warehouse_id UUID,
    quantity INT NOT NULL DEFAULT 0,
    reorder_point INT NOT NULL DEFAULT 10,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (tenant_id, product_id)
);
CREATE INDEX IF NOT EXISTS idx_inventory_items_tenant ON inventory_items (tenant_id);

-- Product Interactions & ML Feature tables (referenced by recommendations.rs)
CREATE TABLE IF NOT EXISTS product_interactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    product_id UUID NOT NULL,
    interaction_type VARCHAR(64) NOT NULL DEFAULT 'view',
    engagement_score DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_product_interactions_tenant_prod ON product_interactions (tenant_id, product_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_product_interactions_tenant_user ON product_interactions (tenant_id, user_id);

CREATE TABLE IF NOT EXISTS product_ml_features (
    product_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    feature_vector vector(384),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (product_id, tenant_id)
);
CREATE INDEX IF NOT EXISTS idx_product_ml_features_tenant ON product_ml_features (tenant_id);

CREATE TABLE IF NOT EXISTS user_ml_features (
    user_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    feature_vector vector(384),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, tenant_id)
);
CREATE INDEX IF NOT EXISTS idx_user_ml_features_tenant ON user_ml_features (tenant_id);

-- Carts & Cart Items (referenced by ai_handlers.rs)
CREATE TABLE IF NOT EXISTS carts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    user_id UUID,
    status VARCHAR(32) NOT NULL DEFAULT 'active',
    total_amount NUMERIC(15, 2) NOT NULL DEFAULT 0,
    abandoned_at TIMESTAMPTZ,
    recovered_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_carts_tenant_status ON carts (tenant_id, status);

CREATE TABLE IF NOT EXISTS cart_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL,
    product_id UUID NOT NULL,
    quantity INT NOT NULL DEFAULT 1,
    unit_price NUMERIC(15, 2) NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_cart_items_tenant_cart ON cart_items (tenant_id, cart_id);

-- Support Triage tables (referenced by support_handlers.rs)
CREATE TABLE IF NOT EXISTS support_categories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    name VARCHAR(255) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    sub_categories TEXT[] NOT NULL DEFAULT ARRAY[]::text[],
    assigned_team VARCHAR(128) NOT NULL DEFAULT 'support',
    priority VARCHAR(32) NOT NULL DEFAULT 'medium',
    keywords TEXT[] NOT NULL DEFAULT ARRAY[]::text[],
    sla_hours INT NOT NULL DEFAULT 24,
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_support_categories_tenant ON support_categories (tenant_id) WHERE active = true;

CREATE TABLE IF NOT EXISTS support_response_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    category_id UUID NOT NULL,
    template_content TEXT NOT NULL,
    priority INT NOT NULL DEFAULT 0,
    active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_support_templates_tenant_cat ON support_response_templates (tenant_id, category_id);

CREATE TABLE IF NOT EXISTS support_agents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    team VARCHAR(128) NOT NULL DEFAULT 'support',
    available BOOLEAN NOT NULL DEFAULT true,
    active BOOLEAN NOT NULL DEFAULT true,
    max_open_tickets INT NOT NULL DEFAULT 25,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
ALTER TABLE support_agents ADD COLUMN IF NOT EXISTS available BOOLEAN NOT NULL DEFAULT true;
ALTER TABLE support_agents ADD COLUMN IF NOT EXISTS active BOOLEAN NOT NULL DEFAULT true;
ALTER TABLE support_agents ADD COLUMN IF NOT EXISTS max_open_tickets INT NOT NULL DEFAULT 25;
CREATE INDEX IF NOT EXISTS idx_support_agents_tenant_team ON support_agents (tenant_id, team);

CREATE TABLE IF NOT EXISTS tickets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    customer_id UUID,
    body TEXT,
    category VARCHAR(128),
    sub_category VARCHAR(128),
    priority VARCHAR(32) NOT NULL DEFAULT 'medium',
    assigned_team VARCHAR(128),
    assigned_agent TEXT,
    status VARCHAR(32) NOT NULL DEFAULT 'open',
    sla_deadline TIMESTAMPTZ,
    sentiment_score DOUBLE PRECISION,
    satisfaction_score DOUBLE PRECISION,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_tickets_tenant_status ON tickets (tenant_id, status, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_triage_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    ticket_id UUID NOT NULL,
    category VARCHAR(128),
    confidence DOUBLE PRECISION,
    sentiment_score DOUBLE PRECISION,
    satisfaction_score DOUBLE PRECISION,
    assigned_team VARCHAR(128),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_ai_triage_log_tenant_created ON ai_triage_log (tenant_id, created_at DESC);

-- AI Generated Purchase Orders (reconcile extra columns)
ALTER TABLE ai_generated_pos ADD COLUMN IF NOT EXISTS product_id UUID;
ALTER TABLE ai_generated_pos ADD COLUMN IF NOT EXISTS suggested_quantity INT NOT NULL DEFAULT 0;
ALTER TABLE ai_generated_pos ADD COLUMN IF NOT EXISTS estimated_cost NUMERIC(15, 2);
ALTER TABLE ai_generated_pos ADD COLUMN IF NOT EXISTS reasoning TEXT;
CREATE INDEX IF NOT EXISTS idx_ai_generated_pos_tenant_status ON ai_generated_pos (tenant_id, status);

-- ----------------------------------------------------------------------------
-- 2. Reconcile Column Drift Across Existing Tables (AUD-11)
-- ----------------------------------------------------------------------------

ALTER TABLE analytics.events ADD COLUMN IF NOT EXISTS source_event_id UUID;
ALTER TABLE analytics.events ADD COLUMN IF NOT EXISTS source_service VARCHAR(64) NOT NULL DEFAULT 'analytics';
ALTER TABLE analytics.events ADD COLUMN IF NOT EXISTS correlation_id UUID;
CREATE INDEX IF NOT EXISTS idx_analytics_events_tenant_type_ts
    ON analytics.events (tenant_id, event_type, event_timestamp DESC);
ALTER TABLE orders ADD COLUMN IF NOT EXISTS supplier_id UUID;
ALTER TABLE orders ADD COLUMN IF NOT EXISTS delivered_at TIMESTAMPTZ;
ALTER TABLE orders ADD COLUMN IF NOT EXISTS payment_method VARCHAR(64);
ALTER TABLE orders ADD COLUMN IF NOT EXISTS rating DOUBLE PRECISION;
ALTER TABLE products ADD COLUMN IF NOT EXISTS price NUMERIC(15, 2) DEFAULT 0;
ALTER TABLE products ADD COLUMN IF NOT EXISTS cost_price NUMERIC(15, 2) DEFAULT 0;
ALTER TABLE products ADD COLUMN IF NOT EXISTS category_id UUID;
ALTER TABLE products ADD COLUMN IF NOT EXISTS unit_price_cents BIGINT NOT NULL DEFAULT 0;
ALTER TABLE products ADD COLUMN IF NOT EXISTS supplier_id UUID;
ALTER TABLE products ADD COLUMN IF NOT EXISTS category VARCHAR(255);
ALTER TABLE inventory_items ADD COLUMN IF NOT EXISTS quantity_on_hand INT NOT NULL DEFAULT 0;
ALTER TABLE inventory_items ADD COLUMN IF NOT EXISTS reorder_quantity INT NOT NULL DEFAULT 50;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS company_domain VARCHAR(255);
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS conversion_probability DOUBLE PRECISION;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS recommendation VARCHAR(64);
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS scoring_factors JSONB;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE security_vault_tokens ADD COLUMN IF NOT EXISTS token_hash VARCHAR(128);
ALTER TABLE IF EXISTS pii_vault ADD COLUMN IF NOT EXISTS user_id UUID;
CREATE INDEX IF NOT EXISTS idx_pii_vault_tenant_user ON pii_vault (tenant_id, user_id) WHERE user_id IS NOT NULL;

-- 2b. Reconcile schema drift discovered by live-DB E2E audit across restored ML/CRM/Catalog engines,
--     webhooks, abandonment, support triage & reporting.
CREATE TABLE IF NOT EXISTS abandonment_discounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL,
    discount_code VARCHAR(64) NOT NULL,
    discount_percentage DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    expires_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS abandonment_action_queue (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL,
    action_type VARCHAR(64) NOT NULL,
    discount_code VARCHAR(64),
    discount_percentage DOUBLE PRECISION,
    channel VARCHAR(32) NOT NULL DEFAULT 'email',
    message_template TEXT,
    scheduled_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status VARCHAR(32) NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS support_tickets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    customer_id UUID NOT NULL,
    status VARCHAR(32) NOT NULL DEFAULT 'open',
    subject TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE TABLE IF NOT EXISTS supplier_contracts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    supplier_id UUID,
    title TEXT,
    end_date TIMESTAMPTZ,
    status VARCHAR(32) NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE analytics_webhook_deliveries ADD COLUMN IF NOT EXISTS status VARCHAR(32) NOT NULL DEFAULT 'queued';
ALTER TABLE analytics_webhook_deliveries ADD COLUMN IF NOT EXISTS response_code INT;
ALTER TABLE analytics_webhook_deliveries ALTER COLUMN status_code DROP NOT NULL;

ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS discount_code VARCHAR(64);
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS discount_percentage DOUBLE PRECISION;
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS channel VARCHAR(32);
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS priority VARCHAR(32);
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS delay_minutes INT;
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS confidence DOUBLE PRECISION;
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS recovery_probability DOUBLE PRECISION;
ALTER TABLE ai_abandonment_actions ADD COLUMN IF NOT EXISTS customer_segment VARCHAR(64);

ALTER TABLE ai_search_queries ADD COLUMN IF NOT EXISTS result_count INT NOT NULL DEFAULT 0;
ALTER TABLE ai_search_queries ADD COLUMN IF NOT EXISTS execution_time_ms BIGINT NOT NULL DEFAULT 0;

ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS customer_id UUID;
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS price_min NUMERIC(15, 2);
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS price_max NUMERIC(15, 2);
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS pricing_strategy VARCHAR(64);
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS factors_considered JSONB DEFAULT '{}'::jsonb;
ALTER TABLE ai_pricing_recommendations ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS risk_level VARCHAR(32);
ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS risk_factors JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS confidence DOUBLE PRECISION;
ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS investigation_needed BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS recommendations JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_fraud_scores ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

ALTER TABLE ai_churn_predictions ADD COLUMN IF NOT EXISTS risk_level VARCHAR(32);
ALTER TABLE ai_churn_predictions ADD COLUMN IF NOT EXISTS risk_factors JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_churn_predictions ADD COLUMN IF NOT EXISTS confidence DOUBLE PRECISION;
ALTER TABLE ai_churn_predictions ADD COLUMN IF NOT EXISTS recommendations JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_churn_predictions ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS product_id UUID;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS predicted_category VARCHAR(128);
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS confidence DOUBLE PRECISION;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS attributes JSONB DEFAULT '{}'::jsonb;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS tags JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS issues JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS recommendations JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_image_scores ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();

ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS lead_id UUID;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS lead_score DOUBLE PRECISION;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS probability DOUBLE PRECISION;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS score_components JSONB DEFAULT '{}'::jsonb;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS qualification_status VARCHAR(64);
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS recommendations JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS model_version VARCHAR(64);
ALTER TABLE ai_lead_scores ADD COLUMN IF NOT EXISTS generated_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
ALTER TABLE ai_lead_scores ALTER COLUMN score DROP NOT NULL;
ALTER TABLE ai_lead_scores ALTER COLUMN lead_id DROP NOT NULL;

-- Full composite UNIQUE indexes for ON CONFLICT clauses (must run AFTER all column additions above)
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_lead_scores_tenant_domain
    ON ai_lead_scores (tenant_id, company_domain);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_lead_scores_tenant_lead
    ON ai_lead_scores (tenant_id, lead_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_fraud_scores_tenant_order
    ON ai_fraud_scores (tenant_id, order_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_churn_predictions_tenant_company
    ON ai_churn_predictions (tenant_id, company_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_ai_image_scores_tenant_url
    ON ai_image_scores (tenant_id, image_url);
CREATE UNIQUE INDEX IF NOT EXISTS uq_crm_lead_scores_tenant_user
    ON crm_lead_scores (tenant_id, user_id);

ALTER TABLE ai_watchdog_logs ADD COLUMN IF NOT EXISTS tenant_id UUID;

ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS sub_category VARCHAR(128);
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS assigned_team VARCHAR(128);
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS confidence DOUBLE PRECISION;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS suggested_response TEXT;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS matched_keywords JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS sentiment_type VARCHAR(64);
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS sentiment_score DOUBLE PRECISION;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS sentiment_confidence DOUBLE PRECISION;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS key_emotions JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS satisfaction_level VARCHAR(64);
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS satisfaction_score DOUBLE PRECISION;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS satisfaction_factors JSONB DEFAULT '[]'::jsonb;
ALTER TABLE ai_ticket_triage ADD COLUMN IF NOT EXISTS model_version VARCHAR(64);

ALTER TABLE ai_triage_log ADD COLUMN IF NOT EXISTS action VARCHAR(128);
ALTER TABLE ai_triage_log ADD COLUMN IF NOT EXISTS details JSONB DEFAULT '{}'::jsonb;

ALTER TABLE ai_inventory_forecasts ALTER COLUMN model_version TYPE VARCHAR(64);
ALTER TABLE ai_demand_forecasts ALTER COLUMN model_version TYPE VARCHAR(64);
ALTER TABLE ai_pricing_recommendations ALTER COLUMN model_version TYPE VARCHAR(64);
ALTER TABLE ai_fraud_scores ALTER COLUMN model_version TYPE VARCHAR(64);
ALTER TABLE ai_churn_predictions ALTER COLUMN model_version TYPE VARCHAR(64);
ALTER TABLE ai_image_scores ALTER COLUMN model_version TYPE VARCHAR(64);

ALTER TABLE report_generation_tasks ADD COLUMN IF NOT EXISTS report_id UUID;
ALTER TABLE report_generation_tasks ADD COLUMN IF NOT EXISTS status VARCHAR(32) NOT NULL DEFAULT 'pending';
ALTER TABLE report_generation_tasks ALTER COLUMN report_type DROP NOT NULL;
ALTER TABLE rfq_audit_logs ADD COLUMN IF NOT EXISTS tenant_id UUID;

-- Backfill rfq_audit_logs.tenant_id from parent rfq_requests where missing
UPDATE rfq_audit_logs ral
SET tenant_id = r.tenant_id
FROM rfq_requests r
WHERE ral.rfq_id = r.id AND ral.tenant_id IS NULL;

-- ----------------------------------------------------------------------------
-- 3. Tenant-Scoped Unique Constraints & Hot-Path Indexes (AUD-10, AUD-11)
-- ----------------------------------------------------------------------------

ALTER TABLE supplier_inventory ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE supplier_inventory ADD COLUMN IF NOT EXISTS product_id UUID;
ALTER TABLE supplier_inventory ADD COLUMN IF NOT EXISTS qty_on_hand INT NOT NULL DEFAULT 0;

ALTER TABLE supplier_contracts ADD COLUMN IF NOT EXISTS tenant_id UUID;
ALTER TABLE supplier_contracts ADD COLUMN IF NOT EXISTS title TEXT;
ALTER TABLE supplier_contracts ADD COLUMN IF NOT EXISTS end_date TIMESTAMPTZ;
ALTER TABLE supplier_contracts ADD COLUMN IF NOT EXISTS status VARCHAR(32) NOT NULL DEFAULT 'active';

ALTER TABLE support_tickets ADD COLUMN IF NOT EXISTS tenant_id UUID;

CREATE UNIQUE INDEX IF NOT EXISTS uq_supplier_inventory_tenant_sup_prod
    ON supplier_inventory (tenant_id, supplier_id, product_id);

CREATE UNIQUE INDEX IF NOT EXISTS uq_commerce_credit_terms_tenant_buyer
    ON commerce_credit_terms (tenant_id, buyer_id);

CREATE INDEX IF NOT EXISTS idx_security_vault_tokens_tenant_hash
    ON security_vault_tokens (tenant_id, token_hash) WHERE token_hash IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_analytics_events_tenant_ts
    ON analytics.events (tenant_id, event_timestamp DESC);

CREATE INDEX IF NOT EXISTS idx_orders_tenant_created
    ON orders (tenant_id, created_at DESC);

DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'customers' AND column_name = 'tenant_id') THEN
        CREATE INDEX IF NOT EXISTS idx_customers_tenant_created
            ON customers (tenant_id, created_at DESC);
    END IF;
END
$$;

CREATE INDEX IF NOT EXISTS idx_rfq_requests_tenant_created
    ON rfq_requests (tenant_id, created_at DESC);

CREATE INDEX IF NOT EXISTS idx_rfq_audit_logs_tenant_rfq
    ON rfq_audit_logs (tenant_id, rfq_id, created_at DESC);

-- ----------------------------------------------------------------------------
-- 4. Enable AND FORCE Row-Level Security Across ALL Multi-Tenant Tables (AUD-01)
-- ----------------------------------------------------------------------------
-- Uses NULLIF(..., '')::uuid so unset/empty GUC fails closed (returns NULL -> 0 rows)
-- instead of raising a cast error or leaking rows.

DO $$
DECLARE
    rec RECORD;
    pol RECORD;
BEGIN
    FOR rec IN
        SELECT c.table_schema, c.table_name
        FROM information_schema.columns c
        JOIN information_schema.tables t
          ON t.table_schema = c.table_schema
         AND t.table_name = c.table_name
        WHERE c.column_name = 'tenant_id'
          AND c.data_type = 'uuid'
          AND t.table_type = 'BASE TABLE'
          AND c.table_schema IN ('public', 'analytics')
          AND c.table_name NOT LIKE '_timescaledb%'
          AND c.table_name <> '_sqlx_migrations'
    LOOP
        EXECUTE format(
            'ALTER TABLE %I.%I ENABLE ROW LEVEL SECURITY',
            rec.table_schema, rec.table_name
        );
        EXECUTE format(
            'ALTER TABLE %I.%I FORCE ROW LEVEL SECURITY',
            rec.table_schema, rec.table_name
        );
        -- Drop all legacy permissive policies so only the single fail-closed policy applies
        FOR pol IN
            SELECT policyname
            FROM pg_policies
            WHERE schemaname = rec.table_schema
              AND tablename = rec.table_name
        LOOP
            EXECUTE format(
                'DROP POLICY IF EXISTS %I ON %I.%I',
                pol.policyname, rec.table_schema, rec.table_name
            );
        END LOOP;
        EXECUTE format(
            'CREATE POLICY tenant_isolation_policy ON %I.%I FOR ALL ' ||
            'USING (tenant_id = NULLIF(current_setting(''app.current_tenant_id'', true), '''')::uuid) ' ||
            'WITH CHECK (tenant_id = NULLIF(current_setting(''app.current_tenant_id'', true), '''')::uuid)',
            rec.table_schema, rec.table_name
        );
    END LOOP;
END
$$;

-- ----------------------------------------------------------------------------
-- 5. TimescaleDB Retention Policies (AUD-25)
--    Applied automatically on TimescaleDB Community/TSL; gracefully skipped on Apache-2.0 builds.
-- ----------------------------------------------------------------------------
DO $$
BEGIN
    PERFORM add_retention_policy('analytics.events', INTERVAL '365 days', if_not_exists => TRUE);
    PERFORM add_retention_policy('iot_telemetry', INTERVAL '90 days', if_not_exists => TRUE);
    PERFORM add_retention_policy('inventory_events', INTERVAL '365 days', if_not_exists => TRUE);
    PERFORM add_retention_policy('inventory_levels', INTERVAL '365 days', if_not_exists => TRUE);
EXCEPTION
    WHEN feature_not_supported THEN
        RAISE NOTICE 'TimescaleDB add_retention_policy skipped (Apache-2.0 license build)';
END
$$;

-- ----------------------------------------------------------------------------
-- 6. Least-Privilege Runtime Grants for analytics_app (if role exists)
-- ----------------------------------------------------------------------------
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'analytics_app') THEN
        GRANT USAGE ON SCHEMA public, analytics TO analytics_app;
        GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO analytics_app;
        GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA analytics TO analytics_app;
        GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA public TO analytics_app;
        GRANT USAGE, SELECT ON ALL SEQUENCES IN SCHEMA analytics TO analytics_app;
        -- Append-only enforcement on security_audit_logs
        REVOKE UPDATE, DELETE, TRUNCATE ON security_audit_logs FROM analytics_app;
    END IF;
END
$$;
