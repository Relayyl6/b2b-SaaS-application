-- Align physical schema to the models.rs expectations

-- Fix supplier_inventory to support the rich Sync Request DTOs
ALTER TABLE supplier_inventory
ADD COLUMN IF NOT EXISTS product_name VARCHAR(255),
ADD COLUMN IF NOT EXISTS reserved INT DEFAULT 0,
ADD COLUMN IF NOT EXISTS price DECIMAL(10,2) DEFAULT 0.0,
ADD COLUMN IF NOT EXISTS currency VARCHAR(3) DEFAULT 'USD',
ADD COLUMN IF NOT EXISTS attributes JSONB,
ADD COLUMN IF NOT EXISTS last_synced_at TIMESTAMPTZ DEFAULT NOW(),
ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ DEFAULT NOW();

-- Fix kyc_documents to support the Enum Types and Status fields
ALTER TABLE kyc_documents
ADD COLUMN IF NOT EXISTS document_type VARCHAR(50),
ADD COLUMN IF NOT EXISTS verified_at TIMESTAMPTZ,
ADD COLUMN IF NOT EXISTS rejection_reason TEXT;
-- Fix suppliers table to support the db.rs expectations
ALTER TABLE suppliers
ADD COLUMN IF NOT EXISTS email VARCHAR(255),
ADD COLUMN IF NOT EXISTS phone VARCHAR(50),
ADD COLUMN IF NOT EXISTS currency VARCHAR(3) DEFAULT 'USD',
ADD COLUMN IF NOT EXISTS kyc_status VARCHAR(50) DEFAULT 'Pending',
ADD COLUMN IF NOT EXISTS platform_fee_percent DECIMAL(5,2) DEFAULT 5.0,
ADD COLUMN IF NOT EXISTS deleted_at TIMESTAMPTZ;

-- Note: We need postgis for the location column
CREATE EXTENSION IF NOT EXISTS postgis;
ALTER TABLE suppliers ADD COLUMN IF NOT EXISTS location geometry(Point, 4326);

-- Fix supplier_zones
ALTER TABLE supplier_zones
ADD COLUMN IF NOT EXISTS id UUID,
ADD COLUMN IF NOT EXISTS enabled BOOLEAN DEFAULT true;

-- Fix rental_policies
ALTER TABLE rental_policies
ADD COLUMN IF NOT EXISTS id UUID;

-- Fix rental_disputes
ALTER TABLE rental_disputes
ADD COLUMN IF NOT EXISTS transaction_id UUID,
ADD COLUMN IF NOT EXISTS amount DECIMAL(10,2),
ADD COLUMN IF NOT EXISTS currency VARCHAR(3) DEFAULT 'USD';

-- Fix outbox_events
ALTER TABLE outbox_events
ADD COLUMN IF NOT EXISTS retry_count INT DEFAULT 0,
ADD COLUMN IF NOT EXISTS max_retries INT DEFAULT 3;
