#[cfg(test)]
mod tests {
    use platform::tenant::{AuthMethod, PricingTier, TenantContext};
    use sqlx::postgres::PgPoolOptions;
    use uuid::Uuid;

    #[actix_web::test]
    #[ignore] // Requires live Postgres database with DATABASE_URL
    async fn test_rls_prevents_cross_tenant_access() {
        dotenvy::dotenv().ok();
        let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&db_url)
            .await
            .expect("Failed to connect to DB");

        sqlx::query("CREATE TABLE IF NOT EXISTS rls_test_items (id UUID PRIMARY KEY, tenant_id UUID NOT NULL, name TEXT NOT NULL)")
            .execute(&pool).await.unwrap();
        sqlx::query("ALTER TABLE rls_test_items ENABLE ROW LEVEL SECURITY").execute(&pool).await.unwrap();
        sqlx::query("ALTER TABLE rls_test_items FORCE ROW LEVEL SECURITY").execute(&pool).await.unwrap();
        sqlx::query("DROP POLICY IF EXISTS rls_test_items_isolation ON rls_test_items").execute(&pool).await.unwrap();
        sqlx::query("CREATE POLICY rls_test_items_isolation ON rls_test_items USING (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid) WITH CHECK (tenant_id = NULLIF(current_setting('app.current_tenant_id', true), '')::uuid)")
            .execute(&pool).await.unwrap();

        let tenant_a = Uuid::new_v4();
        let tenant_b = Uuid::new_v4();
        let ctx_a = TenantContext::new(tenant_a, None, PricingTier::Growth, vec!["*".into()], AuthMethod::Jwt);
        let ctx_b = TenantContext::new(tenant_b, None, PricingTier::Growth, vec!["*".into()], AuthMethod::Jwt);

        let mut tx_a = pool.begin().await.unwrap();
        ctx_a.apply_rls(&mut *tx_a).await.unwrap();
        sqlx::query("INSERT INTO rls_test_items (id, tenant_id, name) VALUES ($1, $2, 'Item A')")
            .bind(Uuid::new_v4()).bind(tenant_a).execute(&mut *tx_a).await.unwrap();
        tx_a.commit().await.unwrap();

        let mut tx_b = pool.begin().await.unwrap();
        ctx_b.apply_rls(&mut *tx_b).await.unwrap();
        sqlx::query("INSERT INTO rls_test_items (id, tenant_id, name) VALUES ($1, $2, 'Item B')")
            .bind(Uuid::new_v4()).bind(tenant_b).execute(&mut *tx_b).await.unwrap();
        tx_b.commit().await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        ctx_a.apply_rls(&mut *tx).await.unwrap();
        let count_a: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM rls_test_items")
            .fetch_one(&mut *tx).await.unwrap();
        assert_eq!(count_a.0, 1, "Tenant A should only see 1 item");
        tx.rollback().await.unwrap();

        let mut tx2 = pool.begin().await.unwrap();
        ctx_b.apply_rls(&mut *tx2).await.unwrap();
        let count_b: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM rls_test_items")
            .fetch_one(&mut *tx2).await.unwrap();
        assert_eq!(count_b.0, 1, "Tenant B should only see 1 item");
        tx2.rollback().await.unwrap();

        sqlx::query("DROP TABLE rls_test_items").execute(&pool).await.unwrap();
    }
}
