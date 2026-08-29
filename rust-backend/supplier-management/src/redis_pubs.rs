<<<<<<< HEAD
use redis::{Client, RedisResult};
=======
use redis::{Client, Commands, RedisResult, AsyncCommands};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use serde_json::Value;
use tracing::{info, error};
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct RedisPublisher {
    client: Arc<Mutex<Option<Client>>>,
    stream_key: String,
}

impl RedisPublisher {
    pub async fn new(redis_url: &str, stream_key: &str) -> Result<Self, String> {
        let client = Client::open(redis_url)
            .map_err(|e| format!("Failed to connect to Redis: {}", e))?;

        // Test connection
        let mut conn = client.get_connection()
            .map_err(|e| format!("Failed to get Redis connection: {}", e))?;

        // Ensure stream exists
        let _: RedisResult<()> = redis::cmd("XGROUP").arg("CREATE").arg(stream_key)
            .arg("supplier-management-group").arg("0").arg("MKSTREAM")
            .query(&mut conn);

        Ok(Self {
            client: Arc::new(Mutex::new(Some(client))),
            stream_key: stream_key.to_string(),
        })
    }

    pub async fn publish(&self, event_type: &str, payload: &Value) -> Result<String, String> {
        let mut conn_guard = self.client.lock().await;
        let client = conn_guard.as_mut()
            .ok_or_else(|| "Redis client is closed".to_string())?;

        // Reconnect if connection is lost
        let mut conn = client.get_connection()
            .or_else(|e| {
                error!("Redis connection error: {}", e);
                // Try to reconnect
                match Client::open(&*std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string())) {
                    Ok(new_client) => {
                        *client = new_client;
                        client.get_connection()
                    }
                    Err(e) => Err(redis::RedisError::from((
                        redis::ErrorKind::IoError,
                        "Failed to reconnect",
                        e.to_string(),
                    ))),
                }
            })
            .map_err(|e| format!("Failed to get Redis connection: {}", e))?;

        let event_id = uuid::Uuid::new_v4().to_string();
        let timestamp = chrono::Utc::now().timestamp_millis();

        let message = serde_json::json!({
            "event_id": event_id,
            "event_type": event_type,
            "payload": payload,
            "timestamp": timestamp,
        });

        let payload_str = serde_json::to_string(&message).map_err(|e| format!("Failed to serialize: {}", e))?;
        let ts_str = timestamp.to_string();
        let fields = vec![
            ("event_id", event_id.as_str()),
            ("event_type", event_type),
            ("payload", payload_str.as_str()),
            ("timestamp", ts_str.as_str()),
        ];

        let result: RedisResult<String> = redis::cmd("XADD")
            .arg(&self.stream_key)
            .arg("MAXLEN")
            .arg("~")
            .arg(10000) // Keep last 10,000 events
            .arg("*")
            .arg(fields)
            .query(&mut conn);

        match result {
            Ok(id) => {
                info!("Published event to Redis stream: {} - {}", event_type, id);
                Ok(id)
            }
            Err(e) => {
                error!("Failed to publish to Redis: {}", e);
                Err(format!("Failed to publish to Redis: {}", e))
            }
        }
    }

    pub async fn close(&self) -> Result<(), String> {
        let mut conn_guard = self.client.lock().await;
        if let Some(client) = conn_guard.take() {
            // Drop the client
            drop(client);
        }
        Ok(())
    }

    pub async fn publish_with_retry(
        &self,
        event_type: &str,
        payload: &Value,
        max_retries: u32,
    ) -> Result<String, String> {
        let mut attempts = 0;
        loop {
            match self.publish(event_type, payload).await {
                Ok(id) => return Ok(id),
                Err(e) => {
                    attempts += 1;
                    if attempts >= max_retries {
                        return Err(format!("Failed after {} attempts: {}", max_retries, e));
                    }
                    info!("Retrying Redis publish (attempt {}/{}): {}", attempts, max_retries, e);
                    tokio::time::sleep(tokio::time::Duration::from_millis(100 * 2_u64.pow(attempts))).await;
                }
            }
        }
    }
}



<<<<<<< HEAD

=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
