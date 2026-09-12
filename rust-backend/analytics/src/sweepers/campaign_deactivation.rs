use sqlx::PgPool;
use tracing::{error, info};

/// Auto-deactivates marketing campaigns whose `end_date` has passed.
pub async fn sweep_expired_campaigns(pool: PgPool) {
    match run_sweep(&pool).await {
        Ok(count) => {
            if count > 0 {
                info!(count = count, "Campaign deactivation sweep: {} campaigns deactivated", count);
            }
        }
        Err(e) => error!(error = %e, "Campaign deactivation sweep failed"),
    }
}

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query!(
        r#"
        UPDATE crm_campaigns
        SET status = 'completed', updated_at = NOW()
        WHERE end_date < NOW()
          AND status = 'active'
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
