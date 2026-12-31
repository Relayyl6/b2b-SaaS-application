pub mod events;
pub mod errors;
mod db;
mod dlq_pub;
mod handlers;
mod routes;
mod models;
mod provider;
mod redis_sub;
mod worker;
pub mod webhooks;

use actix_web::{web, App, HttpServer};
use dotenvy::dotenv;
use platform::db_router::DynamicPoolRouter;
use platform::middleware::tenant_middleware::TenantAuthMiddleware;
use platform::{metrics, observability};
use redis::Client;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tokio::spawn;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::provider::NotificationProvider;

#[derive(OpenApi)]
#[openapi(
    paths(
        handlers::create_notification,
        handlers::list_notifications,
        handlers::get_notification,
        handlers::mark_notification_read,
        handlers::register_device,
        handlers::list_user_devices,
        handlers::disable_device,
        handlers::get_preferences,
        handlers::update_preferences,
        handlers::health
    )
)]
struct ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    observability::init_observability("notifications");
    metrics::init_metrics("notifications");

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let redis_url = env::var("REDIS_URL").ok();
    let port = env::var("SERVICE_PORT")
        .or_else(|_| env::var("PORT"))
        .unwrap_or_else(|_| "3010".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("failed to connect postgres");

    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator
        .run(&pool)
        .await
        .expect("migrations failed");

    let db_router = web::Data::new(DynamicPoolRouter::new(pool.clone()));
    let provider = web::Data::new(NotificationProvider::from_env());
    let dlq_publisher = web::Data::new(dlq_pub::DlqPublisher::new().await);

    let redis_client = web::Data::new(
        redis_url
            .as_ref()
            .map(|url| Client::open(url.as_str()))
            .unwrap_or_else(|| {
                eprintln!("⚠️ REDIS_URL not set — using noop client.");
                Ok(Client::open("redis://localhost:6379").unwrap())
            })
            .unwrap(),
    );

    worker::start_delivery_worker(pool.clone(), provider.clone(), dlq_publisher.clone()).await;

    crate::webhooks::start_webhook_worker(pool.clone()).await;
    let amqp_url = std::env::var("AMQP_URL").ok();
    crate::worker::start_dlq_consumer(pool.clone(), amqp_url).await;

    if redis_url.is_some() {
        let pool_clone = pool.clone();
        spawn(async move {
            if let Err(e) = redis_sub::listen_to_redis_events(pool_clone).await {
                eprintln!("notifications redis listener stopped: {e}");
            }
        });
    }

    tracing::info!("Notifications Service listening on 0.0.0.0:{port}");

    HttpServer::new(move || {
        let tenant_middleware = TenantAuthMiddleware::with_redis(redis_client.get_ref().clone());
        App::new()
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
            )
            .wrap(tenant_middleware)
            .app_data(db_router.clone())
            .app_data(provider.clone())
            .app_data(redis_client.clone())
            .configure(routes::configure)
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}