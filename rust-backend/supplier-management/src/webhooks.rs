use serde_json::Value;
use uuid::Uuid;
<<<<<<< HEAD
use chrono::Utc;
=======
use chrono::{DateTime, Utc};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use crate::models::{WebhookConfig, WebhookDelivery, WebhookDeliveryStatus};

pub struct WebhookRegistry {
    pool: sqlx::PgPool,
}

impl WebhookRegistry {
    pub fn new(pool: sqlx::PgPool) -> Self {
        Self { pool }
    }

    pub async fn register(
        &self,
        supplier_id: Uuid,
        url: &str,
        secret: &str,
        events: Vec<String>,
    ) -> Result<WebhookConfig, sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();

<<<<<<< HEAD
        let events_json = serde_json::to_value(&events).unwrap_or(serde_json::json!([]));
        
        sqlx::query(
            r#"
            INSERT INTO webhook_configs (id, supplier_id, target_url, hmac_secret, events)
            VALUES ($1, $2, $3, $4, $5)
            "#
        )
        .bind(id)
        .bind(supplier_id)
        .bind(url)
        .bind(secret)
        .bind(events_json)
        .execute(&self.pool)
        .await?;

=======
        // In production: INSERT INTO webhook_configs ...
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
        Ok(WebhookConfig {
            id,
            supplier_id,
            target_url: url.to_string(),
            hmac_secret: secret.to_string(),
            events,
            retry_count: 3,
            timeout_seconds: 30,
            active: true,
            created_at: now,
            updated_at: now,
        })
    }

    pub async fn deliver(
        &self,
        webhook_id: Uuid,
        event: &str,
        payload: Value,
    ) -> Result<WebhookDelivery, sqlx::Error> {
        // In production: Send HTTP request to webhook URL
        Ok(WebhookDelivery {
            id: Uuid::new_v4(),
            webhook_id,
            supplier_id: Uuid::new_v4(),
            event_type: event.to_string(),
            payload,
            status: WebhookDeliveryStatus::Delivered,
            attempts: 1,
            response_code: Some(200),
            error_message: None,
            created_at: Utc::now(),
            last_attempt_at: Some(Utc::now()),
        })
    }
}
<<<<<<< HEAD


=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
