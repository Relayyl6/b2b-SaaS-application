-- ============================================================================
-- Least-privilege runtime role for the Analytics microservice (AUD-01, AUD-26)
-- ============================================================================
-- Migrations run as the schema owner (`analytics_user`); the running
-- `analytics` service MUST connect as `analytics_app` (NOSUPERUSER NOBYPASSRLS)
-- so PostgreSQL Row-Level Security (ENABLE + FORCE) is strictly enforced.

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'analytics_app') THEN
        CREATE ROLE analytics_app LOGIN
            PASSWORD 'analytics_app_change_me_in_prod'
            NOSUPERUSER
            NOCREATEDB
            NOCREATEROLE
            NOREPLICATION
            NOBYPASSRLS;
    END IF;
END
$$;

GRANT CONNECT ON DATABASE commerce_analytics TO analytics_app;

CREATE SCHEMA IF NOT EXISTS analytics;
GRANT USAGE ON SCHEMA public, analytics TO analytics_app;

-- Default privileges for tables/sequences created by migrations
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO analytics_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE, SELECT ON SEQUENCES TO analytics_app;

ALTER DEFAULT PRIVILEGES IN SCHEMA analytics
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO analytics_app;
ALTER DEFAULT PRIVILEGES IN SCHEMA analytics
    GRANT USAGE, SELECT ON SEQUENCES TO analytics_app;
