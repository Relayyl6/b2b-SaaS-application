-- ============================================================================
-- setup_least_privilege_roles.sql
--
-- Provisions dedicated NOSUPERUSER / NOBYPASSRLS runtime roles for EVERY
-- microservice sharing the single PostgreSQL database (`neondb`).
--
-- Rule: Keep `neondb_owner` strictly for schema migrations (`sqlx::migrate!`).
-- Every running HTTP service connects with its own restricted `*_app` role so
-- PostgreSQL FORCE ROW LEVEL SECURITY physically blocks cross-tenant leaks.
--
-- Usage: Replace `CHANGE_ME_*` passwords before running as `neondb_owner`,
-- or pass via Vault / secret manager.
-- ============================================================================

DO $$
DECLARE
    role_name TEXT;
    roles TEXT[] := ARRAY[
        'analytics_app',
        'orders_app',
        'inventory_app',
        'products_app',
        'payments_app',
        'logistics_app',
        'suppliers_app',
        'notifications_app',
        'users_app',
        'tenants_app'
    ];
BEGIN
    FOREACH role_name IN ARRAY roles LOOP
        IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = role_name) THEN
            EXECUTE format(
                'CREATE ROLE %I LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS',
                role_name
            );
            RAISE NOTICE 'Created least-privilege role: % (set password with ALTER ROLE % PASSWORD ''...'')', role_name, role_name;
        ELSE
            EXECUTE format(
                'ALTER ROLE %I NOSUPERUSER NOCREATEDB NOCREATEROLE NOBYPASSRLS',
                role_name
            );
            RAISE NOTICE 'Hardened existing role: %', role_name;
        END IF;

        EXECUTE format('GRANT USAGE ON SCHEMA public, analytics TO %I', role_name);
        EXECUTE format('GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public, analytics TO %I', role_name);
        EXECUTE format('GRANT USAGE, SELECT, UPDATE ON ALL SEQUENCES IN SCHEMA public, analytics TO %I', role_name);

        -- Append-only security audit log: NO UPDATE/DELETE/TRUNCATE for runtime roles
        IF EXISTS (SELECT 1 FROM information_schema.tables WHERE table_schema = 'public' AND table_name = 'security_audit_logs') THEN
            EXECUTE format('REVOKE UPDATE, DELETE, TRUNCATE ON TABLE public.security_audit_logs FROM %I', role_name);
        END IF;
    END LOOP;
END
$$;
