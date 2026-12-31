-- ==========================
-- 0. Setup: extensions & schemas
-- ==========================

CREATE EXTENSION IF NOT EXISTS timescaledb;
CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE SCHEMA IF NOT EXISTS raw;
CREATE SCHEMA IF NOT EXISTS analytics;
CREATE SCHEMA IF NOT EXISTS derived;

SET LOCAL search_path = public, analytics, derived, raw;

-- ==========================
-- 1. Raw events table (single unified event stream)
-- ==========================

CREATE TABLE IF NOT EXISTS analytics.events (
    id UUID NOT NULL DEFAULT gen_random_uuid(),
    event_type TEXT NOT NULL,
    event_timestamp TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    data JSONB NOT NULL,
    PRIMARY KEY (id, event_timestamp)
);

-- Ensure any pre-existing unique index without the partitioning column does not block hypertable conversion
DO $$
BEGIN
    IF EXISTS (
        SELECT 1 FROM pg_indexes
        WHERE schemaname = 'analytics'
          AND tablename = 'events'
          AND indexname = 'idx_analytics_events_source_event_id'
    ) THEN
        DROP INDEX analytics.idx_analytics_events_source_event_id;
        CREATE UNIQUE INDEX idx_analytics_events_source_event_id
            ON analytics.events (source_event_id, event_timestamp);
    END IF;
END
$$;

-- Creating a hypertable for time-series analytics
SELECT create_hypertable(
    'analytics.events',
    'event_timestamp',
    if_not_exists => TRUE,
    migrate_data => TRUE
);

-- Indices (explicitly schema-qualified)
CREATE INDEX IF NOT EXISTS idx_events_type ON analytics.events (event_type);
CREATE INDEX IF NOT EXISTS idx_events_timestamp ON analytics.events (event_timestamp DESC);
