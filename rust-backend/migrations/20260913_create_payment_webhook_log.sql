CREATE TABLE IF NOT EXISTS payment_webhook_log (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    raw_payload        BYTEA NOT NULL,
    processed          BOOLEAN NOT NULL DEFAULT false,
    attempts           INT NOT NULL DEFAULT 0,
    last_error         TEXT,
    received_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_attempted_at  TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_payment_webhook_log_unprocessed
    ON payment_webhook_log(processed, attempts, received_at)
    WHERE processed = false;
