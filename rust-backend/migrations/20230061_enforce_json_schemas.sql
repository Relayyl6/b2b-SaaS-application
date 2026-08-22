-- Enforce JSONB schema types for Supplier Management and fix schema gaps

-- 1. Webhook Configs: events must be a JSON array
ALTER TABLE webhook_configs
ADD CONSTRAINT check_webhook_events_is_array
CHECK (jsonb_typeof(events) = 'array');

-- 2. Rental Policies: rules must contain essential policy fields
ALTER TABLE rental_policies
ADD CONSTRAINT check_rental_rules_schema
CHECK (
    jsonb_typeof(rules) = 'object' AND
    rules ? 'cancellation_policy' AND
    rules ? 'deposit_required' AND
    rules ? 'max_rental_duration_days'
);

-- 3. Rental Disputes: data must contain essential dispute fields
ALTER TABLE rental_disputes
ADD CONSTRAINT check_rental_disputes_schema
CHECK (
    jsonb_typeof(data) = 'object' AND
    data ? 'reason' AND
    data ? 'description' AND
    data ? 'amount' AND
    data ? 'currency'
);

-- 4. Supplier Zones: Fix missing columns expected by db.rs and enforce object schema
ALTER TABLE supplier_zones
ADD COLUMN IF NOT EXISTS id UUID DEFAULT gen_random_uuid();

ALTER TABLE supplier_zones
ADD COLUMN IF NOT EXISTS enabled BOOLEAN DEFAULT true;

-- The db.rs writes: {"region_code": "...", "currency": "...", "enabled": ...} 
-- So zone_config is actually an object.
ALTER TABLE supplier_zones
DROP CONSTRAINT IF EXISTS check_supplier_zones_schema;

ALTER TABLE supplier_zones
ADD CONSTRAINT check_supplier_zones_schema
CHECK (
    jsonb_typeof(zone_config) = 'object' AND
    zone_config ? 'region_code' AND
    zone_config ? 'currency'
);

-- 5. Outbox Events: payload must be an object
ALTER TABLE outbox_events
ADD CONSTRAINT check_outbox_payload_schema
CHECK (jsonb_typeof(payload) = 'object');

-- 6. Suppliers table (if applicable)
-- E.g. enforcing address structure if it existed as a JSON column.
