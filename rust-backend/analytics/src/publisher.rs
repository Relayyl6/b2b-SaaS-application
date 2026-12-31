use crate::models::Event;
use lapin::{options::*, types::FieldTable, BasicProperties, Channel, Connection, ConnectionProperties};
use std::env;
use std::sync::Arc;
use thiserror::Error;
use tokio::sync::RwLock;
use tracing::{error, info, warn};

#[derive(Error, Debug)]
pub enum PublishError {
    #[error("json serialisation error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("rabbitMQ error: {0}")]
    Rabbit(#[from] lapin::Error),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("broker nacked event: {0}")]
    BrokerNack(String),
}

const EXCHANGE_NAME: &str = "analytics_events_topic";

/// Holds one long-lived AMQP connection/channel, reconnecting on failure.
#[derive(Clone)]
pub struct RabbitPublisher {
    amqp_addr: String,
    channel: Arc<RwLock<Option<Channel>>>,
}

impl RabbitPublisher {
    pub async fn new() -> Result<Self, PublishError> {
        let amqp_addr = env::var("AMQP_URL")
            .or_else(|_| env::var("AMQP_ADDR"))
            .or_else(|_| {
                if env::var("ENVIRONMENT").as_deref() == Ok("production") {
                    Err(PublishError::Config(
                        "AMQP_URL or AMQP_ADDR must be configured in production".to_string(),
                    ))
                } else {
                    Ok("amqp://guest:guest@127.0.0.1:5672/%2f".to_string())
                }
            })?;
        Self::with_url(amqp_addr).await
    }

    pub async fn with_url(amqp_addr: String) -> Result<Self, PublishError> {
        let publisher = Self {
            amqp_addr,
            channel: Arc::new(RwLock::new(None)),
        };
        publisher.ensure_channel().await?;
        Ok(publisher)
    }

    async fn ensure_channel(&self) -> Result<Channel, PublishError> {
        {
            let guard = self.channel.read().await;
            if let Some(ch) = guard.as_ref() {
                if ch.status().connected() {
                    return Ok(ch.clone());
                }
            }
        }
        let mut guard = self.channel.write().await;
        if let Some(ch) = guard.as_ref() {
            if ch.status().connected() {
                return Ok(ch.clone());
            }
        }
        warn!("AMQP channel unavailable, reconnecting...");
        let conn = Connection::connect(&self.amqp_addr, ConnectionProperties::default()).await?;
        let channel = conn.create_channel().await?;
        channel.confirm_select(ConfirmSelectOptions::default()).await?;
        channel
            .exchange_declare(
                EXCHANGE_NAME,
                lapin::ExchangeKind::Topic,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await?;
        *guard = Some(channel.clone());
        Ok(channel)
    }

    pub async fn publish(&self, ev: Event) -> Result<(), PublishError> {
        let tenant_id = match ev.tenant_id {
            Some(tid) if !tid.is_nil() => tid,
            _ => {
                return Err(PublishError::Config(format!(
                    "Refusing to publish event {} without non-nil tenant_id",
                    ev.event_type
                )));
            }
        };

        let channel = self.ensure_channel().await?;
        let routing_key = ev.event_type.clone();
        let payload = serde_json::to_vec(&ev)?;

        let mut headers = FieldTable::default();
        headers.insert(
            "x-tenant-id".into(),
            lapin::types::AMQPValue::LongString(tenant_id.to_string().into()),
        );

        let confirm = channel
            .basic_publish(
                EXCHANGE_NAME,
                &routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default().with_delivery_mode(2).with_headers(headers),
            )
            .await?
            .await?;

        if confirm.is_nack() {
            error!(tenant_id = %tenant_id, event_type = %ev.event_type, "Broker NACKed event");
            return Err(PublishError::BrokerNack(ev.event_type));
        }

        info!(tenant_id = %tenant_id, event_type = %ev.event_type, "Published event to AMQP");
        Ok(())
    }
}
