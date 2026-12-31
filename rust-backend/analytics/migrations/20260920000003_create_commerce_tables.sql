-- Migration: 20260920000003_create_commerce_tables.sql
-- Description: Central schema definition for B2B Commerce Workflows Domain
-- Enforces: Multi-Tenant Row-Level Security (RLS) on all tables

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
CREATE INDEX IF NOT EXISTS idx_commerce_orders_tenant ON commerce_orders (tenant_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_commerce_orders_buyer ON commerce_orders (tenant_id, buyer_id);
ALTER TABLE commerce_orders ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_orders ON commerce_orders
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_order_audit_order ON commerce_order_audit (tenant_id, order_id);
ALTER TABLE commerce_order_audit ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_order_audit ON commerce_order_audit
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_replenishments_tenant ON commerce_replenishments (tenant_id, next_run_at);
ALTER TABLE commerce_replenishments ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_replenishments ON commerce_replenishments
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_inventory_sku ON commerce_inventory_items (tenant_id, sku, warehouse_id);
ALTER TABLE commerce_inventory_items ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_inventory ON commerce_inventory_items
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_inventory_history_item ON commerce_inventory_history (tenant_id, inventory_item_id);
ALTER TABLE commerce_inventory_history ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_inventory_history ON commerce_inventory_history
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_transactions_order ON commerce_transactions (tenant_id, order_id);
ALTER TABLE commerce_transactions ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_transactions ON commerce_transactions
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_sagas_tenant ON commerce_checkout_sagas (tenant_id, status);
ALTER TABLE commerce_checkout_sagas ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_sagas ON commerce_checkout_sagas
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_tax_rules_lookup ON commerce_tax_rules (tenant_id, jurisdiction, category);
ALTER TABLE commerce_tax_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_tax_rules ON commerce_tax_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_ledger_tenant ON commerce_double_entry_ledger (tenant_id, account_code, created_at DESC);
ALTER TABLE commerce_double_entry_ledger ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_ledger ON commerce_double_entry_ledger
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_blanket_orders_buyer ON commerce_blanket_orders (tenant_id, buyer_id);
ALTER TABLE commerce_blanket_orders ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_blanket_orders ON commerce_blanket_orders
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_approval_rules_tenant ON commerce_approval_rules (tenant_id, threshold_amount);
ALTER TABLE commerce_approval_rules ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_approval_rules ON commerce_approval_rules
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);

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
CREATE INDEX IF NOT EXISTS idx_commerce_credit_terms_buyer ON commerce_credit_terms (tenant_id, buyer_id);
ALTER TABLE commerce_credit_terms ENABLE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation_commerce_credit_terms ON commerce_credit_terms
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid);
