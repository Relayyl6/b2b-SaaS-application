CREATE TABLE IF NOT EXISTS payment_ledger (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id          UUID NOT NULL,
    payment_intent_id  UUID NOT NULL,
    debit_account      TEXT NOT NULL,
    credit_account     TEXT NOT NULL,
    amount_cents       BIGINT NOT NULL,
    currency           TEXT NOT NULL DEFAULT 'USD',
    description        TEXT NOT NULL,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_payment_ledger_intent ON payment_ledger(payment_intent_id);
CREATE INDEX IF NOT EXISTS idx_payment_ledger_tenant ON payment_ledger(tenant_id);
