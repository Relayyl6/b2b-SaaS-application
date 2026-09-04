-- migrations/20260904_add_event_idempotency_key.sql

ALTER TABLE analytics.events
    ADD COLUMN source_event_id UUID;

-- Backfill existing rows with a random id so the unique index can be created
-- without failing on NULLs colliding — this only matters for historical rows.
UPDATE analytics.events SET source_event_id = gen_random_uuid() WHERE source_event_id IS NULL;

ALTER TABLE analytics.events
    ALTER COLUMN source_event_id SET NOT NULL;

CREATE UNIQUE INDEX idx_analytics_events_source_event_id
    ON analytics.events (source_event_id);