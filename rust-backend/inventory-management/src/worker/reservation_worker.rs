use crate::models::ExpiredReservationRow;
use crate::redis_pub::RedisPublisher;
use actix_web::web::Data;
use chrono::Utc;
use serde_json::json;
use sqlx::PgPool;
use tokio::time::{interval, Duration};
use serde::Deserialize;
use uuid::Uuid;
use platform::streams::consume_json;
use std::env;

#[derive(Deserialize, Debug)]
pub struct ReserveCommandEvent {
    pub order_id: Uuid,
    pub product_id: Uuid,
    pub qty: i32,
}

pub async fn start_reservation_command_worker(pool: PgPool, redis_pub: Data<RedisPublisher>) {
    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let consumer = env::var("CONSUMER_NAME").unwrap_or_else(|_| "inventory-reserve".to_string());
    
    tokio::spawn(async move {
        let _ = consume_json::<ReserveCommandEvent, _, _>(
            &redis_url,
            "inventory-reserve-group",
            &consumer,
            &["inventory.reserve_command"],
            move |envelope| {
                let pool = pool.clone();
                let redis_pub = redis_pub.clone();
                async move {
                    let event = envelope.payload;
                    let order_id = event.order_id;
                    let product_id = event.product_id;
                    let qty = event.qty;

                    let row = sqlx::query(
                        r#"
                        UPDATE inventory 
                        SET quantity = quantity - $1 
                        WHERE product_id = $2 AND quantity >= $1 
                        RETURNING id
                        "#
                    )
                    .bind(qty)
                    .bind(product_id)
                    .fetch_optional(&pool)
                    .await?;

                    if row.is_some() {
                        let success_event = json!({
                            "event_type": "inventory.reserved",
                            "order_id": order_id,
                            "product_id": product_id,
                            "qty": qty,
                        });
                        let _ = redis_pub.publish("inventory.reserved", &success_event).await;
                    } else {
                        let failure_event = json!({
                            "event_type": "inventory.reservation_failed",
                            "order_id": order_id,
                            "product_id": product_id,
                            "qty": qty,
                        });
                        let _ = redis_pub.publish("inventory.reservation_failed", &failure_event).await;
                    }

                    Ok(())
                }
            }
        ).await;
    });
}


pub async fn start_reservation_expiration_worker(pool: PgPool, redis_pub: Data<RedisPublisher>) {
    tokio::spawn(async move {
        let mut interval_timer = interval(Duration::from_secs(2 * 24 * 60 * 60));

        loop {
            interval_timer.tick().await;

            match clean_expired_reservations(&pool, &redis_pub).await {
                Ok(_) => println!("Expired reservation cleanup complete"),
                Err(e) => eprintln!("Failed to clean expired reservations: {:?}", e),
            }
        }
    });
}

async fn clean_expired_reservations(
    pool: &PgPool,
    redis_pub: &RedisPublisher,
) -> Result<(), sqlx::Error> {
    let expired = sqlx::query_as::<_, ExpiredReservationRow>(
        r#"
            SELECT reservation_id, order_id, product_id, qty, user_id
            FROM reservations
            WHERE expires_at < NOW() AND released = false
        "#
    )
    .fetch_all(pool)
    .await?;

    for res in expired {
        // Release stock
        sqlx::query(
            r#"
                UPDATE inventory
                SET reserved = reserved - $1
                WHERE product_id = $2
            "#,
        )
        .bind(res.qty)
        .bind(res.product_id)
        .execute(pool)
        .await?;

        // Mark reservation as expired
        sqlx::query(
            r#"
                UPDATE reservations
                SET released = true
                WHERE reservation_id = $1
            "#, // released = true basically means status = "expired"
        )
        .bind(res.reservation_id)
        .execute(pool)
        .await?;

        // Publish event to order service
        let event = json!({
            "event_type": "inventory.reservation_expired",
            "id": res.order_id,
            "user_id": res.user_id,
            "product_id": res.product_id,
            "new_status": "failed".to_string(), // failed aka expired
            "timestamp": Utc::now().timestamp_millis(),
        });

        if let Err(e) = redis_pub
            .publish("inventory.reservation_expired", &event)
            .await
        {
            eprintln!("Redis publish error: {:?}", e)
        };
    }

    Ok(())
}
