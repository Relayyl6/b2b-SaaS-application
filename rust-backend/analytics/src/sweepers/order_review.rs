use chrono::Utc;
use sqlx::PgPool;
use tracing::{error, info};

/// Emits `order.review_requested` outbox events for orders delivered 48+ hours ago
/// that have not yet had a review prompt sent.
pub async fn sweep_review_prompts(pool: PgPool) {
    match run_sweep(&pool).await {
        Ok(count) => {
            if count > 0 {
                info!(count = count, "Review prompt sweep: {} prompts queued", count);
            }
        }
        Err(e) => error!(error = %e, "Review prompt sweep failed"),
    }
}

const ORDER_REVIEW_SWEEPER_LOCK_KEY: i64 = 0x414E_414C_0002;

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let Some(lock_tx) = crate::db::try_acquire_job_lock(pool, ORDER_REVIEW_SWEEPER_LOCK_KEY).await? else {
        return Ok(0);
    };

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
            SELECT id, tenant_id, user_id, supplier_id
            FROM orders
            WHERE tenant_id = $1
              AND status::text = 'delivered'
              AND delivered_at <= NOW() - INTERVAL '48 hours'
              AND review_prompted = false
            LIMIT 200
            "#
        )
        .bind(active_tenant)
        .fetch_all(&mut *scan_tx)
        .await?;
        let _ = scan_tx.commit().await;

        for row in rows {
            use sqlx::Row;
            use uuid::Uuid;
            let id: Uuid = row.get("id");
            let tenant_id: Uuid = row.get("tenant_id");
            let user_id: Option<Uuid> = row.try_get("user_id").unwrap_or(None);
            let supplier_id: Option<Uuid> = row.try_get("supplier_id").unwrap_or(None);

            let mut tx = pool.begin().await?;
            sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
                .bind(tenant_id.to_string())
                .execute(&mut *tx)
                .await?;

            let updated = sqlx::query(
                "UPDATE orders SET review_prompted = true WHERE id = $1 AND tenant_id = $2 AND review_prompted = false"
            )
            .bind(id)
            .bind(tenant_id)
            .execute(&mut *tx)
            .await?;

            if updated.rows_affected() == 0 {
                tx.rollback().await.ok();
                continue;
            }

            let payload = serde_json::json!({
                "tenant_id": tenant_id,
                "order_id": id,
                "user_id": user_id,
                "supplier_id": supplier_id,
                "timestamp": Utc::now()
            });

            crate::db::sync_central_event(&mut tx, tenant_id, "order.review_requested", payload).await;

            tx.commit().await?;
            count += 1;
        }
    }

    lock_tx.commit().await?;
    Ok(count)
}
