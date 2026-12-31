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

const CAMPAIGN_SWEEPER_LOCK_KEY: i64 = 0x414E_414C_0001;

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let Some(lock_tx) = crate::db::try_acquire_job_lock(pool, CAMPAIGN_SWEEPER_LOCK_KEY).await? else {
        return Ok(0);
    };
    let tenants = crate::db::list_active_tenants(pool).await.unwrap_or_default();
    let mut total: u64 = 0;

    for tenant_id in tenants {
        let mut tx = pool.begin().await?;
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_id.to_string())
            .execute(&mut *tx)
            .await?;

        let result = sqlx::query(
            r#"
            UPDATE crm_campaigns
            SET status = 'completed', updated_at = NOW()
            WHERE tenant_id = $1
              AND end_date < NOW()
              AND status = 'active'
            "#
        )
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        total += result.rows_affected();
    }

    lock_tx.commit().await?;
    Ok(total)
}
