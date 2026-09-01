use lapin::{options::*, types::FieldTable, Connection, ConnectionProperties, BasicProperties};
use serde_json::Value;
use tracing::{info, error};
use std::sync::Arc;
use tokio::sync::Mutex;
use futures_util::stream::StreamExt;
use std::future::Future;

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
        
        let connection = conn_guard.as_mut()
            .ok_or_else(|| "Connection is closed".to_string())?;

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

        let confirm = channel.basic_publish(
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

        confirm.await.map_err(|e| format!("Publisher confirm failed: {}", e))?;

        info!("Published persistent event to RabbitMQ: {}", event_type);
        Ok(())
    }
}

pub async fn consume_events<F, Fut>(
    amqp_url: &str,
    exchange: &str,
    queue_name: &str,
    routing_key: &str,
    mut handler: F,
) -> Result<(), String>
where
    F: FnMut(String, Value) -> Fut + Send + 'static,
    Fut: Future<Output = Result<(), String>> + Send + 'static,
{
    let connection = Connection::connect(
        amqp_url,
        ConnectionProperties::default(),
    )
    .await
    .map_err(|e| format!("Failed to connect to RabbitMQ: {}", e))?;

    let channel = connection.create_channel().await
        .map_err(|e| format!("Failed to create channel: {}", e))?;

    channel.exchange_declare(
        exchange,
        lapin::ExchangeKind::Topic,
        ExchangeDeclareOptions { durable: true, ..Default::default() },
        FieldTable::default(),
    ).await.map_err(|e| e.to_string())?;

    channel.queue_declare(
        queue_name,
        QueueDeclareOptions { durable: true, ..Default::default() },
        FieldTable::default(),
    ).await.map_err(|e| e.to_string())?;

    channel.queue_bind(
        queue_name,
        exchange,
        routing_key,
        QueueBindOptions::default(),
        FieldTable::default(),
    ).await.map_err(|e| e.to_string())?;

    let mut consumer = channel.basic_consume(
        queue_name,
        &format!("{}_consumer", queue_name),
        BasicConsumeOptions::default(),
        FieldTable::default(),
    ).await.map_err(|e| e.to_string())?;

    info!("Started listening to RabbitMQ queue: {}", queue_name);

    tokio::spawn(async move {
        while let Some(delivery) = consumer.next().await {
            match delivery {
                Ok(delivery) => {
                    if let Ok(data) = serde_json::from_slice::<Value>(&delivery.data) {
                        let event_type = data.get("event_type").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                        let payload = data.get("payload").cloned().unwrap_or(Value::Null);

                        match handler(event_type.clone(), payload).await {
                            Ok(_) => {
                                let _ = delivery.ack(BasicAckOptions::default()).await;
                            },
                            Err(e) => {
                                error!("Failed to process event {}, nacking. Error: {}", event_type, e);
                                let _ = delivery.nack(BasicNackOptions { requeue: true, ..Default::default() }).await;
                            }
                        }
                    } else {
                        let _ = delivery.ack(BasicAckOptions::default()).await; // invalid JSON, discard
                    }
                }
                Err(e) => error!("RabbitMQ consumer error: {}", e),
            }
        }
    });

    Ok(())
}
