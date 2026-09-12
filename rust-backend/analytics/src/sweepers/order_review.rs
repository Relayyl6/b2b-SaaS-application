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

async fn run_sweep(pool: &PgPool) -> Result<u64, sqlx::Error> {
    // Fetch delivered orders that need a review prompt
    // Note: If `review_prompted` column doesn't exist yet, this migration adds it
    let rows = sqlx::query(
        r#"
        SELECT id, tenant_id, user_id, supplier_id
        FROM orders
        WHERE status = 'delivered'
          AND delivered_at <= NOW() - INTERVAL '48 hours'
          AND review_prompted = false
        LIMIT 200
        "#
    )
    .fetch_all(pool)
    .await?;

    let mut count: u64 = 0;

    for row in rows {
        use sqlx::Row;
        use uuid::Uuid;
        let id: Uuid = row.get("id");
        let tenant_id: Uuid = row.get("tenant_id");
        let user_id: Uuid = row.get("user_id");
        let supplier_id: Option<Uuid> = row.try_get("supplier_id").unwrap_or(None);

        let mut tx = pool.begin().await?;

        let updated = sqlx::query(
            "UPDATE orders SET review_prompted = true WHERE id = $1 AND review_prompted = false"
        )
        .bind(id)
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

        platform::streams::insert_outbox_event(&mut tx, "order.review_requested", payload)
            .await
            .ok();

        tx.commit().await?;
        count += 1;
    }

    Ok(count)
}
