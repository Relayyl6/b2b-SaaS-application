use deadpool_redis::{Config, Pool, Runtime};
use redis::{aio::MultiplexedConnection, Client, RedisError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

#[derive(Clone)]
pub struct StreamPublisher {
    pool: Option<Pool>,
    enabled: bool,
}

#[derive(Debug, Clone)]
pub struct StreamEnvelope<T> {
    pub stream: String,
    pub id: String,
    pub event_type: String,
    pub tenant_id: Option<Uuid>,
    pub payload: T,
}

impl StreamPublisher {
    pub fn new(redis_url: &str) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let cfg = Config::from_url(redis_url);
        let pool = cfg.create_pool(Some(Runtime::Tokio1))?;
        Ok(Self {
            pool: Some(pool),
            enabled: true,
        })
    }

    pub fn noop() -> Self {
        Self {
            pool: None,
            enabled: false,
        }
    }

    pub async fn publish<T: Serialize>(
        &self,
        event_type: &str,
        message: &T,
    ) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        if !self.enabled {
            return Ok("noop".to_string());
        }

        let global_stream = stream_for_event(event_type);
        let payload_val = serde_json::to_value(message)?;
        let tenant_str = payload_val
            .get("tenant_id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        if tenant_str.is_empty() {
            return Err("tenant_id is strictly required in event payload for isolated streams".into());
        }

        let tenant_stream = format!("tenant:{}:{}", tenant_str, global_stream);
        let payload = serde_json::to_string(&payload_val)?;

        let Some(pool) = &self.pool else {
            return Ok("noop".to_string());
        };

        let mut conn = pool.get().await?;
        
        let mut pipe = redis::pipe();
        // 1. Publish to the Tenant-Isolated domain stream
        pipe.cmd("XADD")
            .arg(&tenant_stream)
            .arg("MAXLEN").arg("~").arg(100_000)
            .arg("*")
            .arg("event_type").arg(event_type)
            .arg("tenant_id").arg(&tenant_str)
            .arg("payload").arg(&payload);
            
        // 2. Publish to the Domain Global stream (backwards-compatible subscribers)
        pipe.cmd("XADD")
            .arg(global_stream)
            .arg("MAXLEN").arg("~").arg(100_000)
            .arg("*")
            .arg("event_type").arg(event_type)
            .arg("tenant_id").arg(&tenant_str)
            .arg("payload").arg(&payload);

        // 3. Mirror EVERY event to the Central Events Stream for durable indexing & cross-service replay
        pipe.cmd("XADD")
            .arg(crate::contracts::events::CENTRAL_EVENTS_STREAM)
            .arg("MAXLEN").arg("~").arg(500_000)
            .arg("*")
            .arg("event_type").arg(event_type)
            .arg("tenant_id").arg(&tenant_str)
            .arg("payload").arg(&payload);

        let (tenant_msg_id, _global_id, _central_id): (String, String, String) =
            pipe.query_async(&mut *conn).await?;
        Ok(tenant_msg_id)
    }

    pub fn publish_async<T>(&self, event_type: &str, message: T)
    where
        T: Serialize + Send + Sync + 'static,
    {
        let this = self.clone();
        let event_type = event_type.to_string();
        tokio::spawn(async move {
            let error_str = match this.publish(&event_type, &message).await {
                Ok(_) => return,
                Err(e) => e.to_string(),
            };
            
            tracing::warn!(%event_type, error = %error_str, "redis stream publish failed, routing to dual DLQ");
            if let Some(pool) = &this.pool {
                if let Ok(mut conn) = pool.get().await {
                    let payload_val = serde_json::to_value(&message).unwrap_or_default();
                    let tenant_str = payload_val
                        .get("tenant_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let payload = serde_json::to_string(&message).unwrap_or_default();
                    
                    let tenant_dlq = if tenant_str.is_empty() {
                        "stream:dlq:unassigned".to_string()
                    } else {
                        format!("tenant:{}:dlq", tenant_str)
                    };

                    let mut pipe = redis::pipe();
                    // Isolated DLQ
                    pipe.cmd("XADD")
                        .arg(&tenant_dlq)
                        .arg("MAXLEN").arg("~").arg(10_000)
                        .arg("*")
                        .arg("event_type").arg(&event_type)
                        .arg("tenant_id").arg(&tenant_str)
                        .arg("payload").arg(&payload)
                        .arg("error").arg(&error_str);
                        
                    // Global DLQ (Legacy)
                    pipe.cmd("XADD")
                        .arg("stream:dlq")
                        .arg("MAXLEN").arg("~").arg(10_000)
                        .arg("*")
                        .arg("event_type").arg(&event_type)
                        .arg("tenant_id").arg(&tenant_str)
                        .arg("payload").arg(&payload)
                        .arg("error").arg(&error_str);
                        
                    let _: Result<(String, String), _> = pipe.query_async(&mut *conn).await;
                }
            }
        });
    }
}

pub async fn insert_outbox_event(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    event_type: &str,
    payload: serde_json::Value,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // Enforce non-nil tenant_id on every outbox event so cross-service streams stay tenant-isolated
    let tenant_id = payload
        .get("tenant_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .filter(|u| !u.is_nil())
        .ok_or("insert_outbox_event requires a non-nil tenant_id UUID in payload")?;

    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO outbox (id, tenant_id, event_type, payload, published, created_at) VALUES ($1, $2, $3, $4, false, NOW())",
    )
    .bind(id)
    .bind(tenant_id)
    .bind(event_type)
    .bind(&payload)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub fn start_outbox_worker(
    pool: sqlx::PgPool,
    publisher: StreamPublisher,
) {
    tokio::spawn(async move {
        loop {
            if let Err(e) = process_outbox_batch(&pool, &publisher).await {
                tracing::error!("Outbox worker error: {}", e);
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
    });
}

/// Drains unpublished `outbox` events for a single tenant strictly inside an RLS transaction.
pub async fn process_outbox_batch_for_tenant(
    pool: &sqlx::PgPool,
    tenant_id: Uuid,
    publisher: &StreamPublisher,
) -> Result<usize, Box<dyn std::error::Error + Send + Sync>> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await?;

    let events = sqlx::query(
        "SELECT id, event_type, payload FROM outbox WHERE tenant_id = $1 AND published = false ORDER BY created_at ASC LIMIT 50 FOR UPDATE SKIP LOCKED",
    )
    .bind(tenant_id)
    .fetch_all(&mut *tx)
    .await?;

    if events.is_empty() {
        tx.rollback().await?;
        return Ok(0);
    }

    let mut published_count = 0usize;
    for row in &events {
        use sqlx::Row;
        let id: Uuid = row.try_get("id")?;
        let event_type: String = row.try_get("event_type")?;
        let payload: serde_json::Value = row.try_get("payload")?;

        match publisher.publish(&event_type, &payload).await {
            Ok(_) => {
                sqlx::query("UPDATE outbox SET published = true, published_at = NOW(), last_error = NULL WHERE id = $1 AND tenant_id = $2")
                    .bind(id)
                    .bind(tenant_id)
                    .execute(&mut *tx)
                    .await?;
                published_count += 1;
            }
            Err(e) => {
                let err_msg = e.to_string();
                tracing::error!(outbox_id = %id, tenant_id = %tenant_id, event_type = %event_type, error = %err_msg, "Failed to publish outbox event");
                let _ = sqlx::query("UPDATE outbox SET retries = retries + 1, last_error = $3 WHERE id = $1 AND tenant_id = $2")
                    .bind(id)
                    .bind(tenant_id)
                    .bind(&err_msg)
                    .execute(&mut *tx)
                    .await;
            }
        }
    }

    tx.commit().await?;
    Ok(published_count)
}

async fn process_outbox_batch(
    pool: &sqlx::PgPool,
    publisher: &StreamPublisher,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // When `analytics_active_tenants` exists (FORCE RLS mode), drain per-tenant under SET LOCAL RLS
    let has_tenant_registry: Option<String> =
        sqlx::query_scalar("SELECT to_regclass('public.analytics_active_tenants')::text")
            .fetch_one(pool)
            .await
            .unwrap_or(None);

    if has_tenant_registry.is_some() {
        let tenants: Vec<Uuid> = sqlx::query_scalar(
            "SELECT id FROM analytics_active_tenants ORDER BY last_seen_at DESC LIMIT 1000",
        )
        .fetch_all(pool)
        .await
        .unwrap_or_default();

        for tenant_id in tenants {
            let _ = process_outbox_batch_for_tenant(pool, tenant_id, publisher).await;
        }
        return Ok(());
    }

    let mut tx = pool.begin().await?;
    
    // Select batch of unpublished events, locking them
    let events = sqlx::query(
        "SELECT id, event_type, payload FROM outbox WHERE published = false ORDER BY created_at ASC LIMIT 50 FOR UPDATE SKIP LOCKED"
    )
    .fetch_all(&mut *tx)
    .await?;

    if events.is_empty() {
        tx.rollback().await?;
        return Ok(());
    }

    for row in &events {
        use sqlx::Row;
        let id: Uuid = row.try_get("id")?;
        let event_type: String = row.try_get("event_type")?;
        let payload: serde_json::Value = row.try_get("payload")?;

        match publisher.publish(&event_type, &payload).await {
            Ok(_) => {
                // Mark published with timestamp for auditability (instead of blind delete)
                sqlx::query("UPDATE outbox SET published = true, published_at = NOW(), last_error = NULL WHERE id = $1")
                    .bind(id)
                    .execute(&mut *tx)
                    .await?;
            }
            Err(e) => {
                let err_msg = e.to_string();
                tracing::error!(outbox_id = %id, event_type = %event_type, error = %err_msg, "Failed to publish outbox event");
                let _ = sqlx::query("UPDATE outbox SET retries = retries + 1, last_error = $2 WHERE id = $1")
                    .bind(id)
                    .bind(&err_msg)
                    .execute(&mut *tx)
                    .await;
            }
        }
    }
    
    tx.commit().await?;
    Ok(())
}

pub fn stream_for_event(event_type: &str) -> &'static str {
    match event_type.split('.').next().unwrap_or("platform") {
        "product" | "catalog" => "stream:products",
        "order" => "stream:orders",
        "inventory" => "stream:inventory",
        "logistics" => "stream:logistics",
        "payment" | "chargeback" => "stream:payments",
        "user" => "stream:users",
        "supplier" | "tenant" => "stream:suppliers",
        "notification" => "stream:notifications",
        "rfq" | "quote" | "commerce" => "stream:commerce",
        "support" | "ticket" => "stream:support",
        "ai" => "stream:ai",
        "crm" => "stream:crm",
        "growth" => "stream:growth",
        "analytics" | "data" => "stream:analytics",
        "security" | "gdpr" => "stream:security",
        "webhook" => "stream:webhooks",
        _ => "stream:platform",
    }
}

pub fn streams_for_events(events: &[&str]) -> Vec<&'static str> {
    let mut streams = Vec::new();
    for event in events {
        let stream = stream_for_event(event);
        if !streams.contains(&stream) {
            streams.push(stream);
        }
    }
    streams
}

pub async fn ensure_consumer_group(conn: &mut MultiplexedConnection, stream: &str, group: &str) {
    let _: Result<(), RedisError> = redis::cmd("XGROUP")
        .arg("CREATE")
        .arg(stream)
        .arg(group)
        .arg("0")
        .arg("MKSTREAM")
        .query_async(conn)
        .await;
}

pub async fn consume_json<T, F, Fut>(
    redis_url: &str,
    group: &str,
    consumer: &str,
    event_types: &[&str],
    mut handler: F,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
where
    T: DeserializeOwned + Send + 'static,
    F: FnMut(StreamEnvelope<T>) -> Fut,
    Fut: std::future::Future<Output = Result<(), Box<dyn std::error::Error + Send + Sync>>>,
{
    let streams = streams_for_events(event_types);
    let client = Client::open(redis_url)?;
    let mut conn = client.get_multiplexed_async_connection().await?;

    for stream in &streams {
        ensure_consumer_group(&mut conn, stream, group).await;
    }

    loop {
        let mut cmd = redis::cmd("XREADGROUP");
        cmd.arg("GROUP")
            .arg(group)
            .arg(consumer)
            .arg("BLOCK")
            .arg(5000)
            .arg("COUNT")
            .arg(50)
            .arg("STREAMS");
        for stream in &streams {
            cmd.arg(stream);
        }
        for _ in &streams {
            cmd.arg(">");
        }

        let reply: redis::Value = cmd.query_async(&mut conn).await?;
        let events = parse_stream_reply::<T>(reply, event_types);

        for event in events {
            let stream = event.stream.clone();
            let id = event.id.clone();
            if let Ok(()) = handler(event).await {
                let _: Result<(), RedisError> = redis::cmd("XACK")
                    .arg(stream)
                    .arg(group)
                    .arg(id)
                    .query_async(&mut conn)
                    .await;
            }
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }
}

fn parse_stream_reply<T: DeserializeOwned>(
    reply: redis::Value,
    event_types: &[&str],
) -> Vec<StreamEnvelope<T>> {
    let mut output = Vec::new();
    let redis::Value::Bulk(streams) = reply else {
        return output;
    };

    for stream_value in streams {
        let redis::Value::Bulk(parts) = stream_value else {
            continue;
        };
        if parts.len() != 2 {
            continue;
        }
        let stream = value_to_string(&parts[0]);
        let redis::Value::Bulk(messages) = &parts[1] else {
            continue;
        };

        for message in messages {
            let redis::Value::Bulk(message_parts) = message else {
                continue;
            };
            if message_parts.len() != 2 {
                continue;
            }
            let id = value_to_string(&message_parts[0]);
            let redis::Value::Bulk(fields) = &message_parts[1] else {
                continue;
            };

            let mut map = HashMap::new();
            let mut iter = fields.iter();
            while let (Some(key), Some(value)) = (iter.next(), iter.next()) {
                map.insert(value_to_string(key), value_to_string(value));
            }

            let Some(event_type) = map.get("event_type").cloned() else {
                continue;
            };
            if !event_types.contains(&event_type.as_str()) {
                continue;
            }
            let Some(payload) = map.get("payload") else {
                continue;
            };
            let Ok(payload_obj) = serde_json::from_str::<T>(payload) else {
                continue;
            };

            let tenant_id = map
                .get("tenant_id")
                .filter(|s| !s.is_empty())
                .and_then(|s| Uuid::parse_str(s).ok())
                .or_else(|| {
                    let val: serde_json::Value = serde_json::from_str(payload).ok()?;
                    val.get("tenant_id")?.as_str()?.parse::<Uuid>().ok()
                });

            output.push(StreamEnvelope {
                stream: stream.clone(),
                id,
                event_type,
                tenant_id,
                payload: payload_obj,
            });
        }
    }

    output
}

fn value_to_string(value: &redis::Value) -> String {
    match value {
        redis::Value::Data(bytes) => String::from_utf8_lossy(bytes).to_string(),
        redis::Value::Status(value) => value.clone(),
        redis::Value::Okay => "OK".to_string(),
        redis::Value::Int(value) => value.to_string(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Serialize, Deserialize, Debug, PartialEq)]
    struct DummyEvent {
        value: i32,
    }

    #[test]
    fn test_stream_for_event() {
        assert_eq!(stream_for_event("product.created"), "stream:products");
        assert_eq!(stream_for_event("order.updated"), "stream:orders");
        assert_eq!(stream_for_event("inventory.reserved"), "stream:inventory");
        assert_eq!(stream_for_event("logistics.shipped"), "stream:logistics");
        assert_eq!(stream_for_event("payment.processed"), "stream:payments");
        assert_eq!(stream_for_event("user.registered"), "stream:users");
        assert_eq!(stream_for_event("supplier.created"), "stream:suppliers");
        assert_eq!(stream_for_event("tenant.updated"), "stream:suppliers");
        assert_eq!(stream_for_event("notification.sent"), "stream:notifications");
        assert_eq!(stream_for_event("unknown.event"), "stream:platform");
    }

    #[test]
    fn test_streams_for_events() {
        let events = vec!["product.created", "order.created", "product.updated"];
        let streams = streams_for_events(&events);
        assert_eq!(streams.len(), 2);
        assert!(streams.contains(&"stream:products"));
        assert!(streams.contains(&"stream:orders"));
    }

    #[test]
    fn test_stream_publisher_noop() {
        let publisher = StreamPublisher::noop();
        assert!(!publisher.enabled);
        assert!(publisher.pool.is_none());
    }

    #[tokio::test]
    async fn test_publish_noop() {
        let publisher = StreamPublisher::noop();
        let res = publisher.publish("order.created", &DummyEvent { value: 1 }).await.unwrap();
        assert_eq!(res, "noop");
    }

    #[test]
    fn test_value_to_string() {
        let b = b"hello";
        let data = redis::Value::Data(b.to_vec());
        assert_eq!(value_to_string(&data), "hello");

        let status = redis::Value::Status("good".to_string());
        assert_eq!(value_to_string(&status), "good");

        let ok = redis::Value::Okay;
        assert_eq!(value_to_string(&ok), "OK");

        let i = redis::Value::Int(42);
        assert_eq!(value_to_string(&i), "42");
    }

    #[test]
    fn test_parse_stream_reply() {
        let tenant_uuid = Uuid::new_v4();
        let message_fields = redis::Value::Bulk(vec![
            redis::Value::Data(b"event_type".to_vec()),
            redis::Value::Data(b"order.created".to_vec()),
            redis::Value::Data(b"tenant_id".to_vec()),
            redis::Value::Data(tenant_uuid.to_string().into_bytes()),
            redis::Value::Data(b"payload".to_vec()),
            redis::Value::Data(b"{\"value\":42}".to_vec()),
        ]);

        let message = redis::Value::Bulk(vec![
            redis::Value::Data(b"123-0".to_vec()),
            message_fields,
        ]);

        let stream = redis::Value::Bulk(vec![
            redis::Value::Data(b"stream:orders".to_vec()),
            redis::Value::Bulk(vec![message]),
        ]);

        let reply = redis::Value::Bulk(vec![stream]);

        let events: Vec<StreamEnvelope<DummyEvent>> = parse_stream_reply(reply, &["order.created"]);
        
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].stream, "stream:orders");
        assert_eq!(events[0].id, "123-0");
        assert_eq!(events[0].event_type, "order.created");
        assert_eq!(events[0].tenant_id, Some(tenant_uuid));
        assert_eq!(events[0].payload.value, 42);
    }
}
