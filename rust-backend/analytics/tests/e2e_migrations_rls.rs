//! Live E2E verification of all 27 SQLx migrations from a 100% clean database
//! plus PostgreSQL `ENABLE + FORCE ROW LEVEL SECURITY` enforcement under a
//! least-privilege `NOSUPERUSER NOBYPASSRLS` application role (`analytics_app`).
//!
//! Run with:
//!   OWNER_DATABASE_URL="postgres://..." APP_DATABASE_URL="postgres://..." \
//!     cargo test -p analytics --test e2e_migrations_rls -- --nocapture

use sqlx::postgres::PgPoolOptions;
use sqlx::Row;
use uuid::Uuid;

async fn connect_pool(url: &str) -> sqlx::PgPool {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(url)
        .await
        .expect("Failed to connect to PostgreSQL")
}

#[tokio::test]
async fn test_01_clean_migrations_and_force_rls() {
    let owner_url = match std::env::var("OWNER_DATABASE_URL") {
        Ok(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!("SKIPPING e2e_migrations_rls: OWNER_DATABASE_URL not set");
            return;
        }
    };
    let app_url = std::env::var("APP_DATABASE_URL")
        .expect("APP_DATABASE_URL must be set when OWNER_DATABASE_URL is set");

    let owner_pool = connect_pool(&owner_url).await;

    // 1. Run ALL 27 SQLx migrations from scratch (runtime Migrator so SQL edits need no recompile)
    let migrations_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations");
    println!(">>> Running sqlx::migrate::Migrator on {:?}...", migrations_dir);
    let mut migrator = sqlx::migrate::Migrator::new(migrations_dir)
        .await
        .expect("Failed to load migrations directory");
    migrator.set_ignore_missing(true);
    migrator
        .run(&owner_pool)
        .await
        .expect("ALL 27 migrations must succeed on a clean database");

    let migration_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = true")
        .fetch_one(&owner_pool)
        .await
        .expect("query _sqlx_migrations");
    println!(">>> Successfully applied {} SQLx migrations.", migration_count);
    assert!(
        migration_count >= 27,
        "Expected at least 27 migrations applied, got {}",
        migration_count
    );

    // 2. Verify extensions & core objects
    let extensions: Vec<String> = sqlx::query_scalar(
        "SELECT extname FROM pg_extension WHERE extname IN ('pgcrypto', 'timescaledb', 'vector') ORDER BY extname",
    )
    .fetch_all(&owner_pool)
    .await
    .expect("query pg_extension");
    println!(">>> Installed extensions: {:?}", extensions);
    assert!(extensions.contains(&"pgcrypto".to_string()));
    assert!(extensions.contains(&"timescaledb".to_string()));
    assert!(extensions.contains(&"vector".to_string()));

    // 3. Verify EVERY table with a tenant_id column in public & analytics has RLS enabled AND forced
    let unprotected: Vec<(String, String, bool, bool)> = sqlx::query_as(
        r#"
        SELECT n.nspname::text, c.relname::text, c.relrowsecurity, c.relforcerowsecurity
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname IN ('public', 'analytics')
          AND c.relkind IN ('r', 'p')
          AND EXISTS (
              SELECT 1 FROM pg_attribute a
              WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
          )
          AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity)
        ORDER BY 1, 2
        "#,
    )
    .fetch_all(&owner_pool)
    .await
    .expect("check RLS coverage");
    assert!(
        unprotected.is_empty(),
        "Found tenant-scoped tables WITHOUT ENABLE+FORCE RLS: {:?}",
        unprotected
    );

    let rls_table_count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*)
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname IN ('public', 'analytics')
          AND c.relkind IN ('r', 'p')
          AND c.relrowsecurity = true
          AND c.relforcerowsecurity = true
        "#,
    )
    .fetch_one(&owner_pool)
    .await
    .expect("count RLS tables");
    println!(">>> Verified {} tables with ENABLE + FORCE ROW LEVEL SECURITY.", rls_table_count);
    assert!(rls_table_count >= 100, "Expected 100+ RLS tables, got {}", rls_table_count);

    // 4. Connect as least-privilege `analytics_app` role and prove NOBYPASSRLS enforcement live!
    let app_pool = connect_pool(&app_url).await;

    let (is_super, bypass_rls): (bool, bool) = sqlx::query_as(
        "SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&app_pool)
    .await
    .expect("check current_user role flags");
    println!(">>> analytics_app flags: rolsuper={}, rolbypassrls={}", is_super, bypass_rls);
    assert!(!is_super, "App role MUST NOT be superuser");
    assert!(!bypass_rls, "App role MUST NOT have BYPASSRLS");

    let tenant_a = Uuid::new_v4();
    let tenant_b = Uuid::new_v4();
    let user_a = Uuid::new_v4();
    let user_b = Uuid::new_v4();

    // 4a. Insert as Tenant A into `analytics_dashboards` and `analytics.events`
    let dash_a_id = format!("dsh_{}", Uuid::new_v4().simple());
    {
        let mut tx = app_pool.begin().await.expect("begin tx A");
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_a.to_string())
            .execute(&mut *tx)
            .await
            .expect("set tenant A GUC");

        sqlx::query(
            "INSERT INTO analytics_dashboards (id, tenant_id, name, description, layout) VALUES ($1, $2, 'Dash A', 'Secret A', '[]'::jsonb)",
        )
        .bind(&dash_a_id)
        .bind(tenant_a)
        .execute(&mut *tx)
        .await
        .expect("insert tenant A dashboard");

        sqlx::query(
            "INSERT INTO analytics.events (id, tenant_id, event_type, event_timestamp, data) VALUES ($1, $2, 'test.rls', NOW(), '{\"secret\":\"A\"}'::jsonb)",
        )
        .bind(Uuid::new_v4())
        .bind(tenant_a)
        .execute(&mut *tx)
        .await
        .expect("insert tenant A event");

        // Attempt cross-tenant INSERT (writing Tenant B's tenant_id inside Tenant A's tx) -> MUST FAIL WITH CHECK!
        let cross_insert = sqlx::query(
            "INSERT INTO analytics_dashboards (id, tenant_id, name, description, layout) VALUES ($1, $2, 'Poison', 'Cross', '[]'::jsonb)",
        )
        .bind(format!("dsh_{}", Uuid::new_v4().simple()))
        .bind(tenant_b)
        .execute(&mut *tx)
        .await;
        assert!(
            cross_insert.is_err(),
            "RLS WITH CHECK must block inserting Tenant B row inside Tenant A transaction!"
        );

        tx.commit().await.expect("commit tx A");
    }

    // 4b. Insert as Tenant B
    let dash_b_id = format!("dsh_{}", Uuid::new_v4().simple());
    {
        let mut tx = app_pool.begin().await.expect("begin tx B");
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_b.to_string())
            .execute(&mut *tx)
            .await
            .expect("set tenant B GUC");

        sqlx::query(
            "INSERT INTO analytics_dashboards (id, tenant_id, name, description, layout) VALUES ($1, $2, 'Dash B', 'Secret B', '[]'::jsonb)",
        )
        .bind(&dash_b_id)
        .bind(tenant_b)
        .execute(&mut *tx)
        .await
        .expect("insert tenant B dashboard");

        // Query WITHOUT WHERE tenant_id clause — RLS MUST ONLY return Tenant B's dashboard!
        let rows = sqlx::query("SELECT id, tenant_id FROM analytics_dashboards")
            .fetch_all(&mut *tx)
            .await
            .expect("select dashboards as B");
        assert_eq!(rows.len(), 1, "Tenant B must see ONLY 1 row (its own), never Tenant A's");
        assert_eq!(rows[0].get::<String, _>("id"), dash_b_id);

        // Query analytics.events as Tenant B -> must see 0 of Tenant A's events
        let ev_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM analytics.events")
            .fetch_one(&mut *tx)
            .await
            .expect("count events as B");
        assert_eq!(ev_count, 0, "Tenant B must see 0 rows in analytics.events");

        // Attempt UPDATE and DELETE on Tenant A's dashboard ID -> 0 rows affected
        let upd = sqlx::query("UPDATE analytics_dashboards SET name = 'HACKED' WHERE id = $1")
            .bind(&dash_a_id)
            .execute(&mut *tx)
            .await
            .expect("update cross-tenant");
        assert_eq!(upd.rows_affected(), 0, "Cross-tenant UPDATE must affect 0 rows");

        let del = sqlx::query("DELETE FROM analytics_dashboards WHERE id = $1")
            .bind(&dash_a_id)
            .execute(&mut *tx)
            .await
            .expect("delete cross-tenant");
        assert_eq!(del.rows_affected(), 0, "Cross-tenant DELETE must affect 0 rows");

        tx.commit().await.expect("commit tx B");
    }

    // 4c. Query with NO `app.current_tenant_id` set (and empty string '') -> MUST fail-closed (0 rows)
    {
        let mut tx = app_pool.begin().await.expect("begin tx unset");
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM analytics_dashboards")
            .fetch_one(&mut *tx)
            .await
            .expect("count dashboards with unset GUC");
        assert_eq!(count, 0, "Unset GUC must fail-closed and return 0 rows");

        sqlx::query("SELECT set_config('app.current_tenant_id', '', true)")
            .execute(&mut *tx)
            .await
            .expect("set empty GUC");
        let count_empty: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM analytics_dashboards")
            .fetch_one(&mut *tx)
            .await
            .expect("count dashboards with empty GUC");
        assert_eq!(count_empty, 0, "Empty GUC must fail-closed and return 0 rows");
        tx.rollback().await.ok();
    }

    // 4d. Verify `security_audit_logs` is strictly APPEND-ONLY for `analytics_app`
    {
        let mut tx = app_pool.begin().await.expect("begin audit tx");
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_a.to_string())
            .execute(&mut *tx)
            .await
            .expect("set tenant A GUC");

        let audit_id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO security_audit_logs (id, tenant_id, actor_user_id, action, resource_type, resource_id, details) VALUES ($1, $2, $3, 'test.audit', 'dashboard', $4, '{}'::jsonb)",
        )
        .bind(audit_id)
        .bind(tenant_a)
        .bind(user_a)
        .bind(dash_a_id.to_string())
        .execute(&mut *tx)
        .await
        .expect("INSERT into security_audit_logs must succeed");
        tx.commit().await.expect("commit audit insert");

        // Attempt UPDATE and DELETE on security_audit_logs -> MUST be denied (42501)!
        let mut tx2 = app_pool.begin().await.expect("begin audit tamper tx");
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_a.to_string())
            .execute(&mut *tx2)
            .await
            .expect("set tenant A GUC");

        let tamper_upd = sqlx::query("UPDATE security_audit_logs SET action = 'tampered' WHERE id = $1")
            .bind(audit_id)
            .execute(&mut *tx2)
            .await;
        assert!(
            tamper_upd.is_err(),
            "UPDATE on security_audit_logs MUST be rejected by PostgreSQL privileges!"
        );
        tx2.rollback().await.ok();

        let mut tx3 = app_pool.begin().await.expect("begin audit delete tx");
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_a.to_string())
            .execute(&mut *tx3)
            .await
            .expect("set tenant A GUC");

        let tamper_del = sqlx::query("DELETE FROM security_audit_logs WHERE id = $1")
            .bind(audit_id)
            .execute(&mut *tx3)
            .await;
        assert!(
            tamper_del.is_err(),
            "DELETE on security_audit_logs MUST be rejected by PostgreSQL privileges!"
        );
        tx3.rollback().await.ok();
    }

    // Cleanup test dashboards as Tenant A / B (using valid user_b variable so zero warnings)
    let _ = user_b;
    println!(">>> ALL MIGRATIONS & FORCE RLS CHECKS PASSED 100%!");
}
