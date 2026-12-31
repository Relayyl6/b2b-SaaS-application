CREATE INDEX IF NOT EXISTS idx_rfq_requests_expiry
    ON rfq_requests(expires_at, status)
    WHERE expires_at IS NOT NULL;
