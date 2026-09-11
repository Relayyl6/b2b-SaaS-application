use actix_web::{web, App, HttpServer, HttpResponse, HttpRequest, Error};
use sqlx::postgres::PgPoolOptions;
use actix_cors::Cors;
use actix_web::middleware::{Logger, DefaultHeaders};
use env_logger::Env;
use platform::middleware::request_id::RequestId;
use platform::middleware::TenantAuthMiddleware;
use jsonwebtoken::jwk::JwkSet;
use awc::Client;

async fn forward_request(
    req: HttpRequest,
    payload: web::Payload,
    client: web::Data<Client>,
) -> Result<HttpResponse, Error> {
    let path = req.path();
    
    // Map paths to service URLs (supports Docker networking)
    let host = if path.starts_with("/api/v1/orders") {
        std::env::var("ORDER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8081".to_string())
    } else if path.starts_with("/api/v1/inventory") {
        std::env::var("INVENTORY_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8082".to_string())
    } else if path.starts_with("/api/v1/analytics") {
        std::env::var("ANALYTICS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string())
    } else if path.starts_with("/api/v1/payments") {
        std::env::var("PAYMENTS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8084".to_string())
    } else if path.starts_with("/api/v1/products") {
        std::env::var("PRODUCT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8085".to_string())
    } else if path.starts_with("/api/v1/logistics") {
        std::env::var("LOGISTICS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8086".to_string())
    } else if path.starts_with("/api/v1/suppliers") {
        std::env::var("SUPPLIER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8087".to_string())
    } else if path.starts_with("/api/v1/notifications") {
        std::env::var("NOTIFICATIONS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8088".to_string())
    } else if path.starts_with("/api/v1/users") {
        std::env::var("USER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8089".to_string())
    } else if path.starts_with("/api/v1/tenants") {
        std::env::var("TENANT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:8090".to_string())
    } else {
        return Ok(HttpResponse::NotFound().body("Service mapping not found in gateway"));
    };

    let target_url = format!("{}{}", host, req.uri());
    
    let mut forwarded_req = client
        .request_from(target_url, req.head())
        .no_decompress();

    // Propagate context headers injected by TenantAuthMiddleware
    if let Some(tenant_id) = req.headers().get("x-tenant-id") {
        forwarded_req = forwarded_req.insert_header(("x-tenant-id", tenant_id.clone()));
    }
    if let Some(user_id) = req.headers().get("x-user-id") {
        forwarded_req = forwarded_req.insert_header(("x-user-id", user_id.clone()));
    }
    if let Some(trace_id) = req.headers().get("x-request-id") {
        forwarded_req = forwarded_req.insert_header(("x-request-id", trace_id.clone()));
    }

    let res = forwarded_req
        .send_stream(payload)
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    let mut client_resp = HttpResponse::build(res.status());
    for (header_name, header_value) in res.headers().iter().filter(|(h, _)| *h != "connection") {
        client_resp.insert_header((header_name.clone(), header_value.clone()));
    }
    
    Ok(client_resp.streaming(res))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(Env::new().default_filter_or("info"));

    let gateway_port = std::env::var("PORT").unwrap_or_else(|_| "8000".to_string());
    println!("🚀 CaaS API Gateway booting on 0.0.0.0:{}", gateway_port);
    
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let redis_client = redis::Client::open(redis_url).expect("Failed to create Redis client");
    println!("🔌 Gateway connected to Redis for Rate Limiting & Auth");

    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://commerce_user:commerce_secret@127.0.0.1:5432/commerce_shared".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");
    println!("🔌 Gateway connected to PostgreSQL Database");

    let jwks_str = std::fs::read_to_string("jwks.json").unwrap_or_else(|_| "{\"keys\":[]}".to_string());
    let jwk_set: JwkSet = serde_json::from_str(&jwks_str).expect("Failed to parse JWKS");
    println!("🔐 Gateway loaded Identity Provider JWKS successfully");

    let gateway_pool = pool.clone();
    let gateway_redis = redis_client.clone();
    let gateway_jwks = jwk_set.clone();

    HttpServer::new(move || {
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);
            
        App::new()
            .app_data(web::Data::new(gateway_pool.clone()))
            .app_data(web::Data::new(gateway_redis.clone()))
            .app_data(web::Data::new(Client::default()))
            .wrap(Logger::default())
            .wrap(DefaultHeaders::new()
                .add(("X-XSS-Protection", "1; mode=block"))
                .add(("X-Frame-Options", "DENY"))
                .add(("X-Content-Type-Options", "nosniff"))
            )
            .wrap(cors)
            .wrap(RequestId)
            .wrap(TenantAuthMiddleware::with_redis(redis_client.clone()).with_jwks(gateway_jwks.clone()))
            .app_data(web::JsonConfig::default().limit(50 * 1024 * 1024))
            .app_data(web::PayloadConfig::new(50 * 1024 * 1024))
            .route("/health", web::get().to(|| async {
                HttpResponse::Ok().json(serde_json::json!({
                    "status": "ok",
                    "gateway": "caas-api-gateway",
                    "version": env!("CARGO_PKG_VERSION")
                }))
            }))
            .route("/api/v1/{tail:.*}", web::to(forward_request))
    })
    .bind(format!("0.0.0.0:{}", gateway_port))?
    .run()
    .await
}
