use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;
use actix_web::{web, App, HttpServer};
use dotenvy::dotenv;
use sqlx::PgPool;
use std::env;

use platform::{metrics, observability};

mod auth;
mod models;
pub mod integrations;
pub mod audit;
mod handlers;
mod routes;
mod db;
mod errors;
mod events;

use models::*;

#[derive(utoipa::OpenApi)]
#[openapi(
    paths(
        handlers::create_tenant,
        handlers::get_tenant,
        handlers::list_tenants,
        handlers::update_tenant,
        handlers::delete_tenant,
        handlers::list_api_keys,
        handlers::generate_api_key,
        handlers::revoke_api_key,
        handlers::health,
        handlers::create_custom_field,
        handlers::get_custom_fields
    ),
    components(
        schemas(
            Tenant,
            TenantConfig,
            PaymentConfig,
            FeatureFlags,
            ApiKey,
            ApiKeyResponse,
            CreateTenantRequest,
            CreateCustomFieldRequest,
            UpdateTenantRequest,
            GenerateKeyRequest,
            GenerateKeyResponse,
            TenantResponse,
            ListTenantsResponse,
            ListApiKeysResponse,
            HealthResponse
        )
    ),
    tags(
        (name = "tenant-management", description = "Tenant Management API")
    ),
    info(
        title = "Tenant Management API",
        version = "1.0.0",
        description = "Multi-tenant isolation and API key management for the B2B CaaS platform"
    )
)]
pub struct ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    observability::init_observability("tenant-management");
    metrics::init_metrics("tenant-management");

    let db_url = env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://postgres:commerce_secret@127.0.0.1:5432/commerce_db".to_string());
    
    let pool = PgPool::connect(&db_url).await.expect("Failed to connect to DB");

    let port = env::var("TENANT_MANAGEMENT_PORT")
        .unwrap_or_else(|_| "3004".to_string());

    tracing::info!("Tenant Management Service listening on 0.0.0.0:{}", port);

    let redis_url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379/".to_string());
    let stream_publisher = platform::streams::StreamPublisher::new(&redis_url).unwrap_or_else(|_| platform::streams::StreamPublisher::noop());
    let repo = web::Data::new(db::TenantRepo::new());

    let pool_clone = pool.clone();
    actix_web::rt::spawn(async move {
        if let Err(e) = tenant_management::redis_sub::listen_to_events(pool_clone).await {
            tracing::error!("Redis listener failed: {}", e);
        }
    });

    platform::streams::start_outbox_worker(pool.clone(), stream_publisher.clone());

    HttpServer::new(move || {

        App::new()
            .service(
                SwaggerUi::new("/swagger-ui/{_:.*}")
                    .url("/api-docs/openapi.json", ApiDoc::openapi())
            )
            .app_data(web::Data::new(pool.clone()))
            .app_data(repo.clone())
            .app_data(web::Data::new(stream_publisher.clone()))
            .configure(integrations::configure)
            .configure(audit::configure)
            .configure(routes::configure)
    })
    .bind(format!("0.0.0.0:{}", port))?
    .run()
    .await
}
