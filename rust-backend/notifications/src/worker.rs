use actix_web::web;
use std::time::Duration;

use crate::db::NotificationRepo;
use crate::dlq_pub::DlqPublisher;
use crate::provider::NotificationProvider;

pub async fn start_delivery_worker(
    pool: sqlx::PgPool,
    provider: web::Data<NotificationProvider>,
    dlq_publisher: web::Data<DlqPublisher>,
) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(10));

        loop {
            interval.tick().await;

            let mut conn = match pool.acquire().await {
                Ok(conn) => conn,
                Err(e) => {
                    eprintln!("notification worker failed to acquire connection: {e}");
                    continue;
                }
            };

            let pending = match NotificationRepo::pending_batch(&mut conn, 25).await {
                Ok(batch) => batch,
                Err(e) => {
                    eprintln!("notification worker query failed: {e}");
                    continue;
                }
            };

            for notification in pending {
                let id = notification.id;
                match provider.send(&notification).await {
                    Ok(()) => {
                        if let Err(e) = NotificationRepo::mark_sent(&mut conn, id).await {
                            eprintln!("failed marking notification sent: {e}");
                        }
                    }
                    Err(error) => {
                        if let Err(e) = NotificationRepo::mark_failed(&mut conn, id, &error).await {
                            eprintln!("failed marking notification failed: {e}");
                        }
                        dlq_publisher.publish_to_dlq(&notification, &error).await;
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::web;
    use crate::dlq_pub::DlqPublisher;
    use crate::provider::NotificationProvider;

    #[sqlx::test]
    #[ignore]
    async fn test_worker_pushes_to_dlq_on_failure(pool: sqlx::PgPool) {
        let provider = web::Data::new(NotificationProvider::from_env());
        let dlq = web::Data::new(DlqPublisher::new().await);
        start_delivery_worker(pool, provider, dlq).await;
    }
}

pub async fn start_dlq_consumer(
    pool: sqlx::PgPool,
    amqp_url: Option<String>,
) {
    let Some(url) = amqp_url else {
        tracing::warn!("AMQP not configured — DLQ consumer not started");
        return;
    };

    tokio::spawn(async move {
        loop {
            match try_consume_dlq(&pool, &url).await {
                Ok(()) => {}
                Err(e) => {
                    tracing::error!(error = %e, "DLQ consumer error, retrying in 10s");
                    tokio::time::sleep(std::time::Duration::from_secs(10)).await;
                }
            }
        }
    });
}

async fn try_consume_dlq(
    pool: &sqlx::PgPool,
    amqp_url: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    use lapin::{
        options::*, types::FieldTable, Connection, ConnectionProperties,
    };

    let conn = Connection::connect(amqp_url, ConnectionProperties::default()).await?;
    let channel = conn.create_channel().await?;

    let mut consumer = channel
        .basic_consume(
            "notifications_retry_queue",
            "notifications-dlq-consumer",
            BasicConsumeOptions::default(),
            FieldTable::default(),
        )
        .await?;

    tracing::info!("DLQ consumer connected and consuming from notifications_retry_queue");

    while let Some(delivery) = futures_util::StreamExt::next(&mut consumer).await {
        let delivery = delivery?;
        let data = &delivery.data;

        match serde_json::from_slice::<crate::models::Notification>(data) {
            Ok(notification) if notification.attempts < 5 => {
                // Reset to pending so the delivery worker picks it up
                sqlx::query(
                    "UPDATE notifications SET status = 'pending' WHERE id = $1 AND status = 'failed'",
                )
                .bind(notification.id)
                .execute(pool)
                .await
                .ok();
                tracing::info!(notification_id = %notification.id, "Re-queued notification from DLQ");
            }
            Ok(notification) => {
                tracing::warn!(notification_id = %notification.id, "Notification exhausted max retries, leaving as failed");
            }
            Err(e) => {
                tracing::error!(error = %e, "Failed to deserialise DLQ message");
            }
        }

        delivery.ack(BasicAckOptions::default()).await?;
    }

    Ok(())
}
