use actix_web::{web, App, HttpServer, middleware::Logger};
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;

// Correctly map to the modularized structure inside the crate
use supplier_management::db::SupplierRepo;
use supplier_management::worker::outbox::OutboxWorker;
use supplier_management::redis_pubs::RedisPublisher;
use supplier_management::rabbit_pubs::RabbitMQPublisher;
use supplier_management::redis_subs::RedisSubscriber;
use supplier_management::worker::webhook::WebhookRetryWorker;
use supplier_management::handlers;
use supplier_management::promotions;
use supplier_management::marketplace;
use supplier_management::events::EventPublisher;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize tracing
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    // Load environment variables
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    let redis_url = std::env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let amqp_url = std::env::var("AMQP_URL").ok();

    // Create database pool
    let pool = PgPoolOptions::new()
        .max_connections(50)
        .connect(&database_url)
        .await
        .expect("Failed to create database pool");

    // Initialize publishers
    let redis_publisher = Arc::new(
        RedisPublisher::new(&redis_url, "supplier-events")
            .await
            .expect("Failed to create Redis publisher")
    );

    let rabbit_publisher = if let Some(url) = amqp_url {
        Some(Arc::new(
            RabbitMQPublisher::new(&url, "supplier-exchange", "supplier-events")
                .await
                .expect("Failed to create RabbitMQ publisher")
        ))
    } else {
        None
    };

    // Start outbox worker
    let mut outbox_worker = OutboxWorker::new(pool.clone())
        .with_redis(redis_publisher.clone())
        .with_batch_size(100)
        .with_poll_interval(1000);

    if let Some(rabbit) = rabbit_publisher.clone() {
        outbox_worker = outbox_worker.with_rabbit(rabbit);
    }

    let worker_handle = tokio::spawn(async move {
        if let Err(e) = outbox_worker.run().await {
            tracing::error!("Outbox worker error: {}", e);
        }
    });

    // Start webhook retry worker
    let retry_worker = WebhookRetryWorker::new(pool.clone());
    let retry_handle = tokio::spawn(async move {
        let _ = retry_worker.run().await;
    });

    // Start Redis subscriber
    let subscriber_pool = pool.clone();
    let subscriber = RedisSubscriber::new(
        &redis_url,
        subscriber_pool,
        "supplier-events",
        "supplier-management-group",
        &format!("worker-{}", std::process::id()),
    )
    .await
    .expect("Failed to create Redis subscriber");

    let subscriber_handle = tokio::spawn(async move {
        if let Err(e) = subscriber.listen().await {
            tracing::error!("Redis subscriber error: {}", e);
        }
    });

    // Start HTTP server
    let repo = SupplierRepo::new(pool.clone());
    let event_publisher = EventPublisher::new();

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(repo.clone()))
            .app_data(web::Data::new(EventPublisher::new()))
            .configure(promotions::configure)
            .configure(marketplace::configure)
            .configure(supplier_management::routes::configure)
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await?;

    // Graceful shutdown
    worker_handle.abort();
    retry_handle.abort();
    subscriber_handle.abort();

    Ok(())
}

