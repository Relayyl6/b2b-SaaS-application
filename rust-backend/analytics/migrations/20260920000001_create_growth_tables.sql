-- Migration: 20260920000001_create_growth_tables.sql
-- Description: Central schema definition for Growth Domain (Campaigns, Loyalty, Promotions, Subscriptions, Forms, Surveys, Referrals, Tickets, Solicitations, Affiliates, Churn, Commissions, Pricing, Cross-Sell)
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

-- ============================================================================
-- 1. CAMPAIGNS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_campaigns (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    type TEXT NOT NULL,
    target_segment_id TEXT,
    budget NUMERIC(15,2) NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'draft',
    impressions INT NOT NULL DEFAULT 0,
    conversions INT NOT NULL DEFAULT 0,
    revenue_generated NUMERIC(15,2) NOT NULL DEFAULT 0.0,
    scheduled_start TIMESTAMPTZ,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
-- Reconcile shadowed schema created by 20260905_analytics_missing_tables.sql
ALTER TABLE IF EXISTS growth_campaign_tasks DROP CONSTRAINT IF EXISTS growth_campaign_tasks_campaign_id_fkey;
ALTER TABLE IF EXISTS growth_campaign_tasks ALTER COLUMN campaign_id TYPE VARCHAR(64) USING campaign_id::text;
ALTER TABLE IF EXISTS growth_campaign_metrics DROP CONSTRAINT IF EXISTS growth_campaign_metrics_campaign_id_fkey;
ALTER TABLE IF EXISTS growth_campaign_metrics ALTER COLUMN campaign_id TYPE VARCHAR(64) USING campaign_id::text;
ALTER TABLE growth_campaigns ALTER COLUMN id DROP DEFAULT;
ALTER TABLE growth_campaigns ALTER COLUMN id TYPE VARCHAR(64) USING id::text;
ALTER TABLE growth_campaigns ALTER COLUMN id SET DEFAULT gen_random_uuid()::text;
ALTER TABLE growth_campaigns ALTER COLUMN budget TYPE NUMERIC(15,2) USING budget::numeric(15,2);
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS name TEXT NOT NULL DEFAULT '';
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS type TEXT NOT NULL DEFAULT 'general';
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS target_segment_id TEXT;
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS impressions INT NOT NULL DEFAULT 0;
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS conversions INT NOT NULL DEFAULT 0;
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS revenue_generated NUMERIC(15,2) NOT NULL DEFAULT 0.0;
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS scheduled_start TIMESTAMPTZ;
ALTER TABLE growth_campaigns ADD COLUMN IF NOT EXISTS metadata JSONB NOT NULL DEFAULT '{}'::jsonb;
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_name = 'growth_campaigns' AND column_name = 'campaign_name') THEN
        ALTER TABLE growth_campaigns ALTER COLUMN campaign_name DROP NOT NULL;
        ALTER TABLE growth_campaigns ALTER COLUMN campaign_type DROP NOT NULL;
        ALTER TABLE growth_campaigns ALTER COLUMN start_date DROP NOT NULL;
        ALTER TABLE growth_campaigns ALTER COLUMN end_date DROP NOT NULL;
    END IF;
END
$$;

CREATE INDEX IF NOT EXISTS idx_growth_campaigns_tenant_status ON growth_campaigns (tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_growth_campaigns_tenant_created ON growth_campaigns (tenant_id, created_at DESC);
ALTER TABLE growth_campaigns ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_campaigns ON growth_campaigns
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 2. LOYALTY TIERS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_loyalty_tiers (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    min_points BIGINT NOT NULL DEFAULT 0,
    multiplier DOUBLE PRECISION NOT NULL DEFAULT 1.0,
    discount_pct DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    benefits JSONB NOT NULL DEFAULT '[]'::jsonb,
    perks JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_loyalty_tiers_tenant ON growth_loyalty_tiers (tenant_id);
ALTER TABLE growth_loyalty_tiers ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_loyalty_tiers ON growth_loyalty_tiers
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 3. PROMOTIONS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_promotions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    code TEXT NOT NULL,
    discount_type TEXT NOT NULL,
    value DOUBLE PRECISION NOT NULL,
    budget_cap DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    spent_amount DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    alert_threshold_pct DOUBLE PRECISION NOT NULL DEFAULT 80.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    geo_restrictions JSONB NOT NULL DEFAULT '[]'::jsonb,
    start_date TIMESTAMPTZ,
    end_date TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_promotions_tenant_code ON growth_promotions (tenant_id, code);
CREATE INDEX IF NOT EXISTS idx_growth_promotions_tenant_active ON growth_promotions (tenant_id, is_active);
ALTER TABLE growth_promotions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_promotions ON growth_promotions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 4. SUBSCRIPTIONS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_subscriptions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id TEXT NOT NULL,
    plan_id TEXT NOT NULL,
    billing_interval TEXT NOT NULL DEFAULT 'monthly',
    status TEXT NOT NULL DEFAULT 'active',
    current_period_start TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    current_period_end TIMESTAMPTZ,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_subscriptions_tenant_account ON growth_subscriptions (tenant_id, account_id);
CREATE INDEX IF NOT EXISTS idx_growth_subscriptions_tenant_status ON growth_subscriptions (tenant_id, status);
ALTER TABLE growth_subscriptions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_subscriptions ON growth_subscriptions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 5. FORMS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_forms (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    form_type TEXT NOT NULL DEFAULT 'lead_capture',
    fields JSONB NOT NULL DEFAULT '[]'::jsonb,
    settings JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_forms_tenant ON growth_forms (tenant_id);
ALTER TABLE growth_forms ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_forms ON growth_forms
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 6. SURVEYS & RESPONSES
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_surveys (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    title TEXT NOT NULL,
    survey_type TEXT NOT NULL DEFAULT 'nps',
    target_audience TEXT,
    questions JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_surveys_tenant ON growth_surveys (tenant_id);
ALTER TABLE growth_surveys ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_surveys ON growth_surveys
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS growth_survey_responses (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    survey_id VARCHAR(64) NOT NULL,
    respondent_id TEXT,
    score INT,
    feedback TEXT,
    answers JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_growth_survey_responses_survey ON growth_survey_responses (tenant_id, survey_id);
ALTER TABLE growth_survey_responses ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_survey_responses ON growth_survey_responses
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 7. REFERRALS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_referrals (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    referrer_id TEXT NOT NULL,
    referred_email TEXT,
    referral_code TEXT NOT NULL,
    reward_amount NUMERIC(10,2) NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_referrals_tenant_code ON growth_referrals (tenant_id, referral_code);
CREATE INDEX IF NOT EXISTS idx_growth_referrals_tenant_referrer ON growth_referrals (tenant_id, referrer_id);
ALTER TABLE growth_referrals ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_referrals ON growth_referrals
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 8. EVENT TICKETS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_event_tickets (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_name TEXT NOT NULL,
    attendee_name TEXT NOT NULL,
    attendee_email TEXT NOT NULL,
    tier TEXT NOT NULL DEFAULT 'general',
    status TEXT NOT NULL DEFAULT 'valid',
    qr_code TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_event_tickets_tenant ON growth_event_tickets (tenant_id);
ALTER TABLE growth_event_tickets ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_event_tickets ON growth_event_tickets
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 9. REVIEW SOLICITATIONS
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_review_solicitations (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    customer_id TEXT NOT NULL,
    order_id TEXT NOT NULL,
    channel TEXT NOT NULL DEFAULT 'email',
    scheduled_at TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL DEFAULT 'scheduled',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_review_solicitations_tenant ON growth_review_solicitations (tenant_id, status);
ALTER TABLE growth_review_solicitations ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_review_solicitations ON growth_review_solicitations
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 10. AFFILIATES & LEDGER
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_affiliates (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    contact_email TEXT NOT NULL,
    commission_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 5.0,
    status TEXT NOT NULL DEFAULT 'active',
    payout_info JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_affiliates_tenant ON growth_affiliates (tenant_id);
ALTER TABLE growth_affiliates ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_affiliates ON growth_affiliates
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

CREATE TABLE IF NOT EXISTS growth_affiliate_ledger (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    affiliate_id VARCHAR(64) NOT NULL,
    amount NUMERIC(12,2) NOT NULL,
    entry_type TEXT NOT NULL,
    reference_id TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_growth_affiliate_ledger_tenant_aff ON growth_affiliate_ledger (tenant_id, affiliate_id);
ALTER TABLE growth_affiliate_ledger ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_affiliate_ledger ON growth_affiliate_ledger
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 11. CHURN SCORES
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_churn_scores (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id TEXT NOT NULL,
    churn_score DOUBLE PRECISION NOT NULL,
    risk_factors JSONB NOT NULL DEFAULT '[]'::jsonb,
    intervention_status TEXT NOT NULL DEFAULT 'flagged',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_churn_scores_tenant_acc ON growth_churn_scores (tenant_id, account_id);
CREATE INDEX IF NOT EXISTS idx_growth_churn_scores_tenant_score ON growth_churn_scores (tenant_id, churn_score DESC);
ALTER TABLE growth_churn_scores ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_churn_scores ON growth_churn_scores
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 12. COMMISSION RULES
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_commission_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    role TEXT NOT NULL,
    base_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 5.0,
    accelerator_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 8.0,
    quota_threshold NUMERIC(12,2) NOT NULL DEFAULT 100000.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_commission_rules_tenant ON growth_commission_rules (tenant_id);
ALTER TABLE growth_commission_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_commission_rules ON growth_commission_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 13. PRICING RULES
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_pricing_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    min_quantity INT NOT NULL DEFAULT 1,
    discount_pct DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    target_skus JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);CREATE INDEX IF NOT EXISTS idx_growth_pricing_rules_tenant ON growth_pricing_rules (tenant_id, is_active);
ALTER TABLE growth_pricing_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_pricing_rules ON growth_pricing_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

-- ============================================================================
-- 14. CROSS-SELL RULES
-- ============================================================================
CREATE TABLE IF NOT EXISTS growth_cross_sell_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    primary_sku TEXT NOT NULL,
    recommended_sku TEXT NOT NULL,
    affinity_score DOUBLE PRECISION NOT NULL DEFAULT 0.8,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_growth_cross_sell_rules_tenant_sku ON growth_cross_sell_rules (tenant_id, primary_sku);
ALTER TABLE growth_cross_sell_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_cross_sell_rules ON growth_cross_sell_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
