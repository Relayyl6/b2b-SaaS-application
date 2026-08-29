use serde_json::Value;
<<<<<<< HEAD
=======
use chrono::Utc;
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use std::sync::Arc;

use tracing::{info, error};

pub type EventHandler = Box<dyn Fn(Value) -> Result<(), String> + Send + Sync>;

pub struct EventBus {
    subscribers: Arc<tokio::sync::RwLock<Vec<(String, EventHandler)>>>,
    publisher: EventPublisher,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            subscribers: Arc::new(tokio::sync::RwLock::new(Vec::new())),
            publisher: EventPublisher::new(),
        }
    }

    pub async fn subscribe(&self, event_type: &str, handler: EventHandler) {
        let mut subscribers = self.subscribers.write().await;
        subscribers.push((event_type.to_string(), handler));
    }

    pub async fn publish(&self, event_name: &str, payload: Value) -> Result<(), String> {
        // Publish to external bus
        self.publisher.publish(event_name, payload.clone()).await?;

        // Notify internal subscribers
        let subscribers = self.subscribers.read().await;
        for (event_type, handler) in subscribers.iter() {
            if event_type == event_name || event_type == "*" {
                if let Err(e) = handler(payload.clone()) {
                    error!("Event handler failed for {}: {}", event_name, e);
                }
            }
        }

        Ok(())
    }
}

pub struct EventPublisher {
    // In production: Redis, Kafka, or NATS client
}

impl EventPublisher {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn publish(&self, _event_name: &str, _payload: Value) -> Result<(), String> {
        // Production implementation would publish to message queue
        info!("Event published: {}", _event_name);
        Ok(())
    }
}
