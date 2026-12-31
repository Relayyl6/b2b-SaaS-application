-- ============================================================
-- Migration: 20260905_analytics_missing_tables
-- Purpose:   Create all tables referenced by analytics handlers
--            that were missing from previous migrations.
-- ============================================================

-- ============================================================
-- SECTION 1: CRM Tables
-- ============================================================

CREATE TABLE IF NOT EXISTS crm_net_terms_adjustments (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id           UUID NOT NULL,
    customer_id         UUID NOT NULL,
    current_terms       INT  NOT NULL,
    requested_terms     INT  NOT NULL,
    reason              TEXT NOT NULL,
    justification       TEXT,
    supporting_docs     JSONB NOT NULL DEFAULT '[]',
    status              VARCHAR(32) NOT NULL DEFAULT 'pending',
    approval_status     VARCHAR(32) NOT NULL DEFAULT 'pending',
    review_required     BOOLEAN NOT NULL DEFAULT TRUE,
    created_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at          TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_net_terms_tenant   ON crm_net_terms_adjustments (tenant_id);
CREATE INDEX IF NOT EXISTS idx_crm_net_terms_customer ON crm_net_terms_adjustments (customer_id);
CREATE INDEX IF NOT EXISTS idx_crm_net_terms_status   ON crm_net_terms_adjustments (status);

CREATE TABLE IF NOT EXISTS crm_wallet_transactions (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL,
    customer_id UUID NOT NULL,
    amount      BIGINT NOT NULL,
    currency    VARCHAR(8) NOT NULL DEFAULT 'USD',
    reason      TEXT NOT NULL,
    reference   TEXT,
    status      VARCHAR(32) NOT NULL DEFAULT 'active',
    expires_at  TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_wallet_tenant   ON crm_wallet_transactions (tenant_id);
CREATE INDEX IF NOT EXISTS idx_crm_wallet_customer ON crm_wallet_transactions (customer_id, status);
CREATE INDEX IF NOT EXISTS idx_crm_wallet_expires  ON crm_wallet_transactions (expires_at);

CREATE TABLE IF NOT EXISTS crm_lead_scores (
    tenant_id       UUID NOT NULL,
    user_id         UUID NOT NULL,
    score           DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    probability     DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    status          VARCHAR(32) NOT NULL DEFAULT 'cold',
    components      JSONB NOT NULL DEFAULT '{}',
    recommendations JSONB NOT NULL DEFAULT '[]',
    generated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, user_id)
);
CREATE INDEX IF NOT EXISTS idx_crm_lead_scores_score ON crm_lead_scores (tenant_id, score DESC);

CREATE TABLE IF NOT EXISTS crm_contract_alerts (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id               UUID NOT NULL,
    contract_id             UUID NOT NULL,
    alert_type              VARCHAR(64) NOT NULL,
    threshold               DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    notification_channels   JSONB NOT NULL DEFAULT '[]',
    frequency               VARCHAR(32) NOT NULL DEFAULT 'daily',
    is_active               BOOLEAN NOT NULL DEFAULT TRUE,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_contract_alerts_tenant   ON crm_contract_alerts (tenant_id);
CREATE INDEX IF NOT EXISTS idx_crm_contract_alerts_contract ON crm_contract_alerts (contract_id);
CREATE INDEX IF NOT EXISTS idx_crm_contract_alerts_active   ON crm_contract_alerts (is_active);

CREATE TABLE IF NOT EXISTS crm_alert_monitoring (
    alert_id     UUID PRIMARY KEY,
    last_checked TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    status       VARCHAR(32) NOT NULL DEFAULT 'active',
    config       JSONB NOT NULL DEFAULT '{}'
);

CREATE TABLE IF NOT EXISTS crm_cart_recoveries (
    id                      UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id               UUID NOT NULL,
    cart_id                 UUID NOT NULL,
    customer_id             UUID NOT NULL,
    total_amount            BIGINT NOT NULL DEFAULT 0,
    item_count              BIGINT NOT NULL DEFAULT 0,
    recovery_type           VARCHAR(64) NOT NULL DEFAULT 'email',
    discount_percentage     DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    status                  VARCHAR(32) NOT NULL DEFAULT 'pending',
    scheduled_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    email_sent_at           TIMESTAMPTZ,
    follow_up_scheduled_at  TIMESTAMPTZ,
    created_at              TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_cart_recoveries_tenant   ON crm_cart_recoveries (tenant_id);
CREATE INDEX IF NOT EXISTS idx_crm_cart_recoveries_cart     ON crm_cart_recoveries (cart_id);
CREATE INDEX IF NOT EXISTS idx_crm_cart_recoveries_customer ON crm_cart_recoveries (customer_id);
CREATE INDEX IF NOT EXISTS idx_crm_cart_recoveries_status   ON crm_cart_recoveries (status);

CREATE TABLE IF NOT EXISTS crm_csat_surveys (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL,
    customer_id UUID NOT NULL,
    score       DOUBLE PRECISION NOT NULL CHECK (score BETWEEN 0 AND 10),
    feedback    TEXT,
    category    VARCHAR(128) NOT NULL DEFAULT 'general',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_csat_surveys_tenant   ON crm_csat_surveys (tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_crm_csat_surveys_customer ON crm_csat_surveys (customer_id);

-- ============================================================
-- SECTION 2: Growth / Campaign Tables
-- ============================================================

CREATE TABLE IF NOT EXISTS growth_campaigns (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id         UUID NOT NULL,
    campaign_name     TEXT NOT NULL,
    campaign_type     VARCHAR(64) NOT NULL,
    target_audience   JSONB NOT NULL DEFAULT '[]',
    budget            DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    projected_reach   BIGINT NOT NULL DEFAULT 0,
    start_date        TIMESTAMPTZ NOT NULL,
    end_date          TIMESTAMPTZ NOT NULL,
    channels          JSONB NOT NULL DEFAULT '[]',
    content           TEXT,
    goals             JSONB NOT NULL DEFAULT '{}',
    status            VARCHAR(32) NOT NULL DEFAULT 'planned',
    created_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_growth_campaigns_tenant ON growth_campaigns (tenant_id);
CREATE INDEX IF NOT EXISTS idx_growth_campaigns_status ON growth_campaigns (status);

CREATE TABLE IF NOT EXISTS growth_campaign_tasks (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    campaign_id UUID NOT NULL REFERENCES growth_campaigns (id) ON DELETE CASCADE,
    task_name   VARCHAR(128) NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    status      VARCHAR(32) NOT NULL DEFAULT 'pending',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_growth_campaign_tasks_campaign ON growth_campaign_tasks (campaign_id);

-- ============================================================
-- SECTION 3: Catalog Partitioning / Personalisation Tables
-- ============================================================

CREATE TABLE IF NOT EXISTS catalog_partitioning_jobs (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id       UUID NOT NULL,
    table_name      VARCHAR(128) NOT NULL,
    partition_key   VARCHAR(128) NOT NULL,
    strategy        VARCHAR(64) NOT NULL DEFAULT 'hash',
    partitions      INT NOT NULL DEFAULT 4,
    retention_days  INT NOT NULL DEFAULT 90,
    status          VARCHAR(32) NOT NULL DEFAULT 'pending',
    error_message   TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at    TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_catalog_partition_jobs_tenant ON catalog_partitioning_jobs (tenant_id);
CREATE INDEX IF NOT EXISTS idx_catalog_partition_jobs_status ON catalog_partitioning_jobs (status);

CREATE TABLE IF NOT EXISTS catalog_partition_metadata (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id           UUID NOT NULL REFERENCES catalog_partitioning_jobs (id) ON DELETE CASCADE,
    partition_name   VARCHAR(255) NOT NULL,
    partition_number INT NOT NULL,
    status           VARCHAR(32) NOT NULL DEFAULT 'created',
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_partition_meta_job ON catalog_partition_metadata (job_id);

CREATE TABLE IF NOT EXISTS catalog_personalized_indexes (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL,
    buyer_group VARCHAR(255) NOT NULL,
    algorithm   VARCHAR(128) NOT NULL DEFAULT 'collaborative_filtering',
    status      VARCHAR(32) NOT NULL DEFAULT 'active',
    item_count  BIGINT NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_pers_indexes_tenant ON catalog_personalized_indexes (tenant_id, buyer_group);
CREATE INDEX IF NOT EXISTS idx_catalog_pers_indexes_status ON catalog_personalized_indexes (status);

CREATE TABLE IF NOT EXISTS catalog_personalized_items (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    index_id   UUID NOT NULL REFERENCES catalog_personalized_indexes (id) ON DELETE CASCADE,
    product_id UUID NOT NULL,
    score      DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    rank       INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_catalog_pers_items_index   ON catalog_personalized_items (index_id, rank);
CREATE INDEX IF NOT EXISTS idx_catalog_pers_items_product ON catalog_personalized_items (product_id);

-- ============================================================
-- SECTION 4: Extend neural_render_jobs with missing columns
-- ============================================================



CREATE TABLE IF NOT EXISTS neural_render_job_history (
    id                   UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    job_id               UUID NOT NULL,
    status               VARCHAR(32) NOT NULL,
    status_change_reason TEXT NOT NULL DEFAULT '',
    metadata             JSONB,
    created_at           TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_neural_render_history_job ON neural_render_job_history (job_id, created_at DESC);

-- ============================================================
-- SECTION 5: Cross-Service Read-Model Tables
-- ============================================================

CREATE TABLE IF NOT EXISTS customers (
    id                    UUID PRIMARY KEY,
    tenant_id             UUID NOT NULL,
    name                  VARCHAR(255) NOT NULL,
    email                 VARCHAR(320) NOT NULL,
    credit_limit          BIGINT NOT NULL DEFAULT 0,
    current_terms         INT NOT NULL DEFAULT 30,
    total_spent           BIGINT NOT NULL DEFAULT 0,
    payment_history_score DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    account_age_days      BIGINT NOT NULL DEFAULT 0,
    risk_rating           VARCHAR(32) NOT NULL DEFAULT 'low',
    created_at            TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at            TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'customers' AND column_name = 'tenant_id') THEN
        CREATE INDEX IF NOT EXISTS idx_customers_tenant ON customers (tenant_id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'customers' AND column_name = 'email') THEN
        CREATE INDEX IF NOT EXISTS idx_customers_email ON customers (email);
    END IF;
END
$$;

CREATE TABLE IF NOT EXISTS orders (
    id          UUID PRIMARY KEY,
    tenant_id   UUID NOT NULL,
    user_id     UUID,
    supplier_id UUID,
    product_id  UUID,
    items       JSONB NOT NULL DEFAULT '[]',
    qty         INT NOT NULL DEFAULT 0,
    status      VARCHAR(64) NOT NULL DEFAULT 'pending',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_orders_tenant  ON orders (tenant_id);
CREATE INDEX IF NOT EXISTS idx_orders_user    ON orders (user_id);
CREATE INDEX IF NOT EXISTS idx_orders_status  ON orders (status);
CREATE INDEX IF NOT EXISTS idx_orders_created ON orders (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS order_items (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id   UUID NOT NULL REFERENCES orders (id) ON DELETE CASCADE,
    product_id UUID NOT NULL,
    sku        VARCHAR(255),
    qty        INT NOT NULL DEFAULT 1,
    unit_price BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_order_items_order   ON order_items (order_id);
CREATE INDEX IF NOT EXISTS idx_order_items_product ON order_items (product_id);
CREATE INDEX IF NOT EXISTS idx_order_items_sku     ON order_items (sku);

CREATE TABLE IF NOT EXISTS products (
    id          UUID PRIMARY KEY,
    tenant_id   UUID NOT NULL,
    sku         VARCHAR(255),
    name        VARCHAR(512) NOT NULL,
    description TEXT,
    image_url   TEXT,
    category_id UUID,
    metadata    JSONB,
    deleted_at  TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_products_tenant   ON products (tenant_id);
CREATE INDEX IF NOT EXISTS idx_products_sku      ON products (sku);
DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='products' AND column_name='category_id') THEN CREATE INDEX IF NOT EXISTS idx_products_category ON products (category_id); END IF; END $$;

CREATE TABLE IF NOT EXISTS categories (
    id        UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name      VARCHAR(255) NOT NULL,
    parent_id UUID REFERENCES categories (id)
);
CREATE INDEX IF NOT EXISTS idx_categories_tenant ON categories (tenant_id);

CREATE TABLE IF NOT EXISTS supplier_inventory (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id   UUID NOT NULL,
    supplier_id UUID NOT NULL,
    product_id  UUID NOT NULL,
    qty_on_hand INT NOT NULL DEFAULT 0,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='supplier_inventory' AND column_name='tenant_id') THEN CREATE INDEX IF NOT EXISTS idx_supplier_inv_tenant ON supplier_inventory (tenant_id); END IF; END $$;
CREATE INDEX IF NOT EXISTS idx_supplier_inv_supplier ON supplier_inventory (supplier_id);
DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='supplier_inventory' AND column_name='product_id') THEN CREATE INDEX IF NOT EXISTS idx_supplier_inv_product ON supplier_inventory (product_id); END IF; END $$;

-- Demo seed data removed from production schema migration (use dev seed scripts instead).
