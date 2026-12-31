use crate::events_pipeline::process_event;
use crate::models::Event;
use actix_web::web;
use chrono::Utc;
use dotenvy::dotenv;
use futures_util::StreamExt;
use lapin::options::{
    BasicAckOptions, BasicConsumeOptions, BasicPublishOptions, BasicRejectOptions,
    ExchangeDeclareOptions, QueueBindOptions, QueueDeclareOptions,
};
use lapin::types::{AMQPValue, FieldTable};
use lapin::{BasicProperties, Connection, ConnectionProperties, Error};
use sqlx::PgPool;
use std::env;
use tracing::{error, info};
use uuid::Uuid;

const MAX_RETRIES: i64 = 3;

pub struct RabbitConsumer {
    #[allow(dead_code)]
    pub pool: PgPool,
}

impl RabbitConsumer {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }

    pub async fn run(
        &self,
        pool: &PgPool,
        redis_client: &web::Data<redis::Client>,
    ) -> Result<(), Error> {
        dotenv().ok();
        let Some(amqp_addr) = env::var("AMQP_URL")
            .or_else(|_| env::var("AMQP_ADDR"))
            .ok()
            .filter(|s| !s.trim().is_empty())
        else {
            tracing::info!("AMQP_URL/AMQP_ADDR not set; skipping RabbitMQ consumer (using Redis Streams)");
            return Ok(());
        };

        let rabbit_conn = Connection::connect(&amqp_addr, ConnectionProperties::default()).await?;
        let channel = rabbit_conn.create_channel().await?;
        let exchange_name = "analytics_events_topic";

        channel
            .exchange_declare(
                exchange_name,
                lapin::ExchangeKind::Topic,
                ExchangeDeclareOptions { durable: true, ..Default::default() },
                FieldTable::default(),
            )
            .await?;

        channel
            .queue_declare(
                "analytics_dlq",
                QueueDeclareOptions { durable: true, ..Default::default() },
                FieldTable::default(),
            )
            .await?;

        let mut args = FieldTable::default();
        args.insert("x-dead-letter-exchange".into(), AMQPValue::LongString("".into()));
        args.insert("x-dead-letter-routing-key".into(), AMQPValue::LongString("analytics_dlq".into()));

        channel
            .queue_declare(
                "analytics_queue",
                QueueDeclareOptions { durable: true, ..Default::default() },
                args,
            )
            .await?;

        channel
            .queue_bind("analytics_queue", exchange_name, "#", QueueBindOptions::default(), FieldTable::default())
            .await?;

        let mut consumer = channel
            .basic_consume("analytics_queue", "analytics_consumer_tag", BasicConsumeOptions::default(), FieldTable::default())
            .await?;

        info!("Analytics worker started, waiting for messages...");

        while let Some(delivery_result) = consumer.next().await {
            let delivery = match delivery_result {
                Ok(v) => v,
                Err(e) => {
                    error!("Consumer error: {:?}", e);
                    continue;
                }
            };

            // Fixed: default is 0, not 3 — a fresh message with no x-retries
            // header must start its retry count at zero, or every failure
            // goes straight to the DLQ on the first attempt.
            let retries = delivery
                .properties
                .headers()
                .as_ref()
                .and_then(|h| h.inner().get("x-retries"))
                .and_then(|v| match v {
                    AMQPValue::LongLongInt(i) => Some(*i as i64),
                    AMQPValue::LongInt(i) => Some(*i as i64),
                    AMQPValue::ShortInt(i) => Some(*i as i64),
                    AMQPValue::ShortShortInt(i) => Some(*i as i64),
                    _ => None,
                })
                .unwrap_or(0);

            let tenant_id_header = delivery
                .properties
                .headers()
                .as_ref()
                .and_then(|h| h.inner().get("x-tenant-id"))
                .and_then(|v| match v {
                    AMQPValue::LongString(s) => std::str::from_utf8(s.as_bytes()).ok().map(|s| s.to_string()),
                    AMQPValue::ShortString(s) => Some(s.to_string()),
                    _ => None,
                });

            let mut analytics_event: Event = match serde_json::from_slice::<serde_json::Value>(&delivery.data) {
                Ok(mut val) => {
                    let event_type = val.get("event_type").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
                    let id = val
                        .get("id")
                        .and_then(|v| v.as_str())
                        .and_then(|s| Uuid::parse_str(s).ok())
                        .unwrap_or_else(Uuid::new_v4);
                    // Persist generated ID back into payload so retries stay idempotent
                    if val.get("id").is_none() || val["id"].is_null() {
                        val["id"] = serde_json::Value::String(id.to_string());
                    }
                    let tenant_id = val.get("tenant_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok());
                    let timestamp = val.get("event_timestamp").and_then(|v| v.as_str()).and_then(|s| s.parse().ok()).unwrap_or_else(Utc::now);
                    Event {
                        id: Some(id),
                        tenant_id,
                        event_type,
                        event_timestamp: Some(timestamp),
                        data: val,
                    }
                }
                Err(e) => {
                    error!("Bad JSON in message: {:?}", e);
                    channel.basic_reject(delivery.delivery_tag, BasicRejectOptions { requeue: false }).await?;
                    continue;
                }
            };

            // Strictly validate x-tenant-id header vs payload tenant_id; reject mismatches and missing/nil tenant_id to DLQ
            if let Some(ref tid) = tenant_id_header {
                match Uuid::parse_str(tid) {
                    Ok(header_tid) if !header_tid.is_nil() => {
                        if let Some(pay_tid) = analytics_event.tenant_id {
                            if pay_tid != header_tid {
                                error!(
                                    header_tenant_id = %header_tid,
                                    payload_tenant_id = %pay_tid,
                                    event_type = %analytics_event.event_type,
                                    "AMQP tenant_id mismatch between header and payload — rejecting to DLQ"
                                );
                                channel.basic_reject(delivery.delivery_tag, BasicRejectOptions { requeue: false }).await?;
                                continue;
                            }
                        } else {
                            analytics_event.tenant_id = Some(header_tid);
                        }
                        if analytics_event.data.get("tenant_id").is_none() || analytics_event.data["tenant_id"].is_null() {
                            analytics_event.data["tenant_id"] = serde_json::Value::String(header_tid.to_string());
                        }
                    }
                    _ => {
                        error!(raw_header = %tid, "Invalid or nil x-tenant-id AMQP header — rejecting to DLQ");
                        channel.basic_reject(delivery.delivery_tag, BasicRejectOptions { requeue: false }).await?;
                        continue;
                    }
                }
            }

            if analytics_event.tenant_id.map(|t| t.is_nil()).unwrap_or(true) {
                error!(event_type = %analytics_event.event_type, "AMQP event missing valid tenant_id — rejecting to DLQ");
                channel.basic_reject(delivery.delivery_tag, BasicRejectOptions { requeue: false }).await?;
                continue;
            }

            let (db_res, redis_res, advanced_res): (Result<bool, sqlx::Error>, redis::RedisResult<i64>, Result<(), sqlx::Error>) = process_event(pool, redis_client, &analytics_event).await;
            let ok = db_res.is_ok() && redis_res.is_ok() && advanced_res.is_ok();

            if let Err(e) = &db_res { error!("DB insertion failed: {}", e); }
            if let Err(e) = &redis_res { error!("Redis update failed: {}", e); }
            if let Err(e) = &advanced_res { error!("Advanced analytics failed: {}", e); }

            if ok {
                channel.basic_ack(delivery.delivery_tag, BasicAckOptions::default()).await?;
                info!("Processed event (ok): {}", &analytics_event.event_type);
                continue;
            }

            error!("Processing failed: retry = {}", retries);

            if retries >= MAX_RETRIES {
                channel.basic_reject(delivery.delivery_tag, BasicRejectOptions { requeue: false }).await?;
                error!("Message sent to DLQ after {} retries", retries);
                continue;
            }

            // Fixed: carry forward the original headers (so x-tenant-id
            // survives) instead of building a headers table with only
            // x-retries in it.
            let mut headers = delivery.properties.headers().clone().unwrap_or_default();
            headers.insert("x-retries".into(), AMQPValue::LongLongInt(retries + 1));

            // Fixed: republish the enriched body (tenant_id backfilled)
            // rather than the original raw bytes, so a header-only tenant
            // id isn't lost on retry.
            let retry_payload = serde_json::to_vec(&analytics_event.data)
                .unwrap_or_else(|_| delivery.data.clone());

            // Fixed: a publish failure here no longer kills the whole
            // consumer loop via `?` — we log and leave the message unacked
            // so RabbitMQ redelivers the original instead.
            // Backoff before republishing to prevent tight retry storms during transient outages
            let backoff_ms = 500u64.saturating_mul(1u64 << (retries.clamp(0, 5) as u32));
            tokio::time::sleep(std::time::Duration::from_millis(backoff_ms)).await;

            let publish_result = channel
                .basic_publish(
                    exchange_name,
                    "analytics_queue",
                    BasicPublishOptions::default(),
                    &retry_payload,
                    BasicProperties::default().with_headers(headers),
                )
                .await;

            match publish_result {
                Ok(_) => {
                    channel.basic_ack(delivery.delivery_tag, BasicAckOptions::default()).await?;
                }
                Err(e) => {
                    error!("Failed to republish for retry, leaving unacked for redelivery: {}", e);
                    // No ack, no reject: RabbitMQ will redeliver the
                    // original message once the consumer/connection is
                    // healthy again.
                }
            }
        }

        Ok(())
    }
}