how analytics will be written into their schema, 
NOTE: this content is AI generated

```
event_type = 'x.y'
event_timestamp = timestamptz
data = {...}
```

---

# ✅ **GLOBAL EVENTS TABLE (Raw Event Store)**

This is your base ingestion table.

```sql
CREATE TABLE analytics.events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    event_type TEXT NOT NULL,
    event_timestamp TIMESTAMPTZ NOT NULL DEFAULT now(),
    data JSONB NOT NULL
);

SELECT create_hypertable('analytics.events', 'event_timestamp');
```

---

# =====================================================================

# 🧩 **1. USER EVENTS**

# =====================================================================

## **1.1 USER SIGN-UP – `user.created`**

### **Schema**

```sql
-- event_type = 'user.created'
-- event_timestamp = timestamptz
-- data = {
--     "user_id": "uuid",
--     "source": "web" | "mobile" | "referral" | "campaign" | "ads" | "unknown",
--     "country": "NG" | "US" | "KE" | ...,
--     "referrer_id": "uuid | null",
--     "platform": "ios" | "android" | "web"
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
   'user.created',
   '{
       "user_id": "5678-1234-2233",
       "source": "web",
       "country": "NG",
       "referrer_id": null,
       "platform": "web"
   }'::jsonb
);
```

### **Analytics Query: Signups per day**

```sql
SELECT time_bucket('1 day', event_timestamp) AS day,
       COUNT(*) AS signups
FROM analytics.events
WHERE event_type = 'user.created'
GROUP BY day
ORDER BY day DESC;
```

---

## **1.2 USER LOGIN – `user.logged_in`**

### **Schema**

```sql
-- event_type = 'user.logged_in'
-- data = {
--    "user_id": "uuid",
--    "platform": "ios" | "android" | "web",
--    "method": "password" | "google" | "github"
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
  'user.logged_in',
  '{
      "user_id": "5678-1234-2233",
      "platform": "android",
      "method": "google"
  }'::jsonb
);
```

### **Analytics Query: DAU**

```sql
SELECT time_bucket('1 day', event_timestamp) AS day,
       COUNT(DISTINCT data->>'user_id') AS dau
FROM analytics.events
WHERE event_type = 'user.logged_in'
GROUP BY day
ORDER BY day DESC;
```

---

# =====================================================================

# 🛒 **2. PRODUCT & VIEW EVENTS**

# =====================================================================

## **2.1 PRODUCT VIEW – `product.viewed`**

### **Schema**

```sql
-- event_type = 'product.viewed'
-- data = {
--     "user_id": "uuid | null",
--     "product_id": "uuid",
--     "source": "search" | "home" | "category" | "external",
--     "device": "mobile" | "desktop"
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
  'product.viewed',
  '{
      "user_id": null,
      "product_id": "p123",
      "source": "search",
      "device": "mobile"
  }'::jsonb
);
```

### **Analytics Query: Views per product (7d)**

```sql
SELECT data->>'product_id' AS product_id,
       COUNT(*) AS views_7d
FROM analytics.events
WHERE event_type = 'product.viewed'
  AND event_timestamp >= NOW() - interval '7 days'
GROUP BY product_id
ORDER BY views_7d DESC;
```

---

# =====================================================================

# 🛍️ **3.ORDER EVENTS**

# =====================================================================

## **3.1 CART ADD – `order.created`**

### **Schema**

```sql
-- event_type = 'order.created'
-- data = {
--     "order_id": "uuid",
--     "product_id": "uuid",
--     "qty": 1,
--     "price": 2500
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
  'cart.item_added',
  '{
      "user_id": "u100",
      "product_id": "p200",
      "qty": 2,
      "price": 2500
  }'::jsonb
);
```

<!-- for daily revenue 
-- SELECT *
-- FROM analytics.revenue_daily
-- WHERE day >= NOW() - interval '30 days'
-- ORDER BY day DESC; -->

### **Analytics Query: Cart Additions**

```sql
SELECT data->>'product_id' AS product_id,
       SUM((data->>'qty')::int) AS total_added
FROM analytics.events
WHERE event_type = 'cart.item_added'
GROUP BY product_id
ORDER BY total_added DESC;
```

---

# =====================================================================

# 💳 **4. ORDER EVENTS**

# =====================================================================

## **4.1 ORDER PLACED – `order.created`**

### **Schema**

```sql
-- event_type = 'order.created'
-- data = {
--   "order_id": "uuid",
--   "user_id": "uuid",
--   "amount": 5500,
--   "items": [
--        {"product_id": "p100", "qty": 2, "price": 2000},
--        {"product_id": "p200", "qty": 1, "price": 1500}
--   ],
--   "currency": "NGN"
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
  'order.created',
  '{
      "order_id": "ord123",
      "user_id": "u100",
      "amount": 5500,
      "currency": "NGN",
      "items": [
         {"product_id": "p100", "qty": 2, "price": 2000},
         {"product_id": "p200", "qty": 1, "price": 1500}
      ]
  }'::jsonb
);
```

### **Analytics Query: Revenue by day**

```sql
SELECT time_bucket('1 day', event_timestamp) AS day,
       SUM((data->>'amount')::int) AS revenue
FROM analytics.events
WHERE event_type = 'order.created'
GROUP BY day
ORDER BY day DESC;
```

---

# =====================================================================

# ⭐ **5. REVIEW EVENTS**

# =====================================================================

## **5.1 PRODUCT REVIEW – `product.reviewed`**

### **Schema**

```sql
-- event_type = 'product.reviewed'
-- data = {
--     "review_id": "uuid",
--     "user_id": "uuid",
--     "product_id": "uuid",
--     "rating": 1..5,
--     "text": "string"
-- }
```

### **Sample Event**

```sql
INSERT INTO analytics.events (event_type, data) VALUES (
  'product.reviewed',
  '{
      "review_id": "rev789",
      "user_id": "u100",
      "product_id": "p100",
      "rating": 5,
      "text": "Amazing!"
  }'::jsonb
);
```

### **Analytics Query: Average rating**

```sql
SELECT data->>'product_id' AS product,
       AVG((data->>'rating')::float) AS avg_rating
FROM analytics.events
WHERE event_type = 'product.reviewed'
GROUP BY product;
```

---

# =====================================================================

# ⏳ **ROLLUP TABLE STRUCTURES (Materialized Tables)**

# =====================================================================

These are optimized reporting tables.

---

## **A. product daily views**

```sql
CREATE TABLE analytics.product_views_daily (
  product_id TEXT,
  bucket TIMESTAMPTZ,
  views INT
);

SELECT create_hypertable('analytics.product_views_daily', 'bucket');
```

### **Query to populate**

```sql
INSERT INTO analytics.product_views_daily (product_id, bucket, views)
SELECT data->>'product_id',
       time_bucket('1 day', event_timestamp),
       COUNT(*)
FROM analytics.events
WHERE event_type = 'product.viewed'
GROUP BY 1,2;
```

---

## **B. top_products_7d (example you referenced)**

```sql
CREATE MATERIALIZED VIEW analytics.top_products_7d AS
SELECT 
  data->>'product_id' AS product_id,
  time_bucket('1 day', event_timestamp) AS bucket,
  COUNT(*) AS views,
  0 AS sold_qty  -- updated by order rollup
FROM analytics.events
WHERE event_type = 'product.viewed'
GROUP BY 1,2;
```

### **Query (THIS IS THE ONE YOU REFERENCED):**

```sql
-- SELECT product_id,
--        sum(sold_qty) AS sold_last_7d,
--        sum(views) AS views_last_7d
-- FROM analytics.top_products_7d
-- WHERE bucket >= NOW() - interval '7 days'
-- GROUP BY product_id
-- ORDER BY sold_last_7d DESC
-- LIMIT 100;
```

---

# =====================================================================

# 🧩 **FINAL: All Event Types in One List**

Here is the consolidated event taxonomy:

```
user.created
user.logged_in
product.viewed
cart.item_added
order.created
product.reviewed
```

Every event includes:

```
id (uuid)
event_type (text)
event_timestamp (timestamptz)
data (jsonb)
```





-- aggregated table for daily event counts
CREATE TABLE IF NOT EXISTS daily_event_counts (
    event_date DATE NOT NULL,
    event_type TEXT NOT NULL,
    count BIGINT NOT NULL,
    PRIMARY KEY (event_date, event_type)
);

CREATE INDEX IF NOT EXISTS idx_daily_event_counts_event_date
ON daily_event_counts (event_date);

CREATE TABLE IF NOT EXISTS monthly_event_counts (
    event_month DATE NOT NULL,
    event_type TEXT NOT NULL,
    count BIGINT NOT NULL,
    PRIMARY KEY (event_month, event_type)
);

CREATE TABLE IF NOT EXISTS annual_event_counts (
    event_year DATE NOT NULL,
    event_type TEXT NOT NULL,
    count BIGINT NOT NULL,
    PRIMARY KEY (event_year, event_type)
);



-- aggregated table for product views
CREATE TABLE IF NOT EXISTS product_views_daily (
    day DATE NOT NULL,
    product_id UUID NOT NULL,
    view_count BIGINT NOT NULL,
    PRIMARY KEY (day, product_id)
)

CREATE INDEX IF NOT EXISTS idx_product_views_daily_day
ON product_views_daily (day);

CREATE TABLE IF NOT EXISTS product_views_monthly (
    month DATE NOT NULL,
    product_id UUID NOT NULL,
    view_count BIGINT NOT NULL,
    PRIMARY KEY (month, product_id)
);

CREATE TABLE IF NOT EXISTS product_views_annual (
    year DATE NOT NULL,
    product_id UUID NOT NULL,
    view_count BIGINT NOT NULL,
    PRIMARY KEY (year, product_id)
);



-- aggregated table for user signups
CREATE TABLE IF NOT EXISTS user_signups_daily (
    day DATE NOT NULL,
    signup_count BIGINT NOT NULL,
    user_id UUID NOT NULL,
    PRIMARY KEY (day, user_id)
);

CREATE INDEX IF NOT EXISTS idx_user_signups_daily_day
ON user_signups_daily (day);

CREATE TABLE IF NOT EXISTS user_signups_monthly (
    month DATE NOT NULL,
    signup_count BIGINT NOT NULL,
    user_id UUID NOT NULL,
    PRIMARY KEY (month, user_id)
);

CREATE TABLE IF NOT EXISTS user_signups_annual (
    year DATE NOT NULL,
    signup_count BIGINT NOT NULL,
    user_id UUID NOT NULL,
    PRIMARY KEY (year, user_id)
);



-- aggregated table for places orders views
CREATE TABLE IF NOT EXISTS orders_daily (
    day DATE NOT NULL,
    order_count BIGINT NOT NULL,
    order_id UUID NOT NULL,
    revenue NUMERIC(20, 2) NOT NULL,
    PRIMARY KEY (day)
);

CREATE INDEX IF NOT EXISTS idx_orders_daily_day
ON orders_daily (day);

CREATE TABLE IF NOT EXISTS orders_monthly (
    month DATE NOT NULL,
    order_count BIGINT NOT NULL,
    order_id UUID NOT NULL,
    revenue NUMERIC(20, 2) NOT NULL,
    PRIMARY KEY (month)
);

CREATE TABLE IF NOT EXISTS orders_annual (
    year DATE NOT NULL,
    order_count BIGINT NOT NULL,
    order_id UUID NOT NULL,
    revenue NUMERIC(20, 2) NOT NULL,
    PRIMARY KEY (year)
);

---

# =====================================================================
# 🧩 **2. GROWTH INFRASTRUCTURE & DOMAIN SCHEMAS**
# =====================================================================

The Growth domain provides end-to-end multi-tenant lifecycle primitives including Campaigns, Loyalty Tiers, Dynamic Promotions, Subscriptions, Forms, Surveys, Referrals, Tickets, Review Solicitations, Affiliates, Churn Scoring, Commissions, and Cross-Sell Recommendations.

All tables strictly enforce PostgreSQL 16 Row-Level Security (RLS) policies conditioned on `tenant_id = current_setting('app.current_tenant_id')::uuid`.

## **2.1 Campaigns (`growth_campaigns`)**
```sql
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
CREATE INDEX IF NOT EXISTS idx_growth_campaigns_tenant_status ON growth_campaigns (tenant_id, status);
CREATE INDEX IF NOT EXISTS idx_growth_campaigns_tenant_created ON growth_campaigns (tenant_id, created_at DESC);
ALTER TABLE growth_campaigns ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_campaigns ON growth_campaigns
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
```

## **2.2 Loyalty Tiers (`growth_loyalty_tiers`)**
```sql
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
);
CREATE INDEX IF NOT EXISTS idx_growth_loyalty_tiers_tenant ON growth_loyalty_tiers (tenant_id);
ALTER TABLE growth_loyalty_tiers ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_loyalty_tiers ON growth_loyalty_tiers
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
```

## **2.3 Dynamic Promotions (`growth_promotions`)**
```sql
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
);
CREATE INDEX IF NOT EXISTS idx_growth_promotions_tenant_code ON growth_promotions (tenant_id, code);
CREATE INDEX IF NOT EXISTS idx_growth_promotions_tenant_active ON growth_promotions (tenant_id, is_active);
ALTER TABLE growth_promotions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_promotions ON growth_promotions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
```

## **2.4 Subscriptions (`growth_subscriptions`)**
```sql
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
);
CREATE INDEX IF NOT EXISTS idx_growth_subscriptions_tenant_account ON growth_subscriptions (tenant_id, account_id);
CREATE INDEX IF NOT EXISTS idx_growth_subscriptions_tenant_status ON growth_subscriptions (tenant_id, status);
ALTER TABLE growth_subscriptions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_growth_subscriptions ON growth_subscriptions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
```

## **2.5 Forms, Surveys, Referrals, Tickets & Solicitations**
```sql
-- Intake & Lead Capture Forms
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
);

-- Surveys & Responses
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
);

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

-- Referrals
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
);

-- Event Tickets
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
);

-- Review Solicitations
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
);
```

## **2.6 Affiliates, Churn, Commissions, Pricing & Recommendations**
```sql
-- Affiliate Partner Tracking & Payout Ledger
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
);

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

-- Churn Risk Analysis
CREATE TABLE IF NOT EXISTS growth_churn_scores (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_id TEXT NOT NULL,
    churn_score DOUBLE PRECISION NOT NULL,
    risk_factors JSONB NOT NULL DEFAULT '[]'::jsonb,
    intervention_status TEXT NOT NULL DEFAULT 'flagged',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Sales Commissions
CREATE TABLE IF NOT EXISTS growth_commission_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    role TEXT NOT NULL,
    base_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 5.0,
    accelerator_rate_pct DOUBLE PRECISION NOT NULL DEFAULT 8.0,
    quota_threshold NUMERIC(12,2) NOT NULL DEFAULT 100000.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Volume Pricing Rules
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
);

-- Cross-Sell Affinity Recommendations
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
```


# =====================================================================
# 📊 **DATA ENGINEERING DOMAIN TABLES**
# =====================================================================

## **3.1 Pipelines, Schemas, Segments & Lake Exports**
```sql
-- Ingestion & ETL Pipelines
CREATE TABLE IF NOT EXISTS data_etl_pipelines (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source TEXT NOT NULL,
    destination TEXT NOT NULL,
    schedule TEXT,
    batch_size INT NOT NULL DEFAULT 5000,
    routing_rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'ready',
    last_run_status TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Event Schemas & Contract Registry
CREATE TABLE IF NOT EXISTS data_event_schemas (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    event_type TEXT NOT NULL,
    schema_definition JSONB NOT NULL DEFAULT '{}'::jsonb,
    version TEXT NOT NULL DEFAULT '1.0.0',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Schema Registry
CREATE TABLE IF NOT EXISTS data_schema_registry (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    entity_name TEXT NOT NULL,
    fields JSONB NOT NULL DEFAULT '[]'::jsonb,
    compatibility_mode TEXT NOT NULL DEFAULT 'backward',
    version INT NOT NULL DEFAULT 1,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Behavioral Segments
CREATE TABLE IF NOT EXISTS data_segments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    criteria JSONB NOT NULL DEFAULT '{}'::jsonb,
    member_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Lake & Parquet Exports
CREATE TABLE IF NOT EXISTS data_lake_exports (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    dataset TEXT NOT NULL,
    format TEXT NOT NULL DEFAULT 'parquet',
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **3.2 Ingested Events, Lineage, Cleanse, Tokens, Quality & Anomalies**
```sql
-- Ingested Events Firehose
CREATE TABLE IF NOT EXISTS data_ingested_events (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Lineage Rules
CREATE TABLE IF NOT EXISTS data_lineage_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_table TEXT NOT NULL,
    target_table TEXT NOT NULL,
    transformation_logic TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Cleanse Jobs
CREATE TABLE IF NOT EXISTS data_cleanse_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    target_table TEXT NOT NULL,
    rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Tokenized Sensitive Data
CREATE TABLE IF NOT EXISTS data_tokens (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    token_reference TEXT NOT NULL,
    original_field TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Archive & Retention Jobs
CREATE TABLE IF NOT EXISTS data_archive_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    retention_days INT NOT NULL DEFAULT 90,
    status TEXT NOT NULL DEFAULT 'scheduled',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Quality Scans
CREATE TABLE IF NOT EXISTS data_quality_scans (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    target_dataset TEXT NOT NULL,
    assertions JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'passed',
    score DOUBLE PRECISION NOT NULL DEFAULT 100.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Federated Queries
CREATE TABLE IF NOT EXISTS data_federated_queries (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    query_sql TEXT NOT NULL,
    data_sources JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    execution_time_ms INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Anomalies
CREATE TABLE IF NOT EXISTS data_anomalies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric_name TEXT NOT NULL,
    sensitivity DOUBLE PRECISION NOT NULL DEFAULT 0.95,
    status TEXT NOT NULL DEFAULT 'monitoring',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# 🛒 **B2B COMMERCE DOMAIN TABLES**
# =====================================================================

## **4.1 Orders, Lifecycle Audit, Replenishments & Inventory**
```sql
-- B2B Orders Table
CREATE TABLE IF NOT EXISTS commerce_orders (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_id TEXT NOT NULL,
    supplier_id TEXT,
    status TEXT NOT NULL DEFAULT 'draft',
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    subtotal NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    tax_amount NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    total_amount NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    line_items JSONB NOT NULL DEFAULT '[]'::jsonb,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Order Lifecycle & State Machine Audit
CREATE TABLE IF NOT EXISTS commerce_order_audit (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    order_id VARCHAR(64) NOT NULL,
    action TEXT NOT NULL,
    actor_id TEXT NOT NULL,
    old_status TEXT,
    new_status TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Automated Replenishments / Scheduled Subscriptions
CREATE TABLE IF NOT EXISTS commerce_replenishments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_id TEXT NOT NULL,
    product_id TEXT NOT NULL,
    quantity INT NOT NULL DEFAULT 1,
    frequency_days INT NOT NULL DEFAULT 30,
    next_run_at TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Real-Time Inventory Tracking & Stock Reservations
CREATE TABLE IF NOT EXISTS commerce_inventory_items (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    warehouse_id TEXT NOT NULL,
    quantity_on_hand INT NOT NULL DEFAULT 0,
    reserved_quantity INT NOT NULL DEFAULT 0,
    safety_stock INT NOT NULL DEFAULT 10,
    reorder_point INT NOT NULL DEFAULT 20,
    unit_cost NUMERIC(12,2) NOT NULL DEFAULT 0.0,
    status TEXT NOT NULL DEFAULT 'in_stock',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Inventory Transaction / Ledger History
CREATE TABLE IF NOT EXISTS commerce_inventory_history (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    inventory_item_id VARCHAR(64) NOT NULL,
    sku TEXT NOT NULL,
    change_type TEXT NOT NULL,
    quantity_delta INT NOT NULL,
    balance_after INT NOT NULL,
    reference_id TEXT,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **4.2 Transactions, Checkout Sagas, Tax, Ledger, Blanket POs & Credit**
```sql
-- Financial Transactions & Payment Tracking
CREATE TABLE IF NOT EXISTS commerce_transactions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    order_id VARCHAR(64) NOT NULL,
    amount NUMERIC(14,2) NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    transaction_type TEXT NOT NULL,
    payment_method TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'completed',
    gateway_reference TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Distributed Saga Orchestration (Checkout, Payment, Stock Reservation)
CREATE TABLE IF NOT EXISTS commerce_checkout_sagas (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    order_id VARCHAR(64) NOT NULL,
    current_step TEXT NOT NULL DEFAULT 'initiated',
    status TEXT NOT NULL DEFAULT 'running',
    saga_payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    failure_reason TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Dynamic Tax Rules Engine
CREATE TABLE IF NOT EXISTS commerce_tax_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    jurisdiction TEXT NOT NULL,
    category TEXT NOT NULL,
    rate_pct DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    rules JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Double-Entry Ledger for FinTech & Accounting
CREATE TABLE IF NOT EXISTS commerce_double_entry_ledger (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    account_code TEXT NOT NULL,
    entry_type TEXT NOT NULL,
    amount NUMERIC(14,2) NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    reference_type TEXT NOT NULL,
    reference_id TEXT NOT NULL,
    notes TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Blanket Purchase Agreements (Long-Term POs & Drawdowns)
CREATE TABLE IF NOT EXISTS commerce_blanket_orders (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_id TEXT NOT NULL,
    total_committed_amount NUMERIC(14,2) NOT NULL,
    remaining_amount NUMERIC(14,2) NOT NULL,
    currency VARCHAR(3) NOT NULL DEFAULT 'USD',
    start_date TIMESTAMPTZ NOT NULL,
    end_date TIMESTAMPTZ NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Multi-Tier PO Approval Hierarchy & Rules
CREATE TABLE IF NOT EXISTS commerce_approval_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    threshold_amount NUMERIC(14,2) NOT NULL,
    required_role TEXT NOT NULL,
    approver_hierarchy JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- B2B Credit Terms & Net-Terms Management
CREATE TABLE IF NOT EXISTS commerce_credit_terms (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_id TEXT NOT NULL,
    credit_limit NUMERIC(14,2) NOT NULL DEFAULT 50000.0,
    used_credit NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    payment_terms_days INT NOT NULL DEFAULT 30,
    status TEXT NOT NULL DEFAULT 'active',
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# ⚙️ **INFRASTRUCTURE & SRE DOMAIN TABLES**
# =====================================================================

## **5.1 Serverless Compute, Warehouses, Shards & Quotas**
```sql
-- Serverless Compute Functions
CREATE TABLE IF NOT EXISTS infra_compute_functions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    runtime TEXT NOT NULL DEFAULT 'nodejs20',
    handler TEXT NOT NULL DEFAULT 'index.handler',
    code_location TEXT NOT NULL,
    memory_mb INT NOT NULL DEFAULT 512,
    timeout_sec INT NOT NULL DEFAULT 30,
    environment_vars JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Virtual Data Warehouses
CREATE TABLE IF NOT EXISTS infra_warehouses (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    region TEXT NOT NULL DEFAULT 'us-east-1',
    capacity_tier TEXT NOT NULL DEFAULT 'standard_small',
    auto_suspend_mins INT NOT NULL DEFAULT 15,
    cluster_count INT NOT NULL DEFAULT 1,
    status TEXT NOT NULL DEFAULT 'online',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Distributed Database Shards
CREATE TABLE IF NOT EXISTS infra_shards (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    shard_key TEXT NOT NULL,
    node_id TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'healthy',
    primary_range TEXT NOT NULL,
    replica_nodes JSONB NOT NULL DEFAULT '[]'::jsonb,
    record_count BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Resource Quotas & Rate Throttling
CREATE TABLE IF NOT EXISTS infra_quotas (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    resource_name TEXT NOT NULL,
    limit_value BIGINT NOT NULL,
    current_usage BIGINT NOT NULL DEFAULT 0,
    reset_period TEXT NOT NULL DEFAULT 'monthly',
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **5.2 Outbox Engine, CDC, Edge Sync, Replication, IoT & Tuning**
```sql
-- Transactional Outbox Event Engine
CREATE TABLE IF NOT EXISTS infra_outbox_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    event_type TEXT NOT NULL,
    aggregate_type TEXT NOT NULL,
    aggregate_id TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'pending',
    retry_count INT NOT NULL DEFAULT 0,
    last_error TEXT,
    processed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Change Data Capture (CDC) Configurations
CREATE TABLE IF NOT EXISTS infra_cdc_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    destination_topic TEXT NOT NULL,
    capture_mode TEXT NOT NULL DEFAULT 'all',
    is_active BOOLEAN NOT NULL DEFAULT true,
    schema_version TEXT NOT NULL DEFAULT '1.0',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Edge Sync Jobs (Point-of-Sale & Branch Hubs)
CREATE TABLE IF NOT EXISTS infra_edge_sync_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    edge_node_id TEXT NOT NULL,
    sync_target TEXT NOT NULL,
    direction TEXT NOT NULL DEFAULT 'bidirectional',
    status TEXT NOT NULL DEFAULT 'completed',
    records_synced INT NOT NULL DEFAULT 0,
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Multi-Region Replication Configurations
CREATE TABLE IF NOT EXISTS infra_replication_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_region TEXT NOT NULL,
    target_region TEXT NOT NULL,
    lag_tolerance_ms INT NOT NULL DEFAULT 500,
    mode TEXT NOT NULL DEFAULT 'active-active',
    status TEXT NOT NULL DEFAULT 'in_sync',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Edge IoT Telemetry Devices & Gateways
CREATE TABLE IF NOT EXISTS infra_iot_devices (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    device_type TEXT NOT NULL,
    mac_address TEXT NOT NULL,
    firmware_version TEXT NOT NULL DEFAULT '1.0.0',
    status TEXT NOT NULL DEFAULT 'online',
    telemetry_interval_sec INT NOT NULL DEFAULT 60,
    last_heartbeat TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- High-Throughput ERP Ingestion Pipeline Jobs
CREATE TABLE IF NOT EXISTS infra_ingest_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    source_system TEXT NOT NULL,
    batch_id TEXT NOT NULL,
    record_count INT NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'completed',
    error_log JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Automated Database Index & Performance Tuning Rules
CREATE TABLE IF NOT EXISTS infra_db_tuning_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric_target TEXT NOT NULL,
    threshold DOUBLE PRECISION NOT NULL,
    action_script TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    last_triggered_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# 🛡️ **SECURITY & COMPLIANCE DOMAIN TABLES**
# =====================================================================

## **6.1 Retention, Masking, Column Encryption & Vault Tokens**
```sql
-- Compliance Data Retention Policies
CREATE TABLE IF NOT EXISTS security_retention_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    policy_name TEXT NOT NULL,
    target_table TEXT NOT NULL,
    retention_days INT NOT NULL DEFAULT 365,
    action_type TEXT NOT NULL DEFAULT 'archive',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Anonymization & Masking Jobs
CREATE TABLE IF NOT EXISTS security_masking_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    column_name TEXT NOT NULL,
    masking_rule TEXT NOT NULL DEFAULT 'hash_sha256',
    status TEXT NOT NULL DEFAULT 'completed',
    records_masked BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- KMS Envelope & Column Encryption Configurations
CREATE TABLE IF NOT EXISTS security_encryption_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    column_name TEXT NOT NULL,
    algorithm TEXT NOT NULL DEFAULT 'AES-256-GCM',
    key_version INT NOT NULL DEFAULT 1,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Zero-Trust Vault Tokens
CREATE TABLE IF NOT EXISTS security_vault_tokens (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    token_hash TEXT NOT NULL,
    token_type TEXT NOT NULL DEFAULT 'ephemeral',
    expiration TIMESTAMPTZ NOT NULL,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **6.2 Identity Profiles, CDP Profiles & Residency Policies**
```sql
-- Universal Customer Identity Profiles
CREATE TABLE IF NOT EXISTS security_identity_profiles (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    primary_identifier TEXT NOT NULL,
    identity_type TEXT NOT NULL DEFAULT 'email',
    verified BOOLEAN NOT NULL DEFAULT false,
    traits JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Customer Data Platform (CDP) Unified Profiles
CREATE TABLE IF NOT EXISTS security_cdp_profiles (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    external_id TEXT NOT NULL,
    segments JSONB NOT NULL DEFAULT '[]'::jsonb,
    audience_attributes JSONB NOT NULL DEFAULT '{}'::jsonb,
    consent_status TEXT NOT NULL DEFAULT 'granted',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Data Residency & Cross-Border Sovereign Policies
CREATE TABLE IF NOT EXISTS security_residency_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    region TEXT NOT NULL,
    allowed_jurisdictions JSONB NOT NULL DEFAULT '[]'::jsonb,
    data_classification TEXT NOT NULL DEFAULT 'confidential',
    is_enforced BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# 📦 **CATALOG & INVENTORY DOMAIN TABLES**
# =====================================================================

## **7.1 3D Assets, Neural Renders & Automated Tagging**
```sql
-- 3D CAD/STEP Asset Conversion & LOD Models
CREATE TABLE IF NOT EXISTS catalog_3d_assets (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source_url TEXT NOT NULL,
    target_formats JSONB NOT NULL DEFAULT '["gltf", "usdz"]'::jsonb,
    lod_levels JSONB NOT NULL DEFAULT '[1, 2, 3]'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Neural Radiance Field & Synthetic Photo Renders
CREATE TABLE IF NOT EXISTS catalog_neural_renders (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    asset_id VARCHAR(64) NOT NULL,
    prompt TEXT NOT NULL,
    camera_angle TEXT NOT NULL DEFAULT 'front',
    resolution TEXT NOT NULL DEFAULT '1024x1024',
    status TEXT NOT NULL DEFAULT 'completed',
    render_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Automated Categorization & Product Tag Rules
CREATE TABLE IF NOT EXISTS catalog_tag_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rule_name TEXT NOT NULL,
    category TEXT NOT NULL,
    keywords JSONB NOT NULL DEFAULT '[]'::jsonb,
    target_tags JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **7.2 Semantic Vector Search, Personalized Indices & Partitioning**
```sql
-- Semantic Vector Search & Search Configurations
CREATE TABLE IF NOT EXISTS catalog_search_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    index_name TEXT NOT NULL,
    embedding_model TEXT NOT NULL DEFAULT 'all-MiniLM-L6-v2',
    dimensions INT NOT NULL DEFAULT 384,
    similarity_metric TEXT NOT NULL DEFAULT 'cosine',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- B2B Personalized Indices & Customer-Specific Catalogs
CREATE TABLE IF NOT EXISTS catalog_personalized_indices (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    buyer_group TEXT NOT NULL,
    ranking_factors JSONB NOT NULL DEFAULT '{}'::jsonb,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Dynamic Multi-Tenant Catalog Partitioning Policies
CREATE TABLE IF NOT EXISTS catalog_partition_policies (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    table_name TEXT NOT NULL,
    partition_strategy TEXT NOT NULL DEFAULT 'hash',
    partition_key TEXT NOT NULL DEFAULT 'tenant_id',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# 🤝 **CRM & ACCOUNT INTELLIGENCE DOMAIN TABLES**
# =====================================================================

## **8.1 Leads, Accounts, Net Terms & Wallets**
```sql
-- Leads Table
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

-- Accounts Table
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

-- Net Terms Table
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

-- Wallets Table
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

-- Wallet Transactions Table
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
```

## **8.2 Contract Alerts, Sync Jobs, CSAT, Churn, ABM, Cart & Rep Actions**
```sql
-- Contract Alerts Table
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

-- CRM Sync Jobs Table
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

-- CSAT Surveys Table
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

-- Churn Predictions Table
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

-- ABM Campaigns Table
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

-- Cart Recoveries Table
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

-- Sales Rep Actions Table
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
```


# =====================================================================
# 📈 **ADVANCED ANALYTICS, OLAP CUBES, RFM & LTV DOMAIN TABLES**
# =====================================================================

## **9.1 Dashboards, Subscriptions, Cubes & Views**
```sql
-- Dashboards Table
CREATE TABLE IF NOT EXISTS analytics_dashboards (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    layout JSONB NOT NULL DEFAULT '[]'::jsonb,
    is_default BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Dashboard Subscriptions
CREATE TABLE IF NOT EXISTS analytics_dashboard_subscriptions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    dashboard_id VARCHAR(64) NOT NULL,
    user_id TEXT NOT NULL,
    schedule TEXT NOT NULL DEFAULT 'weekly',
    channel TEXT NOT NULL DEFAULT 'email',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- OLAP Cubes
CREATE TABLE IF NOT EXISTS analytics_cubes (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    dimensions JSONB NOT NULL DEFAULT '[]'::jsonb,
    measures JSONB NOT NULL DEFAULT '[]'::jsonb,
    status TEXT NOT NULL DEFAULT 'ready',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Transformations
CREATE TABLE IF NOT EXISTS analytics_transformations (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    source_cube VARCHAR(64) NOT NULL,
    transformation_sql TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Views
CREATE TABLE IF NOT EXISTS analytics_views (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    view_sql TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'deployed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **9.2 Reports, Cache Predict, RFM, LTV, Margins, Anomalies & Benchmarks**
```sql
-- Saved Reports
CREATE TABLE IF NOT EXISTS analytics_saved_reports (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    report_type TEXT NOT NULL DEFAULT 'gmv',
    parameters JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Cache Prediction Jobs
CREATE TABLE IF NOT EXISTS analytics_cache_predict_jobs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    model_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'completed',
    hit_rate NUMERIC(5,4) NOT NULL DEFAULT 0.942,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at TIMESTAMPTZ
);

-- RFM Clusters
CREATE TABLE IF NOT EXISTS analytics_rfm_clusters (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cluster_name TEXT NOT NULL,
    criteria JSONB NOT NULL DEFAULT '{}'::jsonb,
    customer_count INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- RFM Scores
CREATE TABLE IF NOT EXISTS analytics_rfm_scores (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    customer_id TEXT NOT NULL,
    recency INT NOT NULL DEFAULT 0,
    frequency INT NOT NULL DEFAULT 0,
    monetary NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    rfm_segment TEXT NOT NULL DEFAULT 'Champions',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- LTV Cohorts
CREATE TABLE IF NOT EXISTS analytics_ltv_cohorts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cohort_name TEXT NOT NULL,
    period TEXT NOT NULL DEFAULT '2026-Q1',
    avg_ltv NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    retention_rate NUMERIC(5,4) NOT NULL DEFAULT 0.85,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Pricing Margins Configs
CREATE TABLE IF NOT EXISTS analytics_pricing_margin_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    category TEXT NOT NULL,
    target_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 25.0,
    min_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 10.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Anomaly Rules
CREATE TABLE IF NOT EXISTS analytics_anomaly_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    metric TEXT NOT NULL,
    threshold_zscore NUMERIC(5,2) NOT NULL DEFAULT 3.0,
    sensitivity NUMERIC(5,4) NOT NULL DEFAULT 0.95,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Retention Configurations
CREATE TABLE IF NOT EXISTS analytics_retention_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cohort_type TEXT NOT NULL DEFAULT 'monthly',
    time_interval TEXT NOT NULL DEFAULT '30d',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- CLV Configurations
CREATE TABLE IF NOT EXISTS analytics_clv_configs (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    model TEXT NOT NULL DEFAULT 'pareto_nbd',
    prediction_horizon_days INT NOT NULL DEFAULT 365,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Industry Benchmarks
CREATE TABLE IF NOT EXISTS analytics_benchmarks (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    industry TEXT NOT NULL,
    metric_name TEXT NOT NULL,
    percentile_50 NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    percentile_90 NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- ML Feature Store
CREATE TABLE IF NOT EXISTS analytics_ml_features (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    feature_name TEXT NOT NULL,
    entity_type TEXT NOT NULL,
    value_type TEXT NOT NULL DEFAULT 'float',
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Quote Conversion Analytics
CREATE TABLE IF NOT EXISTS analytics_quote_conversions (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    quote_id VARCHAR(64) NOT NULL,
    converted BOOLEAN NOT NULL DEFAULT true,
    value NUMERIC(14,2) NOT NULL DEFAULT 0.0,
    conversion_time_hours NUMERIC(8,2) NOT NULL DEFAULT 24.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```


# =====================================================================
# 🧠 **AI, FORECASTING, DIGITAL TWIN & WEBHOOK DOMAIN TABLES**
# =====================================================================

## **10.1 Pricing Rules, Forecasting & Risk Assessments**
```sql
-- AI Pricing Rules
CREATE TABLE IF NOT EXISTS ai_pricing_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    rule_name TEXT NOT NULL,
    category TEXT,
    min_margin_pct NUMERIC(5,2) NOT NULL DEFAULT 15.0,
    max_discount_pct NUMERIC(5,2) NOT NULL DEFAULT 30.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Volume Rules
CREATE TABLE IF NOT EXISTS ai_volume_rules (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    min_quantity INT NOT NULL DEFAULT 10,
    discount_pct NUMERIC(5,2) NOT NULL DEFAULT 5.0,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Demand Forecasts
CREATE TABLE IF NOT EXISTS ai_demand_forecasts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    period TEXT NOT NULL DEFAULT '30d',
    forecasted_units INT NOT NULL DEFAULT 0,
    confidence_interval JSONB NOT NULL DEFAULT '{"lower": 0, "upper": 0}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Inventory Forecasts
CREATE TABLE IF NOT EXISTS ai_inventory_forecasts (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku TEXT NOT NULL,
    warehouse_id TEXT NOT NULL,
    projected_stockout_date TIMESTAMPTZ,
    reorder_quantity INT NOT NULL DEFAULT 100,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Churn Assessments
CREATE TABLE IF NOT EXISTS ai_churn_assessments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    customer_id TEXT NOT NULL,
    risk_score NUMERIC(5,4) NOT NULL DEFAULT 0.0,
    risk_factors JSONB NOT NULL DEFAULT '[]'::jsonb,
    recommended_action TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Fraud Assessments & Features
CREATE TABLE IF NOT EXISTS ai_fraud_assessments (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    transaction_id TEXT NOT NULL,
    risk_score NUMERIC(5,4) NOT NULL DEFAULT 0.0,
    flagged_rules JSONB NOT NULL DEFAULT '[]'::jsonb,
    action_taken TEXT NOT NULL DEFAULT 'allow',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS ai_fraud_features (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    feature_name TEXT NOT NULL,
    feature_value JSONB NOT NULL DEFAULT '{}'::jsonb,
    entity_type TEXT NOT NULL DEFAULT 'user',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```

## **10.2 Digital Twins, Procurement Bots, Support Categories & Webhooks**
```sql
-- Digital Twin Simulations
CREATE TABLE IF NOT EXISTS ai_digital_twin_simulations (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    simulation_name TEXT NOT NULL,
    scenario_params JSONB NOT NULL DEFAULT '{}'::jsonb,
    results JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'completed',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Autonomous Procurement Bots
CREATE TABLE IF NOT EXISTS ai_procurement_bots (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    bot_name TEXT NOT NULL,
    max_po_amount NUMERIC(14,2) NOT NULL DEFAULT 50000.0,
    autonomous_mode BOOLEAN NOT NULL DEFAULT false,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- AI Support Categories
CREATE TABLE IF NOT EXISTS ai_support_categories (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    name TEXT NOT NULL,
    description TEXT,
    priority TEXT NOT NULL DEFAULT 'medium',
    auto_assign_team TEXT,
    is_active BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Webhooks Configuration
CREATE TABLE IF NOT EXISTS analytics_webhooks (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    url TEXT NOT NULL,
    events JSONB NOT NULL DEFAULT '[]'::jsonb,
    secret TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Webhook Deliveries Log
CREATE TABLE IF NOT EXISTS analytics_webhook_deliveries (
    id VARCHAR(64) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    webhook_id VARCHAR(64) NOT NULL,
    event_type TEXT NOT NULL,
    status_code INT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    response_body TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
```
