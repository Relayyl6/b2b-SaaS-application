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

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    // Only statuses that can transition to Expired per the can_transition_to matrix:
    // Approved → Expired, Quoted → Expired
    let expirable_statuses: Vec<String> = vec![
        "approved".to_string(),
        "quoted".to_string(),
    ];

    let rows = sqlx::query!(
        r#"
        SELECT id, tenant_id, rfq_number, status, expires_at
        FROM rfq_requests
        WHERE expires_at <= NOW()
          AND status = ANY($1)
        LIMIT 500
        "#,
        &expirable_statuses as &[String],
    )
    .fetch_all(pool)
    .await?;

    let mut count: u64 = 0;

    for row in rows {
        let mut tx = pool.begin().await?;

        // Update status to expired
        let updated = sqlx::query(
            r#"
            UPDATE rfq_requests
            SET status = 'expired', updated_at = NOW()
            WHERE id = $1 AND status = ANY($2)
            "#
        )
        .bind(row.id)
        .bind(&expirable_statuses as &[String])
        .execute(&mut *tx)
        .await?;

        if updated.rows_affected() == 0 {
            // Race condition — another process already transitioned it
            tx.rollback().await.ok();
            continue;
        }

        // Write audit log entry
        sqlx::query(
            r#"
            INSERT INTO rfq_audit_logs (id, rfq_id, action, from_status, to_status, created_at)
            VALUES (gen_random_uuid(), $1, 'auto_expired', $2, 'expired', NOW())
            "#
        )
        .bind(row.id)
        .bind(row.status.clone())
        .execute(&mut *tx)
        .await
        .ok(); // Non-critical — don't fail the sweep if audit log insert fails

        // Insert outbox event
        let payload = serde_json::json!({
            "rfq_id": row.id,
            "tenant_id": row.tenant_id,
            "rfq_number": row.rfq_number,
            "previous_status": row.status,
            "new_status": "expired",
            "expires_at": row.expires_at,
            "timestamp": Utc::now()
        });

        platform::streams::insert_outbox_event(&mut tx, "rfq.expired", payload)
            .await
            .ok(); // Best-effort event — don't fail the status transition if outbox fails

        tx.commit().await?;
        count += 1;

        info!(
            rfq_id = %row.id,
            rfq_number = %row.rfq_number,
            tenant_id = %row.tenant_id,
            "RFQ auto-expired by sweeper"
        );
    }

    Ok(count)
}
