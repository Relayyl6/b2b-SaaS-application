use sqlx::PgPool;
<<<<<<< HEAD
use redis::RedisResult;
use serde_json::Value;
use tracing::{info, error};
use reqwest::Client as HttpClient;
use chrono::Utc;

use crate::models::WebhookConfig;
=======
use redis::{Client, AsyncCommands, RedisResult, Msg};
use serde_json::Value;
use tracing::{info, error, warn};
use std::sync::Arc;
use reqwest::Client as HttpClient;
use chrono::Utc;

use crate::models::{WebhookConfig, WebhookDeliveryStatus};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use crate::error::SupplierError;

pub struct RedisSubscriber {
    pool: PgPool,
    client: HttpClient,
    stream_key: String,
    consumer_group: String,
    consumer_name: String,
    redis_client: redis::Client,
}

impl RedisSubscriber {
    pub async fn new(
        redis_url: &str,
        pool: PgPool,
        stream_key: &str,
        consumer_group: &str,
        consumer_name: &str,
    ) -> Result<Self, String> {
        let redis_client = redis::Client::open(redis_url)
            .map_err(|e| format!("Failed to connect to Redis: {}", e))?;

        // Create consumer group if it doesn't exist
        let mut conn = redis_client.get_connection()
            .map_err(|e| format!("Failed to get Redis connection: {}", e))?;

        let _: RedisResult<()> = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(stream_key)
            .arg(consumer_group)
            .arg("0")
            .arg("MKSTREAM")
            .query(&mut conn);

        Ok(Self {
            pool,
            client: HttpClient::new(),
            stream_key: stream_key.to_string(),
            consumer_group: consumer_group.to_string(),
            consumer_name: consumer_name.to_string(),
            redis_client,
        })
    }

    pub async fn listen(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Redis subscriber listening on stream: {}", self.stream_key);

        let mut conn = self.redis_client.get_connection()
            .map_err(|e| format!("Failed to get Redis connection: {}", e))?;

        loop {
            let result: RedisResult<Vec<(String, Vec<(String, Vec<(String, String)>)>)>> = redis::cmd("XREADGROUP")
                .arg("GROUP")
                .arg(&self.consumer_group)
                .arg(&self.consumer_name)
                .arg("COUNT")
                .arg(10)
                .arg("BLOCK")
                .arg(1000) // 1 second timeout
                .arg("STREAMS")
                .arg(&self.stream_key)
                .arg(">")
                .query(&mut conn);

            match result {
                Ok(messages) => {
<<<<<<< HEAD
                    for (_stream, entries) in messages {
=======
                    for (stream, entries) in messages {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
                        for (id, fields) in entries {
                            if let Err(e) = self.process_message(&mut conn, &id, fields).await {
                                error!("Error processing message {}: {}", id, e);
                            }
                        }
                    }
                }
                Err(e) => {
                    if e.is_io_error() {
                        error!("Redis connection error: {}", e);
                        // Reconnect
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                        continue;
                    }
                    error!("Redis error: {}", e);
                }
            }
        }
    }

    async fn process_message(
        &self,
        conn: &mut redis::Connection,
        message_id: &str,
        fields: Vec<(String, String)>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let mut event_type = String::new();
        let mut payload = Value::Null;
        let mut event_id = String::new();

        for (key, value) in fields {
            match key.as_str() {
                "event_type" => event_type = value,
                "payload" => {
                    if let Ok(v) = serde_json::from_str(&value) {
                        payload = v;
                    }
                }
                "event_id" => event_id = value,
                _ => {}
            }
        }

        info!("Processing event: {} (ID: {})", event_type, event_id);

<<<<<<< HEAD
        // 1. APPLY LOCAL STATE MUTATIONS (if applicable)
        if let Err(e) = self.apply_local_state(&event_type, &payload).await {
            error!("Failed to apply local state for {}: {}", event_type, e);
        }

        // 2. DISPATCH WEBHOOKS TO DROPSHIPPERS
        match event_type.as_str() {
            "supplier.created" | "supplier.updated" | "kyc.webhook" | "kyc.status_updated" | "logistics.shipment_created" | "admin.supplier_suspended" => {
                self.handle_event(event_type.as_str(), &payload, message_id, conn).await?;
            }
            _ => {
                info!("Unhandled event type for webhook dispatch: {}, acknowledging", event_type);
=======
        // Process event based on type
        match event_type.as_str() {
            "supplier.created" | "supplier.updated" | "kyc.webhook" | "logistics.shipment_created" => {
                self.handle_event(event_type.as_str(), &payload, message_id, conn).await?;
            }
            _ => {
                info!("Unhandled event type: {}, acknowledging", event_type);
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
                // Acknowledge the message
                let _: RedisResult<()> = redis::cmd("XACK")
                    .arg(&self.stream_key)
                    .arg(&self.consumer_group)
                    .arg(message_id)
                    .query(conn);
            }
        }

        Ok(())
    }

<<<<<<< HEAD
    /// Mutates the local PostgreSQL database based on incoming Stream events 
    /// (e.g., admin overriding KYC, or an external system suspending a supplier).
    async fn apply_local_state(&self, event_type: &str, payload: &Value) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let supplier_id = payload.get("supplier_id")
            .and_then(|v| v.as_str())
            .and_then(|s| uuid::Uuid::parse_str(s).ok());

        if let Some(id) = supplier_id {
            match event_type {
                "kyc.status_updated" => {
                    if let Some(status) = payload.get("status").and_then(|v| v.as_str()) {
                        sqlx::query(
                            r#"
                            UPDATE suppliers 
                            SET kyc_status = $1::kyc_status_enum, updated_at = NOW() 
                            WHERE id = $2
                            "#
                        )
                        .bind(status)
                        .bind(id)
                        .execute(&self.pool)
                        .await?;
                        info!("Applied KYC status update locally for supplier: {}", id);
                    }
                }
                "admin.supplier_suspended" => {
                    sqlx::query("UPDATE suppliers SET is_active = false, updated_at = NOW() WHERE id = $1")
                        .bind(id)
                        .execute(&self.pool)
                        .await?;
                    info!("Applied suspension locally for supplier: {}", id);
                }
                _ => {} // No local mutation needed
            }
        }
        Ok(())
    }

=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    async fn handle_event(
        &self,
        event_type: &str,
        payload: &Value,
        message_id: &str,
        conn: &mut redis::Connection,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        // Extract supplier ID from payload
        let supplier_id = payload.get("supplier_id")
            .and_then(|v| v.as_str())
            .and_then(|s| uuid::Uuid::parse_str(s).ok());

        if let Some(supplier_id) = supplier_id {
            // Fetch webhook config
            let config = sqlx::query_as::<_, WebhookConfig>(
                r#"
                SELECT 
                    id, supplier_id, target_url, hmac_secret, events,
                    retry_count, timeout_seconds, active, created_at, updated_at
                FROM webhook_configs 
                WHERE supplier_id = $1 AND active = true
                "#
            )
            .bind(supplier_id)
            .fetch_optional(&self.pool)
            .await?;

            if let Some(config) = config {
                // Check if this event type is subscribed
<<<<<<< HEAD
                let events: &Vec<String> = &config.events;
=======
                let events: Vec<String> = config.events.clone();
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
                let should_deliver = events.contains(&"All".to_string()) || events.contains(&event_type.to_string());

                if should_deliver {
                    if let Err(e) = self.deliver_webhook(&config, event_type, payload).await {
                        error!("Webhook delivery failed for {}: {}", supplier_id, e);
                        self.record_webhook_failure(&config, event_type, payload, &e.to_string()).await?;
                    } else {
                        self.record_webhook_success(&config, event_type, payload).await?;
                    }
                }
            }
        }

        // Acknowledge the message
        let _: RedisResult<()> = redis::cmd("XACK")
            .arg(&self.stream_key)
            .arg(&self.consumer_group)
            .arg(message_id)
            .query(conn);

        Ok(())
    }

    async fn deliver_webhook(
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
        });

        // Sign the payload with HMAC
        let signature = self.sign_webhook_payload(&webhook_payload, &config.hmac_secret);

        let response = self.client
            .post(&config.target_url)
            .header("Content-Type", "application/json")
            .header("X-Webhook-Signature", signature)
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

        info!("Webhook delivered to {} for event {}", config.target_url, event_type);
        Ok(())
    }

    fn sign_webhook_payload(&self, payload: &Value, secret: &str) -> String {
<<<<<<< HEAD
        use sha2::Sha256;
=======
        use sha2::{Sha256, Digest};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
        use hmac::{Hmac, Mac};

        type HmacSha256 = Hmac<Sha256>;

        let payload_bytes = serde_json::to_string(payload).unwrap_or_default();
        let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).unwrap();
        mac.update(payload_bytes.as_bytes());
        let result = mac.finalize();
        hex::encode(result.into_bytes())
    }

    async fn record_webhook_success(
        &self,
        config: &WebhookConfig,
        event_type: &str,
        payload: &Value,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        sqlx::query(
            r#"
            INSERT INTO webhook_deliveries (
                webhook_id, supplier_id, event_type, payload, status, attempts,
                created_at, last_attempt_at
            ) VALUES ($1, $2, $3, $4, 'Delivered', 1, NOW(), NOW())
            "#
        )
        .bind(config.id)
        .bind(config.supplier_id)
        .bind(event_type)
        .bind(payload)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    async fn record_webhook_failure(
        &self,
        config: &WebhookConfig,
        event_type: &str,
        payload: &Value,
        error: &str,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        sqlx::query(
            r#"
            INSERT INTO webhook_deliveries (
                webhook_id, supplier_id, event_type, payload, status, attempts,
                error_message, created_at, last_attempt_at
            ) VALUES ($1, $2, $3, $4, 'Failed', 1, $5, NOW(), NOW())
            "#
        )
        .bind(config.id)
        .bind(config.supplier_id)
        .bind(event_type)
        .bind(payload)
        .bind(error)
        .execute(&self.pool)
        .await?;

        // Schedule retry
        sqlx::query(
            r#"
            INSERT INTO webhook_retry_queue (
                webhook_id, supplier_id, event_type, payload, attempts, next_retry_at
            ) VALUES ($1, $2, $3, $4, 1, NOW() + INTERVAL '1 minute')
            "#
        )
        .bind(config.id)
        .bind(config.supplier_id)
        .bind(event_type)
        .bind(payload)
        .execute(&self.pool)
        .await?;

        Ok(())
    }
}

