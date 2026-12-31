use actix_cors::Cors;
use actix_web::http::header;
use actix_web::middleware::{DefaultHeaders, Logger};
use actix_web::{web, App, Error, HttpMessage, HttpRequest, HttpResponse, HttpServer};
use awc::Client;
use env_logger::Env;
use platform::middleware::rate_limiter::RateLimiter;
use platform::middleware::request_id::RequestId;
use platform::middleware::tenant_middleware::load_jwks_from_env;
use platform::middleware::TenantAuthMiddleware;
use platform::tenant::TenantContext;
use sqlx::postgres::PgPoolOptions;

async fn forward_request(
    req: HttpRequest,
    payload: web::Payload,
    client: web::Data<Client>,
) -> Result<HttpResponse, Error> {
    let path = req.path();

    // Map paths to service URLs (aligned with AGENTS.md ports)
    let host = if path.starts_with("/api/v1/orders") {
        std::env::var("ORDER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3005".to_string())
    } else if path.starts_with("/api/v1/inventory") {
        std::env::var("INVENTORY_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3006".to_string())
    } else if path.starts_with("/api/v1/analytics")
        || path.starts_with("/api/v1/ai")
        || path.starts_with("/api/v3/ai")
        || path.starts_with("/api/v1/commerce")
        || path.starts_with("/api/v1/catalog")
        || path.starts_with("/api/v3/catalog")
        || path.starts_with("/api/v1/crm")
        || path.starts_with("/api/v1/growth")
        || path.starts_with("/api/v1/data")
        || path.starts_with("/api/v1/security")
        || path.starts_with("/api/v1/infrastructure")
        || path.starts_with("/api/v1/webhooks")
        || path.starts_with("/api/v1/events/store")
        || path.starts_with("/recommendations")
        || path.starts_with("/reports")
    {
        std::env::var("ANALYTICS_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3007".to_string())
    } else if path.starts_with("/api/v1/payments") {
        std::env::var("PAYMENTS_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3010".to_string())
    } else if path.starts_with("/api/v1/products") {
        std::env::var("PRODUCT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3003".to_string())
    } else if path.starts_with("/api/v1/logistics") {
        std::env::var("LOGISTICS_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3008".to_string())
    } else if path.starts_with("/api/v1/suppliers") {
        std::env::var("SUPPLIER_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3011".to_string())
    } else if path.starts_with("/api/v1/notifications") {
        std::env::var("NOTIFICATIONS_SERVICE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:3009".to_string())
    } else if path.starts_with("/api/v1/users") {
        std::env::var("USER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3004".to_string())
    } else if path.starts_with("/api/v1/tenants") {
        std::env::var("TENANT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3002".to_string())
    } else {
        return Ok(HttpResponse::NotFound().body("Service mapping not found in gateway"));
    };

    let target_url = format!("{}{}", host, req.uri());

    // Build forwarded request while stripping spoofable identity/tier headers from the client
    let mut forwarded_req = client
        .request(req.method().clone(), target_url)
        .no_decompress();

    for (name, value) in req.headers().iter() {
        let lower = name.as_str().to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "host" | "connection" | "x-tenant-id" | "x-user-id" | "x-tenant-tier"
        ) {
            continue;
        }
        forwarded_req = forwarded_req.insert_header((name.clone(), value.clone()));
    }

    // Re-inject verified identity strictly from TenantAuthMiddleware's TenantContext extension
    if let Some(ctx) = req.extensions().get::<TenantContext>() {
        forwarded_req = forwarded_req.insert_header(("x-tenant-id", ctx.tenant_id.to_string()));
        if let Some(uid) = ctx.user_id {
            forwarded_req = forwarded_req.insert_header(("x-user-id", uid.to_string()));
        }
        forwarded_req = forwarded_req.insert_header(("x-tenant-tier", ctx.tier.to_string()));
    }

    let res = forwarded_req
        .send_stream(payload)
        .await
        .map_err(|e| {
            tracing::error!("Gateway upstream forwarding error: {}", e);
            actix_web::error::ErrorBadGateway("Upstream service error")
        })?;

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
    tracing::info!("CaaS API Gateway booting on 0.0.0.0:{}", gateway_port);

    let is_prod = std::env::var("ENVIRONMENT").as_deref() == Ok("production");

    let redis_url = match std::env::var("REDIS_URL") {
        Ok(u) if !u.trim().is_empty() => u,
        _ if is_prod => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "REDIS_URL must be set in production",
            ));
        }
        _ => "redis://127.0.0.1:6379".to_string(),
    };
    let redis_client = redis::Client::open(redis_url).expect("Failed to create Redis client");

    let db_url = match std::env::var("DATABASE_URL") {
        Ok(u) if !u.trim().is_empty() => u,
        _ => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "DATABASE_URL must be set (no hardcoded credentials allowed)",
            ));
        }
    };
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    let jwk_set = load_jwks_from_env().map_err(|e| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("Failed to load JWKS: {}", e),
        )
    })?;

    let allowed_origins: Vec<String> = std::env::var("ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://localhost:3000".to_string())
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    let gateway_pool = pool.clone();
    let gateway_redis = redis_client.clone();
    let gateway_jwks = jwk_set.clone();

    HttpServer::new(move || {
        let mut cors = Cors::default()
            .allowed_methods(vec!["GET", "POST", "PUT", "PATCH", "DELETE", "OPTIONS"])
            .allowed_headers(vec![
                header::AUTHORIZATION,
                header::ACCEPT,
                header::CONTENT_TYPE,
                header::HeaderName::from_static("x-api-key"),
                header::HeaderName::from_static("x-request-id"),
                header::HeaderName::from_static("idempotency-key"),
            ])
            .max_age(3600);
        for origin in &allowed_origins {
            cors = cors.allowed_origin(origin);
        }

        App::new()
            .app_data(web::Data::new(gateway_pool.clone()))
            .app_data(web::Data::new(gateway_redis.clone()))
            .app_data(web::Data::new(Client::default()))
            .wrap(Logger::default())
            .wrap(
                DefaultHeaders::new()
                    .add((
                        "Strict-Transport-Security",
                        "max-age=63072000; includeSubDomains; preload",
                    ))
                    .add(("Content-Security-Policy", "default-src 'none'; frame-ancestors 'none'"))
                    .add(("X-Frame-Options", "DENY"))
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add(("Referrer-Policy", "no-referrer"))
                    .add(("Cache-Control", "no-store")),
            )
            .wrap(cors)
            .wrap(RequestId)
            .wrap(RateLimiter {
                redis_client: redis_client.clone(),
            })
            .wrap(
                TenantAuthMiddleware::with_redis(redis_client.clone())
                    .with_jwks(gateway_jwks.clone()),
            )
            // Safe 1 MiB default body limit (override per bulk route if needed)
            .app_data(web::JsonConfig::default().limit(1024 * 1024))
            .app_data(web::PayloadConfig::new(1024 * 1024))
            .route(
                "/health",
                web::get().to(|| async {
                    HttpResponse::Ok().json(serde_json::json!({
                        "status": "ok",
                        "gateway": "caas-api-gateway",
                        "version": env!("CARGO_PKG_VERSION")
                    }))
                }),
            )
            .route("/api/v1/{tail:.*}", web::to(forward_request))
            .route("/api/v3/{tail:.*}", web::to(forward_request))
            .route("/recommendations/{tail:.*}", web::to(forward_request))
            .route("/reports", web::to(forward_request))
            .route("/reports/{tail:.*}", web::to(forward_request))
    })
    .bind(format!("0.0.0.0:{}", gateway_port))?
    .run()
    .await
}
