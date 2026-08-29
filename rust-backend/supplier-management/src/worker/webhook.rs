use sqlx::{PgPool, Row};
use reqwest::Client;
use tracing::{info, error};
use chrono::Utc;
use serde_json::Value;

use crate::models::WebhookConfig;
use crate::error::SupplierError;

pub struct WebhookRetryWorker {
    pool: PgPool,
    client: Client,
}

impl WebhookRetryWorker {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            client: Client::new(),
        }
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Webhook retry worker started");

        loop {
            if let Err(e) = self.process_retries().await {
                error!("Error processing webhook retries: {}", e);
            }
            tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
        }
    }

    async fn process_retries(&self) -> Result<(), SupplierError> {
        let mut tx = self.pool.begin()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        // Get pending retries
        let retries = sqlx::query(
            r#"
            SELECT 
                id, webhook_id, supplier_id, event_type, payload, attempts, next_retry_at
            FROM webhook_retry_queue 
            WHERE next_retry_at <= NOW() AND attempts < 5
            ORDER BY next_retry_at ASC
            LIMIT 100
            FOR UPDATE SKIP LOCKED
            "#
        )
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        if retries.is_empty() {
            return Ok(());
        }

        info!("Processing {} webhook retries", retries.len());

        for row in retries {
            let id: uuid::Uuid = row.get("id");
            let webhook_id: uuid::Uuid = row.get("webhook_id");
<<<<<<< HEAD
            let _supplier_id: uuid::Uuid = row.get("supplier_id");
=======
            let supplier_id: uuid::Uuid = row.get("supplier_id");
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
            let event_type: String = row.get("event_type");
            let payload: serde_json::Value = row.get("payload");
            let attempts: i32 = row.get("attempts");

            // Get webhook config
            let config = sqlx::query_as::<_, WebhookConfig>(
                r#"
                SELECT 
                    id, supplier_id, target_url, hmac_secret, events,
                    retry_count, timeout_seconds, active, created_at, updated_at
                FROM webhook_configs 
                WHERE id = $1 AND active = true
                "#
            )
            .bind(webhook_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

            if let Some(config) = config {
                let result = self.retry_webhook(&config, &event_type, &payload).await;

                match result {
                    Ok(_) => {
                        // Remove from retry queue
                        sqlx::query("DELETE FROM webhook_retry_queue WHERE id = $1")
                            .bind(id)
                            .execute(&mut *tx)
                            .await
                            .map_err(|e| SupplierError::Database(e.to_string()))?;

                        info!("Webhook retry succeeded: {}", id);
                    }
                    Err(e) => {
                        let next_attempt = attempts + 1;
                        let delay = 60 * 2_i64.pow((next_attempt - 1) as u32);

                        sqlx::query(
                            r#"
                            UPDATE webhook_retry_queue 
                            SET attempts = $1, next_retry_at = NOW() + ($2 || ' seconds')::INTERVAL,
                                error_message = $3
                            WHERE id = $4
                            "#
                        )
                        .bind(next_attempt)
                        .bind(delay)
                        .bind(e.to_string())
                        .bind(id)
                        .execute(&mut *tx)
                        .await
                        .map_err(|e| SupplierError::Database(e.to_string()))?;

                        error!("Webhook retry {} failed: {}", id, e);
                    }
                }
            } else {
                // Configuration deleted or inactive
                sqlx::query("DELETE FROM webhook_retry_queue WHERE id = $1")
                    .bind(id)
                    .execute(&mut *tx)
                    .await
                    .map_err(|e| SupplierError::Database(e.to_string()))?;
            }
        }

        tx.commit()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        Ok(())
    }

    async fn retry_webhook(
        &self,
        config: &WebhookConfig,
        event_type: &str,
        payload: &Value,
    ) -> Result<(), SupplierError> {
        let webhook_payload = serde_json::json!({
            "event_type": event_type,
            "timestamp": Utc::now().to_rfc3339(),
            "webhook_id": config.id,
            "supplier_id": config.supplier_id,
            "data": payload,
            "is_retry": true,
        });

        let response = self.client
            .post(&config.target_url)
            .header("Content-Type", "application/json")
            .header("X-Webhook-ID", config.id.to_string())
            .header("X-Webhook-Event", event_type)
            .timeout(std::time::Duration::from_secs(config.timeout_seconds as u64))
            .json(&webhook_payload)
            .send()
            .await
            .map_err(|e| SupplierError::WebhookDelivery(e.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(SupplierError::WebhookDelivery(
                format!("Webhook returned {}: {}", status, body)
            ));
        }

        Ok(())
    }
}
