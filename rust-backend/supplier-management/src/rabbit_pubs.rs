use lapin::{options::*, types::FieldTable, Connection, ConnectionProperties, BasicProperties};
use serde_json::Value;
<<<<<<< HEAD
use tracing::info;
=======
use tracing::{info, error};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
pub struct RabbitMQPublisher {
    connection: Arc<Mutex<Option<Connection>>>,
    exchange: String,
    routing_key: String,
}

impl RabbitMQPublisher {
    pub async fn new(amqp_url: &str, exchange: &str, routing_key: &str) -> Result<Self, String> {
        let connection = Connection::connect(
            amqp_url,
            ConnectionProperties::default(),
        )
        .await
        .map_err(|e| format!("Failed to connect to RabbitMQ: {}", e))?;

        // Create channel and declare exchange
        let channel = connection.create_channel().await
            .map_err(|e| format!("Failed to create channel: {}", e))?;

        channel.exchange_declare(
            exchange,
            lapin::ExchangeKind::Topic,
            ExchangeDeclareOptions {
                durable: true,
                ..Default::default()
            },
            FieldTable::default(),
        )
        .await
        .map_err(|e| format!("Failed to declare exchange: {}", e))?;

        Ok(Self {
            connection: Arc::new(Mutex::new(Some(connection))),
            exchange: exchange.to_string(),
            routing_key: routing_key.to_string(),
        })
    }

    pub async fn publish(&self, event_type: &str, payload: &Value) -> Result<(), String> {
        let mut conn_guard = self.connection.lock().await;
        
        // Reconnect if connection is lost
        let connection = conn_guard.as_mut()
            .ok_or_else(|| "Connection is closed".to_string())?;

        // Check if connection is still alive
        if connection.status().state() == lapin::ConnectionState::Closed {
            info!("Reconnecting to RabbitMQ...");
            *connection = Connection::connect(
                &std::env::var("AMQP_URL").unwrap_or_else(|_| "amqp://localhost:5672".to_string()),
                ConnectionProperties::default(),
            )
            .await
            .map_err(|e| format!("Failed to reconnect to RabbitMQ: {}", e))?;
        }

        let channel = connection.create_channel().await
            .map_err(|e| format!("Failed to create channel: {}", e))?;

        let message = serde_json::json!({
            "event_type": event_type,
            "payload": payload,
            "timestamp": chrono::Utc::now().to_rfc3339(),
            "event_id": uuid::Uuid::new_v4(),
        });

        let payload_bytes = serde_json::to_vec(&message)
            .map_err(|e| format!("Failed to serialize message: {}", e))?;

        channel.basic_publish(
            &self.exchange,
            &self.routing_key,
            BasicPublishOptions::default(),
            &payload_bytes,
            BasicProperties::default()
                .with_delivery_mode(2) // Persistent
                .with_content_type("application/json".into()),
        )
        .await
        .map_err(|e| format!("Failed to publish to RabbitMQ: {}", e))?;

        info!("Published event to RabbitMQ: {}", event_type);
        Ok(())
    }

    pub async fn close(&self) -> Result<(), String> {
        let mut conn_guard = self.connection.lock().await;
        if let Some(conn) = conn_guard.take() {
            conn.close(0, "Closing connection")
                .await
                .map_err(|e| format!("Failed to close RabbitMQ connection: {}", e))?;
        }
        Ok(())
    }
}
