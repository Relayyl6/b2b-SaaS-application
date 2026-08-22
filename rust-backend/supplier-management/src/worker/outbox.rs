use sqlx::PgPool;
use std::sync::Arc;
use tokio::time::{sleep, Duration};
use tracing::{info, error, warn};

use crate::db::SupplierRepo;
use crate::error::SupplierError;
use crate::redis_pubs::RedisPublisher;
use crate::rabbit_pubs::RabbitMQPublisher;

pub struct OutboxWorker {
    pool: PgPool,
    redis_publisher: Option<Arc<RedisPublisher>>,
    rabbit_publisher: Option<Arc<RabbitMQPublisher>>,
    batch_size: i64,
    poll_interval_ms: u64,
}

impl OutboxWorker {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            redis_publisher: None,
            rabbit_publisher: None,
            batch_size: 100,
            poll_interval_ms: 1000,
        }
    }

    pub fn with_redis(mut self, publisher: Arc<RedisPublisher>) -> Self {
        self.redis_publisher = Some(publisher);
        self
    }

    pub fn with_rabbit(mut self, publisher: Arc<RabbitMQPublisher>) -> Self {
        self.rabbit_publisher = Some(publisher);
        self
    }

    pub fn with_batch_size(mut self, batch_size: i64) -> Self {
        self.batch_size = batch_size;
        self
    }

    pub fn with_poll_interval(mut self, poll_interval_ms: u64) -> Self {
        self.poll_interval_ms = poll_interval_ms;
        self
    }

    pub async fn run(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        info!("Starting outbox worker with batch size: {}", self.batch_size);

        loop {
            if let Err(e) = self.process_batch().await {
                error!("Error processing outbox batch: {}", e);
                sleep(Duration::from_millis(5000)).await;
            }
            sleep(Duration::from_millis(self.poll_interval_ms)).await;
        }
    }

    async fn process_batch(&self) -> Result<(), SupplierError> {
        let repo = SupplierRepo::new(self.pool.clone());
        let mut tx = self.pool.begin()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        let events = repo.get_pending_outbox_events(&mut tx, self.batch_size).await?;

        if events.is_empty() {
            return Ok(());
        }

        info!("Processing {} outbox events", events.len());

        for event in events {
            let event_type = event.event_type.clone();
            let payload = event.payload.clone();
            let event_id = event.id;

            // Publish to configured message brokers
            let mut success = true;
            let mut error_msg = None;

            // Try Redis first if configured
            if let Some(redis) = &self.redis_publisher {
                match redis.publish(&event_type, &payload).await {
                    Ok(_) => info!("Published event {} to Redis", event_id),
                    Err(e) => {
                        error!("Failed to publish {} to Redis: {}", event_id, e);
                        error_msg = Some(format!("Redis: {}", e));
                        success = false;
                    }
                }
            }

            // Try RabbitMQ if configured and Redis succeeded or no Redis configured
            if let Some(rabbit) = &self.rabbit_publisher {
                if success || self.redis_publisher.is_none() {
                    match rabbit.publish(&event_type, &payload).await {
                        Ok(_) => info!("Published event {} to RabbitMQ", event_id),
                        Err(e) => {
                            error!("Failed to publish {} to RabbitMQ: {}", event_id, e);
                            error_msg = Some(format!("RabbitMQ: {}", e));
                            success = false;
                        }
                    }
                }
            }

            if success {
                repo.mark_outbox_event_published(&mut tx, event_id).await?;
                info!("Successfully published outbox event: {}", event_id);
            } else {
                let msg = error_msg.unwrap_or_else(|| "Unknown error".to_string());
                repo.mark_outbox_event_failed(&mut tx, event_id, &msg).await?;
                warn!("Marked outbox event {} as failed: {}", event_id, msg);
            }
        }

        tx.commit()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        Ok(())
    }

    pub async fn cleanup_old_events(&self, older_than_days: i64) -> Result<u64, SupplierError> {
        let repo = SupplierRepo::new(self.pool.clone());
        let mut tx = self.pool.begin()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        let count = repo.cleanup_old_outbox_events(&mut tx, older_than_days).await?;

        tx.commit()
            .await
            .map_err(|e| SupplierError::Database(e.to_string()))?;

        info!("Cleaned up {} old outbox events", count);
        Ok(count)
    }
}
