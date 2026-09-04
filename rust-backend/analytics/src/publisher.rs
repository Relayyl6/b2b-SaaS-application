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
}

const EXCHANGE_NAME: &str = "analytics_events_topic";

/// Holds one long-lived AMQP connection/channel, reconnecting on failure.
/// Build this ONCE at startup and share it via web::Data / Arc — do not
/// construct it per publish call.
#[derive(Clone)]
pub struct RabbitPublisher {
    amqp_addr: String,
    channel: Arc<RwLock<Option<Channel>>>,
}

impl RabbitPublisher {
    pub async fn new() -> Result<Self, PublishError> {
        let amqp_addr = env::var("AMQP_ADDR")
            .unwrap_or_else(|_| "amqp://guest:guest@127.0.0.1:5672/%2f".into());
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
        // Reconnect: only one writer rebuilds it, others reuse the result.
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
        let channel = self.ensure_channel().await?;
        let routing_key = ev.event_type.clone();
        let payload = serde_json::to_vec(&ev)?;

        let mut headers = FieldTable::default();
        // Read the event's own tenant_id field, not a JSON sub-field that's
        // never actually populated by callers.
        if let Some(tenant_id) = ev.tenant_id {
            headers.insert(
                "x-tenant-id".into(),
                lapin::types::AMQPValue::LongString(tenant_id.to_string().into()),
            );
        } else {
            warn!("publishing event {} with no tenant_id", ev.event_type);
        }

        let confirm = channel
            .basic_publish(
                EXCHANGE_NAME,
                &routing_key,
                BasicPublishOptions::default(),
                &payload,
                BasicProperties::default().with_delivery_mode(2).with_headers(headers),
            )
            .await?
            .await?; // now genuinely waits on a broker ack, since confirm_select is set

        if confirm.is_nack() {
            error!("broker nacked event {}", ev.event_type);
        }

        info!("Published event {:?}", ev.event_type);
        Ok(())
    }
}