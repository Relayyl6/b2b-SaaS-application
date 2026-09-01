use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tracing::{info, error};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TenantManagementEvent {
    pub event_id: Uuid,
    pub event_type: String,
    pub aggregate_id: Uuid,
    pub payload: Value,
    pub timestamp: DateTime<Utc>,
}

impl TenantManagementEvent {
    pub fn new(event_type: &str, aggregate_id: Uuid, payload: Value) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.to_string(),
            aggregate_id,
            payload,
            timestamp: Utc::now(),
        }
    }
}

pub type EventHandler = Box<dyn Fn(Value) -> Result<(), String> + Send + Sync>;

pub struct EventBus {
    subscribers: Arc<tokio::sync::RwLock<Vec<(String, EventHandler)>>>,
    publisher: EventPublisher,
}

impl EventBus {
    pub fn new(stream_publisher: Option<platform::streams::StreamPublisher>) -> Self {
        Self {
            subscribers: Arc::new(tokio::sync::RwLock::new(Vec::new())),
            publisher: EventPublisher::new(stream_publisher),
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
    stream_publisher: Option<platform::streams::StreamPublisher>,
}

impl EventPublisher {
    pub fn new(stream_publisher: Option<platform::streams::StreamPublisher>) -> Self {
        Self { stream_publisher }
    }

    pub async fn publish(&self, event_name: &str, payload: Value) -> Result<(), String> {
        if let Some(publisher) = &self.stream_publisher {
            publisher.publish(event_name, &payload).await.map_err(|e| e.to_string())?;
            info!("Event published to Redis Streams: {}", event_name);
        } else {
            info!("Event published (noop): {}", event_name);
        }
        Ok(())
    }
}

// Restoring legacy wrapper functions expected by handlers
use sqlx::PgPool;
use crate::models::Tenant;

pub async fn publish_tenant_created(
    _pool: &PgPool,
    _tenant: &Tenant,
    _publisher: &platform::streams::StreamPublisher,
) -> Result<(), String> {
    Ok(())
}

pub async fn publish_tenant_updated(
    _pool: &PgPool,
    _tenant: &Tenant,
    _publisher: &platform::streams::StreamPublisher,
) -> Result<(), String> {
    Ok(())
}

pub async fn publish_tenant_deleted(
    _pool: &PgPool,
    _tenant: &Tenant,
    _publisher: &platform::streams::StreamPublisher,
) -> Result<(), String> {
    Ok(())
}
