use actix_web::{web, App, HttpServer, HttpResponse};
use sqlx::postgres::PgPoolOptions;
use actix_cors::Cors;
use actix_web::middleware::{Logger, DefaultHeaders};
use env_logger::Env;
use platform::middleware::request_id::RequestId;
use platform::middleware::TenantAuthMiddleware;
use jsonwebtoken::jwk::JwkSet;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize standard logging (equivalent to morgan("dev"))
    env_logger::init_from_env(Env::new().default_filter_or("info"));

<<<<<<< HEAD
    println!("🚀 CaaS API Gateway booting on http://127.0.0.1:8080");
    
    // Connect to Redis for the TenantAuthMiddleware
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let redis_client = redis::Client::open(redis_url).expect("Failed to create Redis client");
=======
    println!("🚀 CaaS API Gateway booting on http://0.0.0.0:3000");
    
    // Connect to Redis for the TenantAuthMiddleware
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let redis_client = redis::Client::open(redis_url.clone()).expect("Failed to create Redis client");
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    println!("✅ Gateway connected to Redis for Rate Limiting & Auth");

    println!("   Routing table:");
    println!("   GET  /health                  → Gateway health");
    println!("   *    /api/v1/orders/*         → order-service");
    println!("   *    /api/v1/products/*       → product-catalog");
    println!("   *    /api/v1/payments/*       → payments");
    println!("   *    /api/v1/inventory/*      → inventory-service");
    println!("   *    /api/v1/logistics/*      → logistics");
    println!("   *    /api/v1/suppliers/*      → supplier-management");
    println!("   *    /api/v1/analytics/*      → analytics");
    println!("   *    /api/v1/notifications/*  → notifications");
    println!("   *    /api/v1/users/*          → user-management");
    println!("   *    /api/v1/tenants/*        → tenant-management");
    // Connect to PostgreSQL
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://commerce_user:commerce_secret@127.0.0.1:5432/commerce_shared".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");
    println!("✅ Gateway connected to PostgreSQL Database");

<<<<<<< HEAD
    // Load Identity Provider Public Keys (JWKS)
    let jwks_str = std::fs::read_to_string("jwks.json").unwrap_or_else(|_| "{\"keys\":[]}".to_string());
    
    let jwk_set: JwkSet = serde_json::from_str(&jwks_str).expect("Failed to parse JWKS");
    println!("🔐 Gateway loaded Identity Provider JWKS successfully");
=======
    // ─── JWKS Loading ─────────────────────────────────────────────────────────
    //
    // The Gateway needs the Identity Provider's RSA Public Keys to verify JWTs.
    // Switch between LOCAL DEV and PRODUCTION by commenting/uncommenting below.

    // ── [LOCAL DEV] ───────────────────────────────────────────────────────────
    // Reads public keys from the jwks.json file you generated locally.
    // Switch to the PRODUCTION block below before deploying.
    let jwks_str = std::fs::read_to_string("jwks.json")
        .expect("jwks.json not found. Run scripts/simulate_auth0_prod.py or set JWKS_URL for production.");
    let jwk_set: JwkSet = serde_json::from_str(&jwks_str).expect("Failed to parse jwks.json");
    println!("🔐 [DEV] Gateway loaded JWKS from local jwks.json");

    // ── [PRODUCTION] ──────────────────────────────────────────────────────────
    // Fetches live public keys directly from your Identity Provider (Auth0/Cognito).
    // Set JWKS_URL in your environment or CI/CD secrets before enabling this.
    // Example (Auth0):  JWKS_URL=https://your-tenant.us.auth0.com/.well-known/jwks.json
    // Example (Cognito): JWKS_URL=https://cognito-idp.us-east-1.amazonaws.com/<pool_id>/.well-known/jwks.json
    //
    // let jwks_url = std::env::var("JWKS_URL")
    //     .expect("JWKS_URL must be set in production");
    // let jwks_str = reqwest::get(&jwks_url).await
    //     .expect("Failed to fetch JWKS from Identity Provider")
    //     .text().await
    //     .expect("Failed to read JWKS response");
    // let jwk_set: JwkSet = serde_json::from_str(&jwks_str).expect("Failed to parse JWKS from IdP");
    // println!("🔐 [PROD] Gateway fetched live JWKS from {}", jwks_url);
    // ─────────────────────────────────────────────────────────────────────────
>>>>>>> eac663331d34137c4223482489047e4a77fa5213

    let gateway_pool = pool.clone();
    let gateway_redis = redis_client.clone();
    let gateway_jwks = jwk_set.clone();

<<<<<<< HEAD
    HttpServer::new(move || {

=======
    // Initialize module-specific dependencies (Streams)
    let redis_pub = platform::streams::StreamPublisher::new(&redis_url)
        .unwrap_or_else(|_| platform::streams::StreamPublisher::noop());

    HttpServer::new(move || {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);
<<<<<<< HEAD
=======
            
        let user_repo = user_management::db::UserRepo::new(gateway_pool.clone());
>>>>>>> eac663331d34137c4223482489047e4a77fa5213

        App::new()
            .app_data(web::Data::new(gateway_pool.clone()))
            .app_data(web::Data::new(gateway_redis.clone()))
<<<<<<< HEAD
=======
            // user-management specific dependencies
            .app_data(web::Data::new(user_repo))
            .app_data(web::Data::new(redis_pub.clone()))
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
            // 1. Morgan Logging
            .wrap(Logger::default())
            // 2. Helmet (Security Headers)
            .wrap(DefaultHeaders::new()
                .add(("X-XSS-Protection", "1; mode=block"))
                .add(("X-Frame-Options", "DENY"))
                .add(("X-Content-Type-Options", "nosniff"))
            )
            // 3. CORS
            .wrap(cors)
            // 4. Trace ID Injection
            .wrap(RequestId)
            // 5. Authentication & Rate Limiting (Redis)
            .wrap(TenantAuthMiddleware::with_redis(redis_client.clone()).with_jwks(gateway_jwks.clone()))
            
            // 6. Payload limits (50mb)
            .app_data(web::JsonConfig::default().limit(50 * 1024 * 1024))
            .app_data(web::PayloadConfig::new(50 * 1024 * 1024))

            // Gateway health probe
            .route("/health", web::get().to(|| async {
                HttpResponse::Ok().json(serde_json::json!({
                    "status": "ok",
                    "gateway": "caas-api-gateway",
                    "version": env!("CARGO_PKG_VERSION")
                }))
            }))

            // ── Domain services ───────────────────────────────────────────────
            .service(web::scope("/api/v1/orders")
                .configure(order_service::routes::configure))
            .service(web::scope("/api/v1/products")
                .configure(product_catalog::routes::configure))
            .service(web::scope("/api/v1/payments")
                .configure(payments::routes::configure))
            .service(web::scope("/api/v1/inventory")
                .configure(inventory_service::routes::configure))
            .service(web::scope("/api/v1/logistics")
                .configure(logistics::routes::configure))
            .service(web::scope("/api/v1/suppliers")
                .configure(supplier_management::routes::configure))
            .service(web::scope("/api/v1/analytics")
                .configure(analytics::routes::configure))
            .service(web::scope("/api/v1/notifications")
                .configure(notifications::routes::configure))
            .service(web::scope("/api/v1/users")
                .configure(user_management::routes::configure))
            .service(web::scope("/api/v1/tenants")
                .configure(tenant_management::routes::configure))
    })
<<<<<<< HEAD
    .bind(("127.0.0.1", 8080))?
=======
    .bind(("0.0.0.0", 3000))?
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    .run()
    .await
}
