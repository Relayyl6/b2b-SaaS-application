pub mod errors;
pub mod events;
use actix_web::{web, App, HttpServer};

mod db;
mod models;
pub mod pricing;
mod redis_pub;
mod redis_sub;
pub mod returns;
mod routes;
pub mod tax;
mod worker;
use tokio::spawn;

use crate::worker::order_expiration_worker as expiration_worker;

use crate::redis_pub::RedisPublisher;
use redis::Client as RedisClient;

use dotenvy::dotenv;
use platform::{metrics, observability};
use std::env;

use crate::redis_sub::listen_to_redis_events;

use platform::middleware::TenantAuthMiddleware;

use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::create_order,
        routes::get_order,
        routes::update_status,
        routes::delete_order,
        returns::create_return,
        tax::calculate_tax,
        pricing::calculate_pricing,
    ),
    components(
        schemas(
            models::Order,
            models::OrderAuditLog,
            models::CreateOrderRequest,
            models::UpdateOrderStatus,
            models::OrderStatus,
            models::OrderEvent,
            returns::CreateRmaRequest,
            returns::RmaResponse,
            returns::RmaItem,
            tax::CalculateTaxRequest,
            tax::TaxResponse,
            tax::TaxRate,
            pricing::PricingRequest,
            pricing::PricingResponse,
            pricing::CartItem
        )
    ),
    tags(
        (name = "order-service", description = "Order Lifecycle & Management API")
    )
)]
struct ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    observability::init_observability("order-service");
    metrics::init_metrics("order-service");

    let redis_url = env::var("REDIS_URL").ok();
    let port = env::var("SERVICE_PORT")
        .or_else(|_| env::var("PORT"))
        .unwrap_or_else(|_| "3005".to_string());

    let pool = db::get_db_pool().await;

    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator
        .run(&pool)
        .await
        .expect("Migrations Failed");

    let redis_client = web::Data::new(
        RedisClient::open(
            redis_url
                .clone()
                .unwrap_or_else(|| "redis://127.0.0.1:6379".to_string()),
        )
        .expect("redis client"),
    );

    let redis_pub = match &redis_url {
        Some(url) => match RedisPublisher::new(url).await {
            Ok(pubw) => web::Data::new(pubw),
            Err(e) => {
                eprintln!("⚠️ Failed to connect to Redis: {:?}", e);
                eprintln!("⚠️ Continuing without Redis publishing capabilities...");
                web::Data::new(RedisPublisher::new_noop())
            }
        },
        None => {
            eprintln!("⚠️ No REDIS_URL configured — using no-op publisher");
            web::Data::new(RedisPublisher::new_noop())
        }
    };

    platform::streams::start_outbox_worker(pool.clone(), redis_pub.publisher.clone());

    expiration_worker::start_order_expiration_worker(pool.clone(), redis_pub.get_ref().clone())
        .await;

    // spawn Redis listener in background
    let pool_clone = pool.clone();
    spawn(async move {
        let _ = listen_to_redis_events(pool_clone).await;
    });

    tracing::info!("Order Service listening on 0.0.0.0:{}", port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .app_data(redis_pub.clone())
            .app_data(redis_client.clone())
            .route("/metrics", web::get().to(metrics::metrics_handler))
            .route(
                "/health",
                web::get().to(|| async { actix_web::HttpResponse::Ok().body("OK") }),
            )
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi()),
            )
            .service(
                web::scope("/api/v1")
                    .wrap(TenantAuthMiddleware::with_redis(
                        redis_client.get_ref().clone(),
                    ))
                    .service(routes::create_order)
                    .service(routes::get_order)
                    .service(routes::update_status)
                    .service(routes::delete_order)
                    .configure(returns::configure)
                    .configure(tax::configure)
                    .configure(pricing::configure),
            )
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}
