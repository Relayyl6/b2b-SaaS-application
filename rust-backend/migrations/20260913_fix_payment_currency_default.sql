-- Fix default currency (data fix for existing rows is intentionally omitted)
ALTER TABLE payment_intents ALTER COLUMN currency SET DEFAULT 'USD';
