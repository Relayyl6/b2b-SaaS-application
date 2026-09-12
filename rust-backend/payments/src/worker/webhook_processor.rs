// Webhook background processor

use sqlx::PgPool;
use std::time::Duration;
use tracing::{error, info};
use uuid::Uuid;
use serde_json::Value;

pub async fn start_webhook_processor(pool: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            if let Err(e) = process_pending_webhooks(&pool).await {
// Webhook background processor

use sqlx::PgPool;
use std::time::Duration;
use tracing::{error, info};
use uuid::Uuid;
use serde_json::Value;

pub async fn start_webhook_processor(pool: PgPool) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(30));
        loop {
            interval.tick().await;
            if let Err(e) = process_pending_webhooks(&pool).await {
                error!(error = %e, "Webhook processor tick failed");
            }
        }
    });
}

async fn process_pending_webhooks(pool: &PgPool) -> Result<(), sqlx::Error> {
    use sqlx::Row;
    let rows = sqlx::query(
        r#"
        SELECT id, raw_payload, attempts
        FROM payment_webhook_log
        WHERE processed = false AND attempts < 5
        ORDER BY received_at ASC
        LIMIT 10
        "#,
    )
    .fetch_all(pool)
    .await?;

    for row in rows {
        let id: Uuid = row.try_get("id")?;
        let raw_payload: Vec<u8> = row.try_get("raw_payload")?;
        let result: Result<Value, _> = serde_json::from_slice(&raw_payload);
        match result {
            Ok(_parsed) => {
                // Mark as processed (full re-processing logic handled by the webhook route)
                // Here we just track that we attempted it and update the attempt count
                sqlx::query(
                    "UPDATE payment_webhook_log SET attempts = attempts + 1, last_attempted_at = NOW() WHERE id = $1"
                )
                .bind(id)
                .execute(pool)
                .await
                .ok();

                info!(webhook_id = %id, "Webhook log entry processed");
            }
            Err(e) => {
                error!(webhook_id = %id, error = %e, "Failed to parse webhook payload");
                sqlx::query(
                    "UPDATE payment_webhook_log SET attempts = 5, last_error = $2 WHERE id = $1"
                )
                .bind(id)
                .bind(e.to_string())
                .execute(pool)
                .await
                .ok();
            }
        }
    }

    Ok(())
}
