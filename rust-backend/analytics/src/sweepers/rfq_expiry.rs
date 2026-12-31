#![allow(unused)]
use chrono::Utc;
use sqlx::PgPool;
use tracing::{error, info, warn};
use uuid::Uuid;

/// Transitions all RFQ requests whose `expires_at` has passed to `expired` status.
/// Runs on a schedule; only affects rows in statuses that can legally transition to Expired.
/// According to the transition matrix: Approved and Quoted can transition to Expired.
pub async fn sweep_expired_rfqs(pool: PgPool) {
    match run_sweep(&pool).await {
        Ok(count) => {
            if count > 0 {
                info!(count = count, "RFQ expiry sweep: {} RFQs expired", count);
            }
        }
        Err(e) => error!(error = %e, "RFQ expiry sweep failed"),
    }
}

const RFQ_EXPIRY_SWEEPER_LOCK_KEY: i64 = 0x414E_414C_0003;

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let Some(lock_tx) = crate::db::try_acquire_job_lock(pool, RFQ_EXPIRY_SWEEPER_LOCK_KEY).await? else {
        return Ok(0);
    };

    let expirable_statuses: Vec<String> = vec![
        "approved".to_string(),
        "quoted".to_string(),
    ];

    let tenants = crate::db::list_active_tenants(pool).await.unwrap_or_default();
    let mut count: u64 = 0;

    for active_tenant in tenants {
        let mut scan_tx = pool.begin().await?;
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(active_tenant.to_string())
            .execute(&mut *scan_tx)
            .await?;

        let rows = sqlx::query(
            r#"
            SELECT id, tenant_id, rfq_number, status, expires_at
            FROM rfq_requests
            WHERE tenant_id = $1
              AND expires_at <= NOW()
              AND status = ANY($2)
            LIMIT 500
            "#
        )
        .bind(active_tenant)
        .bind(&expirable_statuses as &[String])
        .fetch_all(&mut *scan_tx)
        .await?;
        let _ = scan_tx.commit().await;

        for row in rows {
            use sqlx::Row;
            let id: Uuid = row.get("id");
            let tenant_id: Uuid = row.get("tenant_id");
            let rfq_number: String = row.get("rfq_number");
            let status: String = row.get("status");
            let expires_at: Option<chrono::DateTime<Utc>> = row.get("expires_at");

            let mut tx = pool.begin().await?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await?;

            let updated = sqlx::query(
                r#"
                UPDATE rfq_requests
                SET status = 'expired', updated_at = NOW()
                WHERE id = $1 AND tenant_id = $2 AND status = ANY($3)
                "#
            )
            .bind(id)
            .bind(tenant_id)
            .bind(&expirable_statuses as &[String])
            .execute(&mut *tx)
            .await?;

            if updated.rows_affected() == 0 {
                tx.rollback().await.ok();
                continue;
            }

            sqlx::query("SAVEPOINT sp_audit").execute(&mut *tx).await?;
            if let Err(e) = sqlx::query(
                r#"
                INSERT INTO rfq_audit_logs (id, tenant_id, rfq_id, action, from_status, to_status, created_at)
                VALUES (gen_random_uuid(), $1, $2, 'auto_expired', $3, 'expired', NOW())
                "#
            )
            .bind(tenant_id)
            .bind(id)
            .bind(status.clone())
            .execute(&mut *tx)
            .await {
                warn!(rfq_id = %id, error = %e, "Failed to insert rfq_audit_logs entry");
                sqlx::query("ROLLBACK TO SAVEPOINT sp_audit").execute(&mut *tx).await?;
            } else {
                sqlx::query("RELEASE SAVEPOINT sp_audit").execute(&mut *tx).await?;
            }

            let payload = serde_json::json!({
                "rfq_id": id,
                "tenant_id": tenant_id,
                "rfq_number": rfq_number,
                "previous_status": status,
                "new_status": "expired",
                "expires_at": expires_at,
                "timestamp": Utc::now()
            });

            crate::db::sync_central_event(&mut tx, tenant_id, "rfq.expired", payload).await;

            tx.commit().await?;
            count += 1;

            info!(
                rfq_id = %id,
                rfq_number = %rfq_number,
                tenant_id = %tenant_id,
                "RFQ auto-expired by sweeper"
            );
        }
    }

    lock_tx.commit().await?;
    Ok(count)
}

