use sqlx::PgPool;
use tokio::time::{interval, Duration};
use tracing::{info, error};

pub async fn start_reconciliation_cron(pool: PgPool) {
    // Run the sweeper every hour in production, but for testing purposes we'll set it to 10 minutes
    let mut ticker = interval(Duration::from_secs(600));

    loop {
        ticker.tick().await;
        info!("Starting tier reconciliation sweep...");

        // Query to disable advanced webhooks for tenants that have downgraded to the Free tier.
        // We join across the tenants, suppliers, and webhook_configs tables.
        let query = r#"
            UPDATE webhook_configs wc
            SET active = false, updated_at = NOW()
            FROM suppliers s
            JOIN tenants t ON s.tenant_id = t.id
            WHERE wc.supplier_id = s.id
              AND t.tier = 'Free'
              AND wc.active = true
        "#;

        match sqlx::query(query).execute(&pool).await {
            Ok(result) => {
                let rows = result.rows_affected();
                if rows > 0 {
                    info!("Reconciliation complete: Disabled {} premium webhooks for downgraded Free-tier tenants.", rows);
                } else {
                    info!("Reconciliation complete: No capacity violations found.");
                }
            },
            Err(e) => {
                error!("Reconciliation sweep failed during database execution: {}", e);
            }
        }
    }
}
