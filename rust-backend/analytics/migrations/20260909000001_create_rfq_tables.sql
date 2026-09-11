-- Migration: Create RFQ Lifecycle Tables
-- Key: UNIQUE (tenant_id, rfq_number), DOUBLE PRECISION for floats, tenant_sequences table

CREATE TABLE IF NOT EXISTS tenant_sequences (
    tenant_id      UUID         NOT NULL,
    sequence_name  VARCHAR(50)  NOT NULL,
    current_value  BIGINT       NOT NULL DEFAULT 0,
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, sequence_name)
);

CREATE TABLE IF NOT EXISTS rfq_requests (
    id                     UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id              UUID          NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    account_id             UUID          REFERENCES accounts(id) ON DELETE SET NULL,
    user_id                UUID          REFERENCES users(id) ON DELETE SET NULL,
    rfq_number             VARCHAR(50)   NOT NULL,
    status                 VARCHAR(50)   NOT NULL DEFAULT 'draft',
    total_value            BIGINT        NOT NULL DEFAULT 0,
    currency               VARCHAR(3)    NOT NULL DEFAULT 'USD',
    target_date            TIMESTAMPTZ,
    required_delivery_date TIMESTAMPTZ,
    shipping_address       JSONB,
    billing_address        JSONB,
    payment_terms          TEXT,
    delivery_terms         TEXT,
    notes                  TEXT,
    metadata               JSONB,
    expires_at             TIMESTAMPTZ,
    created_at             TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at             TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT rfq_requests_tenant_rfq_number_key UNIQUE (tenant_id, rfq_number)
);

CREATE INDEX IF NOT EXISTS rfq_requests_tenant_idx  ON rfq_requests(tenant_id);
CREATE INDEX IF NOT EXISTS rfq_requests_status_idx  ON rfq_requests(tenant_id, status);
CREATE INDEX IF NOT EXISTS rfq_requests_account_idx ON rfq_requests(account_id);

CREATE TABLE IF NOT EXISTS rfq_line_items (
    id                    UUID             PRIMARY KEY DEFAULT gen_random_uuid(),
    rfq_id                UUID             NOT NULL REFERENCES rfq_requests(id) ON DELETE CASCADE,
    tenant_id             UUID             NOT NULL,
    product_id            UUID,
    sku                   VARCHAR(100),
    name                  VARCHAR(255)     NOT NULL,
    description           TEXT,
    quantity              INTEGER          NOT NULL CHECK (quantity > 0),
    unit_price_cents      BIGINT           NOT NULL DEFAULT 0 CHECK (unit_price_cents >= 0),
    tax_rate              DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    tax_amount_cents      BIGINT           NOT NULL DEFAULT 0,
    discount_percentage   DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    discount_amount_cents BIGINT           NOT NULL DEFAULT 0,
    total_cents           BIGINT           NOT NULL DEFAULT 0,
    metadata              JSONB,
    created_at            TIMESTAMPTZ      NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS rfq_line_items_rfq_idx ON rfq_line_items(rfq_id);

CREATE TABLE IF NOT EXISTS rfq_quotes (
    id                 UUID             PRIMARY KEY DEFAULT gen_random_uuid(),
    rfq_id             UUID             NOT NULL REFERENCES rfq_requests(id) ON DELETE CASCADE,
    tenant_id          UUID             NOT NULL,
    vendor_id          UUID,
    quote_number       VARCHAR(50)      NOT NULL,
    status             VARCHAR(50)      NOT NULL DEFAULT 'draft',
    total_amount_cents BIGINT           NOT NULL DEFAULT 0,
    currency           VARCHAR(3)       NOT NULL DEFAULT 'USD',
    valid_until        TIMESTAMPTZ,
    payment_terms      TEXT,
    delivery_terms     TEXT,
    delivery_date      TIMESTAMPTZ,
    notes              TEXT,
    metadata           JSONB,
    created_at         TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ      NOT NULL DEFAULT NOW(),
    CONSTRAINT rfq_quotes_rfq_quote_number_key UNIQUE (rfq_id, quote_number)
);

CREATE INDEX IF NOT EXISTS rfq_quotes_rfq_idx    ON rfq_quotes(rfq_id);
CREATE INDEX IF NOT EXISTS rfq_quotes_status_idx ON rfq_quotes(tenant_id, status);

CREATE TABLE IF NOT EXISTS rfq_quote_items (
    id                    UUID             PRIMARY KEY DEFAULT gen_random_uuid(),
    quote_id              UUID             NOT NULL REFERENCES rfq_quotes(id) ON DELETE CASCADE,
    rfq_line_item_id      UUID             REFERENCES rfq_line_items(id),
    product_id            UUID,
    sku                   VARCHAR(100),
    name                  VARCHAR(255)     NOT NULL,
    quantity              INTEGER          NOT NULL CHECK (quantity > 0),
    unit_price_cents      BIGINT           NOT NULL CHECK (unit_price_cents >= 0),
    tax_rate              DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    tax_amount_cents      BIGINT           NOT NULL DEFAULT 0,
    discount_percentage   DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    discount_amount_cents BIGINT           NOT NULL DEFAULT 0,
    total_cents           BIGINT           NOT NULL DEFAULT 0,
    created_at            TIMESTAMPTZ      NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS rfq_quote_items_quote_idx ON rfq_quote_items(quote_id);

CREATE TABLE IF NOT EXISTS rfq_audit_logs (
    id          UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    rfq_id      UUID         NOT NULL REFERENCES rfq_requests(id) ON DELETE CASCADE,
    action      VARCHAR(100) NOT NULL,
    from_status VARCHAR(50),
    to_status   VARCHAR(50),
    user_id     UUID,
    changes     JSONB,
    reason      TEXT,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS rfq_audit_logs_rfq_idx  ON rfq_audit_logs(rfq_id);
CREATE INDEX IF NOT EXISTS rfq_audit_logs_user_idx ON rfq_audit_logs(user_id);
