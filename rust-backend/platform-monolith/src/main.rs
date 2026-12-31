//! platform-monolith — Single-port (:8080) MVP host for the CaaS Platform.
//!
//! Lets you validate the entire platform cheaply on ONE Neon PostgreSQL DB +
//! ONE Redis (e.g. Upstash Free Tier) + ZERO RabbitMQ:
//!   - Mounts ALL 661 `analytics` domain routes (AI, Commerce/RFQ, CRM, Catalog,
//!     Growth, Data, Security, Infrastructure, Webhooks, Central Event Store,
//!     Reports, Recommendations) **in-process** under `/api/v1` (and `/api/v3`).
//!   - Proxies `/api/v1/{orders,inventory,products,payments,logistics,suppliers,
//!     notifications,users,tenants}` to their configured service URLs so the
//!     frontend always talks to ONE port (`:8080`).
//!   - When any service becomes a bottleneck, simply deploy it on its own host
//!     and point its `*_SERVICE_URL` env var there — zero frontend changes.

use actix_web::middleware::Logger;
use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer};
use chrono::Utc;
use platform::middleware::tenant_middleware::{load_jwks_from_env, TenantAuthMiddleware};
use serde_json::json;
use sqlx::postgres::PgPoolOptions;
use std::env;
use tracing::{error, info, warn};

fn upstream_for_path(path: &str) -> Option<(&'static str, String)> {
    let (name, env_key, default_port) = if path.starts_with("/api/v1/orders") {
        ("order-service", "ORDER_SERVICE_URL", 3005)
    } else if path.starts_with("/api/v1/inventory") {
        ("inventory-management", "INVENTORY_SERVICE_URL", 3006)
    } else if path.starts_with("/api/v1/products") {
        ("product-catalog", "PRODUCT_SERVICE_URL", 3003)
    } else if path.starts_with("/api/v1/payments") {
        ("payments", "PAYMENTS_SERVICE_URL", 3010)
    } else if path.starts_with("/api/v1/logistics") {
        ("logistics", "LOGISTICS_SERVICE_URL", 3008)
    } else if path.starts_with("/api/v1/suppliers") {
        ("supplier-management", "SUPPLIER_SERVICE_URL", 3011)
    } else if path.starts_with("/api/v1/notifications") {
        ("notifications", "NOTIFICATIONS_SERVICE_URL", 3009)
    } else if path.starts_with("/api/v1/users") {
        ("user-management", "USER_SERVICE_URL", 3004)
    } else if path.starts_with("/api/v1/tenants") {
        ("tenant-management", "TENANT_SERVICE_URL", 3002)
    } else {
        return None;
    };
    let url = env::var(env_key).unwrap_or_else(|_| format!("http://127.0.0.1:{}", default_port));
    Some((name, url))
}

async fn proxy_service(
    req: HttpRequest,
    body: web::Bytes,
    http: web::Data<reqwest::Client>,
) -> HttpResponse {
    let path = req.path();
    let Some((service_name, base_url)) = upstream_for_path(path) else {
        return HttpResponse::NotFound().json(json!({
            "error": "route_not_found",
            "path": path
        }));
    };

    let target = match req.uri().query() {
        Some(q) => format!("{}{}?{}", base_url.trim_end_matches('/'), path, q),
        None => format!("{}{}", base_url.trim_end_matches('/'), path),
    };

    let method = reqwest::Method::from_bytes(req.method().as_str().as_bytes())
        .unwrap_or(reqwest::Method::GET);

    let mut builder = http.request(method, &target).body(body.to_vec());
    for (name, val) in req.headers() {
        let lower = name.as_str().to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "host" | "content-length" | "connection" | "x-tenant-id"
        ) {
            continue;
        }
        if let Ok(v) = val.to_str() {
            builder = builder.header(name.as_str(), v);
        }
    }

    match builder.send().await {
        Ok(resp) => {
            let status = actix_web::http::StatusCode::from_u16(resp.status().as_u16())
                .unwrap_or(actix_web::http::StatusCode::BAD_GATEWAY);
            let mut out = HttpResponse::build(status);
            for (k, v) in resp.headers() {
                if k.as_str().eq_ignore_ascii_case("transfer-encoding") {
                    continue;
                }
                if let Ok(s) = v.to_str() {
                    out.append_header((k.as_str(), s));
                }
            }
            let bytes = resp.bytes().await.unwrap_or_default();
            out.body(bytes)
        }
        Err(err) => {
            warn!(service = service_name, error = %err, "Upstream service unavailable");
            HttpResponse::BadGateway().json(json!({
                "error": "upstream_unavailable",
                "service": service_name,
                "message": format!("{} is not running at {}", service_name, base_url),
            }))
        }
    }
}

async fn liveness() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "status": "ok",
        "mode": "platform-monolith",
        "timestamp": Utc::now()
    }))
}

async fn readiness(pool: web::Data<sqlx::PgPool>) -> HttpResponse {
    match sqlx::query_scalar::<_, i32>("SELECT 1")
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(_) => HttpResponse::Ok().json(json!({
            "status": "ready",
            "mode": "platform-monolith",
            "postgres": "ok",
            "rabbitmq": "optional (disabled in MVP mode)",
            "timestamp": Utc::now()
        })),
        Err(e) => HttpResponse::ServiceUnavailable().json(json!({
            "status": "degraded",
            "postgres": e.to_string(),
            "timestamp": Utc::now()
        })),
    }
}

async fn services_directory() -> HttpResponse {
    HttpResponse::Ok().json(json!({
        "mode": "platform-monolith",
        "port": env::var("PORT").unwrap_or_else(|_| "8080".to_string()),
        "in_process": [
            "analytics (661 routes across 14 domains: ai, analytics, catalog, commerce, crm, data, events_store, growth, infrastructure, recommendations, reports, security, webhooks, core)"
        ],
        "proxied_services": {
            "order-service": env::var("ORDER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3005".into()),
            "inventory-management": env::var("INVENTORY_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3006".into()),
            "product-catalog": env::var("PRODUCT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3003".into()),
            "payments": env::var("PAYMENTS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3010".into()),
            "logistics": env::var("LOGISTICS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3008".into()),
            "supplier-management": env::var("SUPPLIER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3011".into()),
            "notifications": env::var("NOTIFICATIONS_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3009".into()),
            "user-management": env::var("USER_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3004".into()),
            "tenant-management": env::var("TENANT_SERVICE_URL").unwrap_or_else(|_| "http://127.0.0.1:3002".into()),
        }
    }))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .init();

    let port: u16 = env::var("PORT")
        .or_else(|_| env::var("MONOLITH_PORT"))
        .unwrap_or_else(|_| "8080".into())
        .parse()
        .expect("valid PORT");

    let database_url = env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set (use analytics_app non-bypass role at runtime)");
    let redis_url = env::var("REDIS_URL")
        .unwrap_or_else(|_| "redis://127.0.0.1:6379".into());

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("failed to connect to PostgreSQL");

    let jwks = load_jwks_from_env().unwrap_or_else(|e| {
        error!(error = %e, "JWKS initialization failed");
        std::process::exit(1);
    });

    let redis_client = redis::Client::open(redis_url.as_str())
        .expect("failed to initialize Redis client");

    let rfq_service = web::Data::new(analytics::handlers::rfq_handlers::RfqService::new(
        pool.clone(),
        redis_client.clone(),
    ));
    let http_client = web::Data::new(
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .expect("reqwest client"),
    );

    info!("platform-monolith listening on 0.0.0.0:{} (in-process analytics + single-port proxy)", port);

    HttpServer::new(move || {
        let auth = TenantAuthMiddleware::with_redis(redis_client.clone()).with_jwks(jwks.clone());

        App::new()
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .app_data(web::Data::new(redis_client.clone()))
            .app_data(rfq_service.clone())
            .app_data(http_client.clone())
            .app_data(web::JsonConfig::default().limit(1024 * 1024))
            .app_data(web::PayloadConfig::new(1024 * 1024))
            // Unauthenticated probes & service directory
            .route("/healthz", web::get().to(liveness))
            .route("/readyz", web::get().to(readiness))
            .route("/api/v1/services", web::get().to(services_directory))
            // Authenticated single-port API surface
            .service(
                web::scope("")
                    .wrap(auth)
                    .configure(analytics::routes::configure)
                    .configure(analytics::reporting::configure)
                    .configure(analytics::recommendations::configure)
                    .route("/", web::get().to(analytics::handlers::analytics_handlers::get_analytics))
                    // Proxy remaining 9 microservices transparently on the same :8080 port
                    .route("/api/v1/orders{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/inventory{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/products{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/payments{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/logistics{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/suppliers{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/notifications{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/users{tail:.*}", web::to(proxy_service))
                    .route("/api/v1/tenants{tail:.*}", web::to(proxy_service)),
            )
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
