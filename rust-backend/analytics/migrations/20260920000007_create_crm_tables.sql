-- Migration: 20260920000007_create_crm_tables.sql
-- Description: Central schema definition for Enterprise CRM & Growth Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- 1. Leads Table
CREATE TABLE IF NOT EXISTS crm_leads (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    email TEXT NOT NULL,
    company TEXT,
    source TEXT NOT NULL DEFAULT 'website',
    status TEXT NOT NULL DEFAULT 'new',
    score INT,
    intent_signals JSONB NOT NULL DEFAULT '[]'::jsonb,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_leads_tenant ON crm_leads (tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_crm_leads_email ON crm_leads (tenant_id, email);
ALTER TABLE crm_leads ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_leads ON crm_leads
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 2. Accounts Table
CREATE TABLE IF NOT EXISTS crm_accounts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    industry TEXT,
    domain TEXT,
    parent_id VARCHAR(64),
    status TEXT NOT NULL DEFAULT 'active',
    preferences JSONB NOT NULL DEFAULT '{}'::jsonb,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_accounts_tenant ON crm_accounts (tenant_id, name);
CREATE INDEX IF NOT EXISTS idx_crm_accounts_parent ON crm_accounts (tenant_id, parent_id);
ALTER TABLE crm_accounts ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_accounts ON crm_accounts
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 3. Net Terms Table
CREATE TABLE IF NOT EXISTS crm_net_terms (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id VARCHAR(64) NOT NULL,
    credit_limit NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    term_days INT NOT NULL DEFAULT 30,
    grace_period_days INT NOT NULL DEFAULT 5,
    status TEXT NOT NULL DEFAULT 'approved',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_net_terms_tenant ON crm_net_terms (tenant_id, account_id);
ALTER TABLE crm_net_terms ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_net_terms ON crm_net_terms
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 4. Wallets Table
CREATE TABLE IF NOT EXISTS crm_wallets (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id VARCHAR(64) NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    balance NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    credit_limit NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'active',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_wallets_tenant ON crm_wallets (tenant_id, account_id);
ALTER TABLE crm_wallets ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_wallets ON crm_wallets
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 5. Wallet Transactions Table
CREATE TABLE IF NOT EXISTS crm_wallet_transactions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    wallet_id VARCHAR(64) NOT NULL,
    amount NUMERIC(14,2) NOT NULL,
    transaction_type TEXT NOT NULL,
    reason TEXT,
    reference_id TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260905_analytics_missing_tables.sql
ALTER TABLE crm_wallet_transactions ALTER COLUMN id DROP DEFAULT;
ALTER TABLE crm_wallet_transactions ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE crm_wallet_transactions ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE crm_wallet_transactions ALTER COLUMN amount TYPE NUMERIC(14,2) USING amount::numeric(14,2);
ALTER TABLE crm_wallet_transactions ADD COLUMN IF NOT EXISTS wallet_id VARCHAR(64) NOT NULL DEFAULT '';
ALTER TABLE crm_wallet_transactions ADD COLUMN IF NOT EXISTS transaction_type TEXT NOT NULL DEFAULT 'credit';
ALTER TABLE crm_wallet_transactions ADD COLUMN IF NOT EXISTS reference_id TEXT;
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'crm_wallet_transactions' AND column_name = 'customer_id') THEN
        ALTER TABLE crm_wallet_transactions ALTER COLUMN customer_id DROP NOT NULL;
        ALTER TABLE crm_wallet_transactions ALTER COLUMN reason DROP NOT NULL;
        ALTER TABLE crm_wallet_transactions ALTER COLUMN expires_at DROP NOT NULL;
    END IF;
END
$$;
CREATE INDEX IF NOT EXISTS idx_crm_wallet_tx_tenant ON crm_wallet_transactions (tenant_id, wallet_id, created_at DESC);
ALTER TABLE crm_wallet_transactions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_wallet_transactions ON crm_wallet_transactions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 6. Contract Alerts Table
CREATE TABLE IF NOT EXISTS crm_contract_alerts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    contract_id VARCHAR(64) NOT NULL,
    alert_type TEXT NOT NULL,
    threshold_value NUMERIC(14,2) NOT NULL,
    notify_emails JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260905_analytics_missing_tables.sql
ALTER TABLE crm_contract_alerts ALTER COLUMN id DROP DEFAULT;
ALTER TABLE crm_contract_alerts ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE crm_contract_alerts ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE crm_contract_alerts ALTER COLUMN contract_id TYPE VARCHAR(64) USING contract_id::text;
ALTER TABLE crm_contract_alerts ADD COLUMN IF NOT EXISTS threshold_value NUMERIC(14,2) NOT NULL DEFAULT 0.0;
ALTER TABLE crm_contract_alerts ADD COLUMN IF NOT EXISTS notify_emails JSONB NOT NULL DEFAULT '[]'::jsonb;
CREATE INDEX IF NOT EXISTS idx_crm_contract_alerts_tenant ON crm_contract_alerts (tenant_id, contract_id);
ALTER TABLE crm_contract_alerts ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_contract_alerts ON crm_contract_alerts
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 7. Sync Jobs Table
CREATE TABLE IF NOT EXISTS crm_sync_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    provider TEXT NOT NULL,
    sync_type TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'running',
    entities JSONB NOT NULL DEFAULT '[]'::jsonb,
    records_processed INT NOT NULL DEFAULT 0,
    error_message TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_crm_sync_jobs_tenant ON crm_sync_jobs (tenant_id, created_at DESC);
ALTER TABLE crm_sync_jobs ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_sync_jobs ON crm_sync_jobs
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 8. CSAT Surveys Table
CREATE TABLE IF NOT EXISTS crm_csat_surveys (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id VARCHAR(64) NOT NULL,
    survey_type TEXT NOT NULL,
    score INT NOT NULL,
    feedback_text TEXT,
    sentiment TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260905_analytics_missing_tables.sql
ALTER TABLE crm_csat_surveys ALTER COLUMN id DROP DEFAULT;
ALTER TABLE crm_csat_surveys ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE crm_csat_surveys ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE crm_csat_surveys ALTER COLUMN score TYPE INT USING ROUND(score)::int;
ALTER TABLE crm_csat_surveys ADD COLUMN IF NOT EXISTS account_id VARCHAR(64) NOT NULL DEFAULT '';
ALTER TABLE crm_csat_surveys ADD COLUMN IF NOT EXISTS survey_type TEXT NOT NULL DEFAULT 'csat';
ALTER TABLE crm_csat_surveys ADD COLUMN IF NOT EXISTS feedback_text TEXT;
ALTER TABLE crm_csat_surveys ADD COLUMN IF NOT EXISTS sentiment TEXT;
ALTER TABLE crm_csat_surveys ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::jsonb;
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'crm_csat_surveys' AND column_name = 'customer_id') THEN
        ALTER TABLE crm_csat_surveys ALTER COLUMN customer_id DROP NOT NULL;
    END IF;
END
$$;
CREATE INDEX IF NOT EXISTS idx_crm_csat_surveys_tenant ON crm_csat_surveys (tenant_id, account_id, created_at DESC);
ALTER TABLE crm_csat_surveys ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_csat_surveys ON crm_csat_surveys
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 9. Churn Predictions Table
CREATE TABLE IF NOT EXISTS crm_churn_predictions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id VARCHAR(64) NOT NULL,
    churn_probability NUMERIC(5,4) NOT NULL,
    risk_level TEXT NOT NULL,
    risk_factors JSONB NOT NULL DEFAULT '[]'::jsonb,
    recommended_actions JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_churn_predictions_tenant ON crm_churn_predictions (tenant_id, account_id, created_at DESC);
ALTER TABLE crm_churn_predictions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_churn_predictions ON crm_churn_predictions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 10. ABM Campaigns Table
CREATE TABLE IF NOT EXISTS crm_abm_campaigns (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'tier_1',
    target_accounts JSONB NOT NULL DEFAULT '[]'::jsonb,
    budget NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    channels JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'active',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_abm_campaigns_tenant ON crm_abm_campaigns (tenant_id, created_at DESC);
ALTER TABLE crm_abm_campaigns ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_abm_campaigns ON crm_abm_campaigns
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 11. Cart Recoveries Table
CREATE TABLE IF NOT EXISTS crm_cart_recoveries (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cart_id VARCHAR(64) NOT NULL,
    customer_email TEXT NOT NULL,
    recovery_channel TEXT NOT NULL DEFAULT 'email',
    discount_code TEXT,
    status TEXT NOT NULL DEFAULT 'sent',
    recovered_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260905_analytics_missing_tables.sql
ALTER TABLE crm_cart_recoveries ALTER COLUMN id DROP DEFAULT;
ALTER TABLE crm_cart_recoveries ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE crm_cart_recoveries ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE crm_cart_recoveries ALTER COLUMN cart_id TYPE VARCHAR(64) USING cart_id::text;
ALTER TABLE crm_cart_recoveries ADD COLUMN IF NOT EXISTS customer_email TEXT NOT NULL DEFAULT '';
ALTER TABLE crm_cart_recoveries ADD COLUMN IF NOT EXISTS recovery_channel TEXT NOT NULL DEFAULT 'email';
ALTER TABLE crm_cart_recoveries ADD COLUMN IF NOT EXISTS discount_code TEXT;
ALTER TABLE crm_cart_recoveries ADD COLUMN IF NOT EXISTS recovered_at TIMESTAMPTZ;
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'crm_cart_recoveries' AND column_name = 'customer_id') THEN
        ALTER TABLE crm_cart_recoveries ALTER COLUMN customer_id DROP NOT NULL;
    END IF;
END
$$;
CREATE INDEX IF NOT EXISTS idx_crm_cart_recoveries_tenant ON crm_cart_recoveries (tenant_id, cart_id);
ALTER TABLE crm_cart_recoveries ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_cart_recoveries ON crm_cart_recoveries
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- 12. Sales Rep Actions Table
CREATE TABLE IF NOT EXISTS crm_rep_actions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rep_id VARCHAR(64) NOT NULL,
    account_id VARCHAR(64) NOT NULL,
    action_type TEXT NOT NULL,
    priority TEXT NOT NULL DEFAULT 'medium',
    status TEXT NOT NULL DEFAULT 'pending',
    due_date TIMESTAMPTZ,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_crm_rep_actions_tenant ON crm_rep_actions (tenant_id, rep_id, status);
CREATE INDEX IF NOT EXISTS idx_crm_rep_actions_account ON crm_rep_actions (tenant_id, account_id);
ALTER TABLE crm_rep_actions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_crm_rep_actions ON crm_rep_actions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
