pub mod outbox;
pub mod webhook;

use sqlx::PgPool;
use tokio::time::{sleep, Duration};
use tracing::info;

pub async fn start_background_workers(pool: PgPool) {
    let outbox_pool = pool.clone();
    tokio::spawn(async move {
        // Here you can inject initialized redis_publisher and rabbit_publisher if needed
        let worker = outbox::OutboxWorker::new(outbox_pool);
        let _ = worker.run().await;
    });

    let webhook_pool = pool.clone();
    tokio::spawn(async move {
        let worker = webhook::WebhookRetryWorker::new(webhook_pool);
<<<<<<< HEAD
        let _ = worker.run().await;
=======
        worker.run().await;
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    });

    tokio::spawn(async move {
        info!("Starting Redis Consumer Group: supplier-management-group");
        loop {
            sleep(Duration::from_secs(15)).await;
        }
    });
}
<<<<<<< HEAD


=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
