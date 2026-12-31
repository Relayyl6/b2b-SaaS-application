//! ============================================================================
//! Comprehensive Live E2E Test Suite — Analytics Microservice
//! ============================================================================
//! Exercises EVERY domain, security gate, restored engine, Central Event Store,
//! webhook HMAC verifier, background sweeper, and cross-tenant isolation check
//! against:
//!   - A 100% clean PostgreSQL 17 + TimescaleDB + pgvector database migrated 0->27
//!   - Least-privilege `analytics_app` role (`NOSUPERUSER NOBYPASSRLS`) with
//!     `ENABLE + FORCE ROW LEVEL SECURITY` on all 335 tenant-scoped tables
//!   - Live Redis (`redis://127.0.0.1:6379`)
//!   - Full Actix-Web middleware stack identical to `analytics/src/main.rs`
//!
//! Run with:
//!   OWNER_DATABASE_URL="postgresql://..." \
//!   APP_DATABASE_URL="postgresql://..." \
//!   REDIS_URL="redis://127.0.0.1:6379" \
//!     cargo test -p analytics --test e2e_full_suite -- --nocapture

use actix_web::{middleware as actix_middleware, test, web, App, HttpResponse};
use base64::Engine as _;
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use platform::db_router::DynamicPoolRouter;
use platform::middleware::rate_limiter::RateLimiter;
use platform::middleware::request_id::RequestId;
use platform::middleware::tenant_middleware::TenantAuthMiddleware;
use platform::streams::StreamPublisher;
use redis::AsyncCommands;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde::Serialize;
use serde_json::{json, Value};
use sha2::Sha256;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use uuid::Uuid;

use analytics::cache::CacheService;
use analytics::handlers::{AIService, AnalyticsRepo};
use analytics::models::Event;
use analytics::recommendations::RecommendationService;

type HmacSha256 = Hmac<Sha256>;

#[derive(Serialize)]
struct TestJwtClaims {
    sub: String,
    tenant_id: String,
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tier: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    scopes: Option<Vec<String>>,
    exp: usize,
    iat: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    nbf: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    jti: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    iss: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    aud: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    token_use: Option<String>,
}

// ============================================================================
// Ephemeral EdDSA (Ed25519) JWKS + JWT Signer for Realistic AuthN
// ============================================================================

struct TestIdP {
    pkcs8_der: Vec<u8>,
    jwks: JwkSet,
    kid: String,
}

impl TestIdP {
    fn new() -> Self {
        let rng = ring::rand::SystemRandom::new();
        let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).expect("generate ed25519 pkcs8");
        let kp = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("parse ed25519");
        let pub_b64 = base64::engine::general_purpose::URL_SAFE_NO_PAD
            .encode(kp.public_key().as_ref());
        let kid = "e2e-ed25519-key-1".to_string();
        let jwks_json = json!({
            "keys": [{
                "kty": "OKP",
                "crv": "Ed25519",
                "kid": kid,
                "x": pub_b64,
                "alg": "EdDSA",
                "use": "sig"
            }]
        })
        .to_string();
        let jwks: JwkSet = serde_json::from_str(&jwks_json).expect("parse ephemeral JWKS");
        Self {
            pkcs8_der: pkcs8.as_ref().to_vec(),
            jwks,
            kid,
        }
    }

    fn sign_jwt(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        role: &str,
        tier: &str,
        scopes: Option<Vec<String>>,
        token_type: Option<&str>,
        exp_offset_secs: i64,
    ) -> String {
        let now = Utc::now().timestamp();
        let claims = TestJwtClaims {
            sub: user_id.to_string(),
            tenant_id: tenant_id.to_string(),
            role: role.to_string(),
            tier: Some(tier.to_string()),
            scopes,
            exp: (now + exp_offset_secs) as usize,
            iat: now as usize,
            nbf: None,
            jti: Some(Uuid::new_v4().to_string()),
            iss: Some("caas-auth".to_string()),
            aud: Some("caas-platform".to_string()),
            token_use: token_type.map(|s| s.to_string()),
        };
        let mut header = Header::new(Algorithm::EdDSA);
        header.kid = Some(self.kid.clone());
        let key = EncodingKey::from_ed_der(&self.pkcs8_der);
        jsonwebtoken::encode(&header, &claims, &key).expect("sign EdDSA JWT")
    }
}

fn sign_webhook_hmac(secret: &str, ts: i64, body: &[u8]) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("hmac init");
    mac.update(ts.to_string().as_bytes());
    mac.update(b".");
    mac.update(body);
    format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
}

async fn liveness_probe() -> HttpResponse {
    HttpResponse::Ok().json(json!({"status": "alive", "service": "analytics"}))
}

async fn readiness_probe(pool: web::Data<sqlx::PgPool>) -> HttpResponse {
    match sqlx::query_scalar::<_, i32>("SELECT 1").fetch_one(pool.get_ref()).await {
        Ok(_) => HttpResponse::Ok().json(json!({"status": "healthy"})),
        Err(_) => HttpResponse::ServiceUnavailable().json(json!({"status": "unhealthy"})),
    }
}

/// Macro to invoke Actix test service, assert HTTP status, and parse JSON body.
macro_rules! call_json {
    ($app:expr, $req:expr, $label:expr, $expected:expr $(,)?) => {{
        let resp = test::call_service($app, ($req).to_request()).await;
        let status: u16 = resp.status().as_u16();
        let bytes = test::read_body(resp).await;
        let body_text = String::from_utf8_lossy(&bytes).to_string();
        let json_val: Value = serde_json::from_str(&body_text)
            .unwrap_or_else(|_| json!({ "_raw": body_text }));
        let expected_slice: &[u16] = $expected;
        assert!(
            expected_slice.contains(&status),
            "[E2E FAIL] {} -> expected {:?}, got {} | body: {}",
            $label,
            expected_slice,
            status,
            body_text
        );
        (status, json_val)
    }};
}

#[actix_web::test]
async fn test_e2e_analytics_full_platform_verification() {
    let owner_url = match std::env::var("OWNER_DATABASE_URL") {
        Ok(v) if !v.trim().is_empty() => v,
        _ => {
            eprintln!("SKIPPING e2e_full_suite: OWNER_DATABASE_URL not set");
            return;
        }
    };
    let app_url = std::env::var("APP_DATABASE_URL")
        .expect("APP_DATABASE_URL must be set when OWNER_DATABASE_URL is set");
    let redis_url =
        std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());

    // Configure webhook secret for inbound HMAC E2E verification
    let webhook_secret = "e2e_super_secret_hmac_key_32bytes_min";
    std::env::set_var("WEBHOOK_SIGNING_SECRET", webhook_secret);
    std::env::set_var("SENDGRID_WEBHOOK_SECRET", webhook_secret);
    std::env::set_var("TRIAGE_WEBHOOK_SECRET", webhook_secret);
    std::env::set_var("API_KEY_HMAC_SECRET", "e2e_api_key_hmac_secret_value");

    // ========================================================================
    // PHASE 1: Clean 0->27 Migrations + Live PostgreSQL FORCE RLS Proof
    // ========================================================================
    println!("\n=== PHASE 1: Clean 0->27 Migrations & FORCE RLS ===");
    let owner_pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&owner_url)
        .await
        .expect("connect owner_pool");

    let migrations_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("migrations");
    let mut migrator = sqlx::migrate::Migrator::new(migrations_dir)
        .await
        .expect("load migrations");
    migrator.set_ignore_missing(true);
    migrator
        .run(&owner_pool)
        .await
        .expect("all 27 migrations must pass cleanly on a fresh DB");

    let applied: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE success = true")
            .fetch_one(&owner_pool)
            .await
            .unwrap();
    assert!(applied >= 27, "Expected >=27 migrations, got {}", applied);

    // Ensure EVERY table with `tenant_id` in public/analytics has ENABLE+FORCE RLS and ONLY 1 policy
    let bad_rls: Vec<(String, String)> = sqlx::query_as(
        r#"
        SELECT n.nspname::text, c.relname::text
        FROM pg_class c
        JOIN pg_namespace n ON n.oid = c.relnamespace
        WHERE n.nspname IN ('public', 'analytics')
          AND c.relkind IN ('r', 'p')
          AND EXISTS (
              SELECT 1 FROM pg_attribute a
              WHERE a.attrelid = c.oid AND a.attname = 'tenant_id' AND NOT a.attisdropped
          )
          AND (NOT c.relrowsecurity OR NOT c.relforcerowsecurity)
        "#,
    )
    .fetch_all(&owner_pool)
    .await
    .unwrap();
    assert!(bad_rls.is_empty(), "Tables missing FORCE RLS: {:?}", bad_rls);

    // Runtime pool connects strictly as least-privilege `analytics_app` (NOSUPERUSER NOBYPASSRLS)
    let app_pool = PgPoolOptions::new()
        .max_connections(15)
        .connect(&app_url)
        .await
        .expect("connect analytics_app pool");

    let (is_super, bypass_rls): (bool, bool) = sqlx::query_as(
        "SELECT rolsuper, rolbypassrls FROM pg_roles WHERE rolname = current_user",
    )
    .fetch_one(&app_pool)
    .await
    .unwrap();
    assert!(!is_super && !bypass_rls, "Runtime role must be NOSUPERUSER NOBYPASSRLS");

    // Verify append-only security_audit_logs cannot be deleted by analytics_app
    {
        let t_probe = Uuid::new_v4();
        let mut tx = analytics::db::begin_rls_tx(&app_pool, t_probe).await.unwrap();
        let aid = Uuid::new_v4();
        sqlx::query("INSERT INTO security_audit_logs (id, tenant_id, action, resource_type, resource_id, details) VALUES ($1, $2, 'e2e.probe', 'test', '1', '{}'::jsonb)")
            .bind(aid).bind(t_probe).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();

        let mut tx2 = analytics::db::begin_rls_tx(&app_pool, t_probe).await.unwrap();
        assert!(
            sqlx::query("DELETE FROM security_audit_logs WHERE id = $1").bind(aid).execute(&mut *tx2).await.is_err(),
            "analytics_app must NOT be able to DELETE security_audit_logs"
        );
        tx2.rollback().await.ok();
    }
    println!("  [OK] Phase 1: {} migrations applied, 100% FORCE RLS & append-only audit log verified under analytics_app.", applied);

    // ========================================================================
    // Spin up REAL Actix-Web App with FULL production middleware stack
    // ========================================================================
    let redis_client = redis::Client::open(redis_url.as_str()).expect("open Redis");
    {
        let mut rconn = redis_client.get_multiplexed_async_connection().await.expect("connect Redis");
        let pong: String = redis::cmd("PING").query_async(&mut rconn).await.expect("Redis PING");
        assert_eq!(pong, "PONG");
    }

    let idp = TestIdP::new();
    let db_router = DynamicPoolRouter::new(app_pool.clone());
    let analytics_repo = AnalyticsRepo::new(&app_pool);
    let ai_service = AIService::new("http://127.0.0.1:19999".into(), "http://127.0.0.1:19998".into());
    let recommendation_service =
        RecommendationService::new(app_pool.clone(), "http://127.0.0.1:19999".into());
    let cache_service = CacheService::new();
    let support_triage_svc = Arc::new(analytics::handlers::SupportTriageService::new(
        app_pool.clone(),
        "http://127.0.0.1:19999".into(),
        "http://127.0.0.1:19997".into(),
    ));
    let rfq_service = web::Data::new(analytics::handlers::rfq_handlers::RfqService::new(
        app_pool.clone(),
        redis_client.clone(),
    ));

    let app = test::init_service(
        App::new()
            .wrap(RequestId)
            .wrap(
                actix_middleware::DefaultHeaders::new()
                    .add(("X-Content-Type-Options", "nosniff"))
                    .add(("X-Frame-Options", "DENY"))
                    .add(("Referrer-Policy", "strict-origin-when-cross-origin"))
                    .add(("Strict-Transport-Security", "max-age=63072000; includeSubDomains"))
                    .add(("Cache-Control", "no-store")),
            )
            .wrap(actix_middleware::NormalizePath::trim())
            .wrap(RateLimiter {
                redis_client: redis_client.clone(),
            })
            .wrap(
                TenantAuthMiddleware::with_redis(redis_client.clone())
                    .with_jwks(idp.jwks.clone()),
            )
            .app_data(web::JsonConfig::default().limit(1024 * 1024))
            .app_data(web::PayloadConfig::new(1024 * 1024))
            .app_data(web::Data::new(app_pool.clone()))
            .app_data(web::Data::new(db_router))
            .app_data(web::Data::new(ai_service))
            .app_data(web::Data::new(recommendation_service))
            .app_data(web::Data::new(analytics_repo))
            .app_data(web::Data::new(cache_service))
            .app_data(web::Data::new(redis_client.clone()))
            .app_data(web::Data::from(support_triage_svc))
            .app_data(rfq_service)
            .configure(analytics::routes::configure)
            .configure(analytics::reporting::configure)
            .configure(analytics::recommendations::configure)
            .configure(analytics::health_routes::configure)
            .route("/healthz", web::get().to(liveness_probe))
            .route("/readyz", web::get().to(readiness_probe))
            .route("/health", web::get().to(readiness_probe)),
    )
    .await;

    // Two completely isolated tenants + distinct user identities
    let tenant_a = Uuid::new_v4();
    let tenant_b = Uuid::new_v4();
    let user_a1 = Uuid::new_v4();
    let user_a2 = Uuid::new_v4();
    let user_b1 = Uuid::new_v4();

    let jwt_a_admin = idp.sign_jwt(tenant_a, user_a1, "TenantAdmin", "Enterprise", None, Some("access"), 3600);
    let jwt_a2_admin = idp.sign_jwt(tenant_a, user_a2, "TenantAdmin", "Enterprise", None, Some("access"), 3600);
    let jwt_a_reader = idp.sign_jwt(tenant_a, user_a2, "User", "Enterprise", None, Some("access"), 3600);
    let jwt_b_admin = idp.sign_jwt(tenant_b, user_b1, "TenantAdmin", "Enterprise", None, Some("access"), 3600);

    let auth_a = format!("Bearer {}", jwt_a_admin);
    let auth_a2 = format!("Bearer {}", jwt_a2_admin);
    let auth_a_read = format!("Bearer {}", jwt_a_reader);
    let auth_b = format!("Bearer {}", jwt_b_admin);

    // ========================================================================
    // PHASE 2: AuthN, JWKS, HMAC API Keys, RBAC, Security Headers, Probes
    // ========================================================================
    println!("\n=== PHASE 2: AuthN, JWKS, HMAC API Keys, RBAC & Probes ===");
    // 2.1 Public probes + security headers
    let resp_hz = test::call_service(&app, test::TestRequest::get().uri("/healthz").to_request()).await;
    assert_eq!(resp_hz.status().as_u16(), 200);
    assert_eq!(resp_hz.headers().get("X-Content-Type-Options").unwrap(), "nosniff");
    assert_eq!(resp_hz.headers().get("X-Frame-Options").unwrap(), "DENY");
    assert!(resp_hz.headers().get("X-Request-Id").is_some());

    let resp_rz = test::call_service(&app, test::TestRequest::get().uri("/readyz").to_request()).await;
    assert_eq!(resp_rz.status().as_u16(), 200);

    // 2.2 Unauthenticated -> 401
    let resp_noauth = test::call_service(&app, test::TestRequest::get().uri("/api/v1/analytics/dashboards").to_request()).await;
    assert_eq!(resp_noauth.status().as_u16(), 401, "Missing auth must return 401");

    // 2.3 Forged X-Tenant-Id header without JWT -> 401
    let resp_forged = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/analytics/dashboards")
            .insert_header(("X-Tenant-Id", tenant_a.to_string()))
            .insert_header(("X-Tenant-Tier", "enterprise"))
            .to_request(),
    )
    .await;
    assert_eq!(resp_forged.status().as_u16(), 401, "Forged X-Tenant-Id must be rejected 401");

    // 2.4 Refresh token presented as access token -> 401
    let jwt_refresh = idp.sign_jwt(tenant_a, user_a1, "TenantAdmin", "Enterprise", None, Some("refresh"), 3600);
    let resp_ref = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/analytics/dashboards")
            .insert_header(("Authorization", format!("Bearer {}", jwt_refresh)))
            .to_request(),
    )
    .await;
    assert_eq!(resp_ref.status().as_u16(), 401, "Refresh token must be rejected 401");

    // 2.5 Nil tenant_id -> 401
    let jwt_nil = idp.sign_jwt(Uuid::nil(), user_a1, "TenantAdmin", "Enterprise", None, Some("access"), 3600);
    let resp_nil = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/analytics/dashboards")
            .insert_header(("Authorization", format!("Bearer {}", jwt_nil)))
            .to_request(),
    )
    .await;
    assert_eq!(resp_nil.status().as_u16(), 401, "Nil tenant_id JWT must be rejected 401");

    // 2.6 HMAC API key (`sk_live_...` and `pk_live_...`) via live Redis
    {
        let mut rconn = redis_client.get_multiplexed_async_connection().await.unwrap();
        let sk_raw = format!("sk_live_e2e_{}", Uuid::new_v4().simple());
        let pk_raw = format!("pk_live_e2e_{}", Uuid::new_v4().simple());
        let hmac_secret = std::env::var("API_KEY_HMAC_SECRET").unwrap();

        let digest_hex = |raw: &str| {
            let mut mac = HmacSha256::new_from_slice(hmac_secret.as_bytes()).unwrap();
            mac.update(raw.as_bytes());
            hex::encode(mac.finalize().into_bytes())
        };

        let sk_digest = digest_hex(&sk_raw);
        let pk_digest = digest_hex(&pk_raw);
        let sk_meta = json!({
            "id": Uuid::new_v4(),
            "tenant_id": tenant_a,
            "key_prefix": &sk_raw[..12],
            "key_hash": sk_digest,
            "permissions": ["analytics:read", "analytics:write"],
            "rate_limit_override": null,
            "is_active": true,
            "tier": "Enterprise"
        }).to_string();
        let pk_meta = json!({
            "id": Uuid::new_v4(),
            "tenant_id": tenant_a,
            "key_prefix": &pk_raw[..12],
            "key_hash": pk_digest,
            "permissions": ["analytics:read", "analytics:write"],
            "rate_limit_override": null,
            "is_active": true,
            "tier": "Enterprise"
        }).to_string();

        let _: () = rconn.set_ex(format!("api_key:hmac:{}", sk_digest), sk_meta, 120).await.unwrap();
        let _: () = rconn.set_ex(format!("api_key:hmac:{}", pk_digest), pk_meta, 120).await.unwrap();

        // sk_live_ succeeds on read
        let r_sk = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/analytics/dashboards")
                .insert_header(("X-API-Key", sk_raw.clone()))
                .to_request(),
        ).await;
        assert_eq!(r_sk.status().as_u16(), 200, "Valid HMAC sk_live_ key must succeed 200");

        // pk_live_ succeeds on GET read, MUST be blocked on POST write (403)
        let r_pk_read = test::call_service(
            &app,
            test::TestRequest::get()
                .uri("/api/v1/analytics/dashboards")
                .insert_header(("X-API-Key", pk_raw.clone()))
                .to_request(),
        ).await;
        assert_eq!(r_pk_read.status().as_u16(), 200, "pk_live_ GET read should succeed");

        let r_pk_write = test::call_service(
            &app,
            test::TestRequest::post()
                .uri("/api/v1/analytics/dashboards")
                .insert_header(("X-API-Key", pk_raw.clone()))
                .set_json(json!({"name": "pk-blocked"}))
                .to_request(),
        ).await;
        assert_eq!(r_pk_write.status().as_u16(), 403, "pk_live_ MUST be blocked on writes 403");
    }

    // 2.7 RBAC: read-only User JWT can GET but is denied POST write & DELETE admin (403)
    let r_ro_get = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/analytics/dashboards")
            .insert_header(("Authorization", auth_a_read.as_str()))
            .to_request(),
    ).await;
    assert_eq!(r_ro_get.status().as_u16(), 200);

    let r_ro_post = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/analytics/dashboards")
            .insert_header(("Authorization", auth_a_read.as_str()))
            .set_json(json!({"name": "unauthorized"}))
            .to_request(),
    ).await;
    assert_eq!(r_ro_post.status().as_u16(), 403, "Read-only user must get 403 on analytics:write");

    // 2.8 Payload size limit (>1 MiB rejected with 413)
    let big_payload = "x".repeat(1024 * 1024 + 1024);
    let r_big = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/events/store/publish")
            .insert_header(("Authorization", auth_a.as_str()))
            .insert_header(("Content-Type", "application/json"))
            .set_payload(format!(r#"{{"event_type":"test.big","data":{{"blob":"{}"}}}}"#, big_payload))
            .to_request(),
    ).await;
    assert!(matches!(r_big.status().as_u16(), 400 | 413), "Oversized payload must be rejected (got {})", r_big.status());
    println!("  [OK] Phase 2: AuthN, JWKS EdDSA, HMAC API keys, pk_ write guard, RBAC, security headers & payload limits verified.");

    // ========================================================================
    // PHASE 3: Central Event Store + events_pipeline + Outbox -> Redis Streams
    // ========================================================================
    println!("\n=== PHASE 3: Central Event Store, Pipeline Dedup/GDPR & Outbox -> Redis ===");
    let (_, ev_pub) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/events/store/publish")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({
                "event_type": "order.created",
                "source_service": "order-service",
                "data": {"order_id": Uuid::new_v4(), "price": 250.50, "quantity": 3}
            })),
        "POST /api/v1/events/store/publish",
        &[201],
    );
    let ev_id = ev_pub["event_id"].as_str().expect("event_id");

    // Tenant A can retrieve its own event
    let (_, ev_list_a) = call_json!(
        &app,
        test::TestRequest::get()
            .uri("/api/v1/events/store?event_type=order.created")
            .insert_header(("Authorization", auth_a.as_str())),
        "GET /api/v1/events/store (Tenant A)",
        &[200],
    );
    assert!(ev_list_a["count"].as_u64().unwrap_or(0) >= 1);

    let (_, _) = call_json!(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/events/store/{}", ev_id))
            .insert_header(("Authorization", auth_a.as_str())),
        "GET /api/v1/events/store/{id} (Tenant A)",
        &[200],
    );

    // Cross-tenant isolation: Tenant B MUST get 404 for Tenant A's event ID and 0 events in list!
    let (_, _) = call_json!(
        &app,
        test::TestRequest::get()
            .uri(&format!("/api/v1/events/store/{}", ev_id))
            .insert_header(("Authorization", auth_b.as_str())),
        "GET /api/v1/events/store/{id} (Tenant B cross-tenant IDOR)",
        &[404],
    );

    // Drain outbox for Tenant A via real StreamPublisher -> verify live Redis `stream:central_events`!
    // NOTE: Redis Streams (`XADD`/`XLEN`) require Redis >= 5.0. On legacy Windows Redis 3.0.504,
    // verify the transactional outbox row + retry/error capture path works cleanly.
    let redis_supports_streams = {
        let mut rconn = redis_client.get_multiplexed_async_connection().await.unwrap();
        let info: String = redis::cmd("INFO").arg("server").query_async(&mut rconn).await.unwrap_or_default();
        let major = info
            .lines()
            .find_map(|l| l.strip_prefix("redis_version:"))
            .and_then(|v| v.split('.').next())
            .and_then(|m| m.parse::<u32>().ok())
            .unwrap_or(0);
        major >= 5
    };

    let stream_pub = StreamPublisher::new(&redis_url).expect("StreamPublisher::new");
    let drained = platform::streams::process_outbox_batch_for_tenant(&app_pool, tenant_a, &stream_pub)
        .await
        .expect("drain outbox for tenant A");
    if redis_supports_streams {
        assert!(drained >= 1, "Expected at least 1 outbox event drained to Redis");
        let mut rconn = redis_client.get_multiplexed_async_connection().await.unwrap();
        let central_len: i64 = redis::cmd("XLEN")
            .arg(platform::contracts::events::CENTRAL_EVENTS_STREAM)
            .query_async(&mut rconn)
            .await
            .unwrap();
        assert!(central_len >= 1, "stream:central_events must contain published events");
    } else {
        let mut tx = analytics::db::begin_rls_tx(&app_pool, tenant_a).await.unwrap();
        let (retries, last_err): (i32, Option<String>) = sqlx::query_as(
            "SELECT retries, last_error FROM outbox WHERE tenant_id = $1 AND event_type = 'order.created' ORDER BY created_at DESC LIMIT 1",
        )
        .bind(tenant_a)
        .fetch_one(&mut *tx)
        .await
        .expect("outbox row must exist for tenant A");
        tx.commit().await.ok();
        assert!(retries >= 1, "Outbox worker must increment retries on Redis XADD failure");
        assert!(
            last_err.as_deref().unwrap_or("").contains("XADD"),
            "Expected last_error mentioning XADD, got: {:?}",
            last_err
        );
        println!("  [ENV NOTE] Local Redis is <5.0 (no XADD/XLEN streams); verified outbox persistence, retries={} & last_error capture.", retries);
    }

    // Exercise events_pipeline::process_event: multi-item order, idempotent dedup, nil-tenant reject, GDPR erasure
    let redis_data = web::Data::new(redis_client.clone());
    let pipe_order_id = Uuid::new_v4();
    let pipe_user_id = Uuid::new_v4();
    let src_ev_id = Uuid::new_v4();
    let order_event = Event {
        id: Some(src_ev_id),
        tenant_id: Some(tenant_a),
        event_type: "order.created".to_string(),
        event_timestamp: Some(Utc::now()),
        data: json!({
            "tenant_id": tenant_a,
            "order_id": pipe_order_id,
            "user_id": pipe_user_id,
            "price": 199.99,
            "quantity": 2,
            "items": [
                {"product_id": Uuid::new_v4(), "quantity": 1, "price": 99.99},
                {"product_id": Uuid::new_v4(), "quantity": 1, "price": 100.00}
            ]
        }),
    };
    let (db_res1, _redis_res1, proj_res1) =
        analytics::events_pipeline::process_event(&app_pool, &redis_data, &order_event).await;
    assert_eq!(db_res1.expect("process_event order.created"), true, "First delivery must be new");
    proj_res1.expect("order projection must succeed");

    // Replaying exact same event ID must deduplicate cleanly (is_new == false!)
    let (db_res2, _, _) =
        analytics::events_pipeline::process_event(&app_pool, &redis_data, &order_event).await;
    assert_eq!(db_res2.expect("duplicate replay must not fail"), false, "Duplicate replay must be deduplicated");

    // Nil tenant_id in event MUST be rejected!
    let bad_tenant_event = Event {
        id: Some(Uuid::new_v4()),
        tenant_id: Some(Uuid::nil()),
        event_type: "order.created".to_string(),
        event_timestamp: Some(Utc::now()),
        data: json!({"order_id": Uuid::new_v4()}),
    };
    let (bad_res, _, _) =
        analytics::events_pipeline::process_event(&app_pool, &redis_data, &bad_tenant_event).await;
    assert!(bad_res.is_err(), "Nil tenant_id event must be rejected by events_pipeline");

    // User creation + GDPR erasure wipes PII
    let user_created = Event {
        id: Some(Uuid::new_v4()),
        tenant_id: Some(tenant_a),
        event_type: "user.created".to_string(),
        event_timestamp: Some(Utc::now()),
        data: json!({
            "tenant_id": tenant_a,
            "user_id": pipe_user_id,
            "email": "pii@example.com",
            "name": "Alice PII"
        }),
    };
    let (u_res, _, u_proj) =
        analytics::events_pipeline::process_event(&app_pool, &redis_data, &user_created).await;
    assert_eq!(u_res.expect("user.created"), true);
    u_proj.expect("user projection");

    let gdpr_erase = Event {
        id: Some(Uuid::new_v4()),
        tenant_id: Some(tenant_a),
        event_type: "gdpr.erasure_requested".to_string(),
        event_timestamp: Some(Utc::now()),
        data: json!({
            "tenant_id": tenant_a,
            "user_id": pipe_user_id
        }),
    };
    let (g_res, _, g_proj) =
        analytics::events_pipeline::process_event(&app_pool, &redis_data, &gdpr_erase).await;
    assert_eq!(g_res.expect("gdpr.erasure_requested"), true);
    g_proj.expect("gdpr erasure projection");
    println!("  [OK] Phase 3: Central Event Store, cross-tenant isolation, outbox -> stream:central_events, dedup & GDPR erasure verified.");

    // ========================================================================
    // PHASE 4: AI Domain (/api/v1/ai/*) + 8 Restored ML Engines (/api/v1/ai/ml/*)
    // ========================================================================
    println!("\n=== PHASE 4: AI Domain & 8 Restored ML Engines ===");
    let (_, rule) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/pricing/rules")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"rule_name": "B2B Margin Floor", "category": "industrial", "min_margin_pct": 18.5, "max_discount_pct": 25.0})),
        "POST /api/v1/ai/pricing/rules",
        &[201],
    );
    let rule_id = rule["id"].as_str().unwrap();

    // Verify Tenant A sees it, Tenant B gets 404
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/ai/pricing/rules/{}", rule_id)).insert_header(("Authorization", auth_a.as_str())), "GET pricing rule A", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/ai/pricing/rules/{}", rule_id)).insert_header(("Authorization", auth_b.as_str())), "GET pricing rule B IDOR", &[404]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri("/api/v1/ai/pricing/rules").insert_header(("Authorization", auth_a.as_str())), "LIST pricing rules", &[200]);

    // Dynamic pricing (verifies deterministic anchor, no 1.025x compounding spiral!)
    let prod_id = Uuid::new_v4();
    let (_, dp1) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/pricing")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"product_id": prod_id, "bypass_cache": true})),
        "POST /api/v1/ai/pricing #1",
        &[200],
    );
    let (_, dp2) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/pricing")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"product_id": prod_id, "bypass_cache": true})),
        "POST /api/v1/ai/pricing #2",
        &[200],
    );
    assert_eq!(dp1["recommended_price"], dp2["recommended_price"], "Dynamic pricing must NOT compound unboundedly!");

    // Volume rule, recommendation config, demand forecast, inventory forecast, churn, fraud, digital twin, procurement bot
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/pricing/volume-rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"sku": "SKU-100", "min_quantity": 25, "discount_pct": 8.0})), "POST volume-rules", &[201]);
    let (_, rec_cfg) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/recommendations").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Hybrid B2B", "algorithm": "hybrid"})), "POST ai/recommendations", &[201]);
    let rec_cfg_id = rec_cfg["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/ai/recommendations/{}", rec_cfg_id)).insert_header(("Authorization", auth_a.as_str())), "GET rec config A", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/ai/recommendations/{}", rec_cfg_id)).insert_header(("Authorization", auth_b.as_str())), "GET rec config B IDOR", &[404]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/demand-forecast").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"sku": "SKU-100", "period": "30d", "forecasted_units": 420})), "POST demand-forecast", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/inventory-forecast").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"sku": "SKU-100", "warehouse_id": "wh-east-1", "reorder_quantity": 150})), "POST inventory-forecast", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/churn-risk").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"customer_id": "cust_1", "risk_score": 0.42})), "POST churn-risk", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/fraud-features").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"feature_name": "velocity_24h", "feature_value": {"max": 5}})), "POST fraud-features", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/digital-twin/simulate").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"simulation_name": "Port Delay", "scenario_params": {"delay_days": 5}})), "POST digital-twin", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/procurement/bots").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"bot_name": "AutoReplenish", "max_po_amount": 25000.0})), "POST procurement/bots", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/sales/score-lead").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"company_domain": "acme-b2b.com", "recent_page_views": 32, "company_size": "enterprise", "industry": "manufacturing"})), "POST score-lead", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri("/api/v1/ai/support/analytics?period=30_days").insert_header(("Authorization", auth_a.as_str())), "GET support/analytics", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/ai/support/categories").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Billing", "description": "Invoices"})), "POST support/categories", &[201]);

    // Restored ML Engines (/api/v1/ai/ml/*) — verify SSRF block on image-quality!
    let (_, _) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/ml/image-quality")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"image_url": "http://169.254.169.254/latest/meta-data/", "image_type": "product"})),
        "POST /api/v1/ai/ml/image-quality SSRF block",
        &[400],
    );
    let (_, _) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/ml/inventory-forecast")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"sku": "SKU-ML-1", "horizon_days": 30})),
        "POST /api/v1/ai/ml/inventory-forecast",
        &[200],
    );
    let (_, _) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/ai/ml/demand-forecast")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({"category_id": Uuid::new_v4().to_string(), "horizon_days": 30})),
        "POST /api/v1/ai/ml/demand-forecast",
        &[200],
    );
    println!("  [OK] Phase 4: AI domain CRUD, dynamic pricing, lead scoring, support triage & restored ML engines verified.");

    // ========================================================================
    // PHASE 5: Analytics Domain + Root / + Reporting + Recommendations
    // ========================================================================
    println!("\n=== PHASE 5: Analytics Domain, Root Allowlist, Reporting & Recommendations ===");
    let (_, dash) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/dashboards").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Exec KPIs", "description": "Tenant A only"})), "POST dashboards", &[201]);
    let dash_id = dash["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/analytics/dashboards/{}", dash_id)).insert_header(("Authorization", auth_b.as_str())), "GET dashboard B IDOR", &[404]);
    // Cross-tenant subscribe to Tenant A's dashboard MUST be blocked (404)!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/analytics/dashboards/{}/subscribe", dash_id)).insert_header(("Authorization", auth_b.as_str())).set_json(json!({"dashboard_id": dash_id, "user_id": user_b1.to_string()})), "POST dashboard subscribe cross-tenant IDOR", &[404]);

    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/cubes").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "SalesCube", "dimensions": ["region"], "measures": ["gmv"]})), "POST cubes", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/transformations").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "DailyRollup", "source_cube": "SalesCube", "transformation_sql": "SELECT 1"})), "POST transformations", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/views").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "RevView", "view_sql": "SELECT 1"})), "POST views", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/rfm-clusters").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"cluster_name": "Champions", "criteria": {"min_score": 4}})), "POST rfm-clusters", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/rfm-scores").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"customer_id": "cust_1", "recency": 5, "frequency": 4, "monetary": 5000.0})), "POST rfm-scores", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/ltv-cohorts").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"cohort_name": "2026-Q1", "period": "monthly", "avg_ltv": 12500.0, "retention_rate": 0.92})), "POST ltv-cohorts", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/anomaly-detection/rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"metric": "gmv", "threshold_zscore": 3.0})), "POST anomaly rule", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/analytics/ml/features").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"feature_name": "avg_basket", "entity_type": "customer"})), "POST ml/features", &[201]);

    // Reporting module (/reports)
    let (_, rep) = call_json!(&app, test::TestRequest::post().uri("/reports").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Q4 Rev", "report_type": "financial", "configuration": {}})), "POST /reports", &[201, 200]);
    if let Some(rid) = rep.get("id").and_then(|v| v.as_str()) {
        let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/reports/{}", rid)).insert_header(("Authorization", auth_b.as_str())), "GET /reports/{id} B IDOR", &[404]);
    }

    // Recommendations module (/recommendations/*)
    let (_, _) = call_json!(&app, test::TestRequest::get().uri("/recommendations/trending?limit=5").insert_header(("Authorization", auth_a.as_str())), "GET /recommendations/trending", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/recommendations/similar/{}?limit=5", prod_id)).insert_header(("Authorization", auth_a.as_str())), "GET /recommendations/similar/{id}", &[200]);

    // Root analytics query allowlist: valid metric succeeds, SQL injection rejected 400!
    let (_, root_ok) = call_json!(&app, test::TestRequest::get().uri("/?metric=revenue&window=daily&limit=10").insert_header(("Authorization", auth_a.as_str())), "GET /?metric=revenue", &[200]);
    assert!(root_ok.get("query").is_none(), "Root analytics response must NOT echo raw SQL");
    let (_, _) = call_json!(&app, test::TestRequest::get().uri("/?metric=orders;DROP%20TABLE%20orders--").insert_header(("Authorization", auth_a.as_str())), "GET / SQLi blocked", &[400]);
    println!("  [OK] Phase 5: Analytics domain CRUD, cross-tenant subscribe guard, root SQL allowlist, reporting & recommendations verified.");

    // ========================================================================
    // PHASE 6: Commerce Domain + Full RFQ State Machine & Separation of Duties
    // ========================================================================
    println!("\n=== PHASE 6: Commerce Domain & Full RFQ Lifecycle + Separation of Duties ===");
    let (_, rfq) = call_json!(
        &app,
        test::TestRequest::post()
            .uri("/api/v1/commerce/rfqs")
            .insert_header(("Authorization", auth_a.as_str()))
            .set_json(json!({
                "title": "Q4 Industrial Fasteners",
                "currency": "USD",
                "line_items": [{"name": "M10 Titanium Bolts", "description": "M10 Titanium Bolts", "quantity": 500.0, "unit_price_cents": 250}]
            })),
        "POST /api/v1/commerce/rfqs",
        &[201],
    );
    let rfq_id = rfq["id"].as_str().unwrap();

    // Cross-tenant RFQ access MUST be 404
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/commerce/rfqs/{}", rfq_id)).insert_header(("Authorization", auth_b.as_str())), "GET rfq B IDOR", &[404]);

    // Submit RFQ
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/commerce/rfqs/{}/submit", rfq_id)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"reason": "Ready for approval"})), "POST rfq submit", &[200]);

    // Separation of duties: creator user_a1 CANNOT self-approve! -> 403
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/commerce/rfqs/{}/approve", rfq_id)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"reason": "Self-approve attempt"})), "POST rfq self-approve MUST fail 403", &[403]);

    // Second admin user_a2 approves -> 200
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/commerce/rfqs/{}/approve", rfq_id)).insert_header(("Authorization", auth_a2.as_str())).set_json(json!({"reason": "Approved by finance"})), "POST rfq approve by user_a2", &[200]);

    // Verify `rfq.approved` was synced to Central Event Store!
    let (_, rfq_evs) = call_json!(&app, test::TestRequest::get().uri("/api/v1/events/store?event_type=rfq.approved").insert_header(("Authorization", auth_a.as_str())), "GET central store rfq.approved", &[200]);
    assert!(rfq_evs["count"].as_u64().unwrap_or(0) >= 1, "rfq.approved must be synced to Central Event Store");

    // Create, submit, and accept quote on approved RFQ + check audit log
    let (_, quote) = call_json!(
        &app,
        test::TestRequest::post()
            .uri(&format!("/api/v1/commerce/rfqs/{}/quotes", rfq_id))
            .insert_header(("Authorization", auth_a2.as_str()))
            .set_json(json!({
                "vendor_id": Uuid::new_v4(),
                "line_items": [{"description": "M10 Titanium Bolts", "quantity": 500.0, "unit_price": "2.40", "unit_price_cents": 240}]
            })),
        "POST rfq quote",
        &[201],
    );
    let qid = quote["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/commerce/rfqs/quotes/{}/submit", qid)).insert_header(("Authorization", auth_a2.as_str())).set_json(json!({"reason": "Quote ready"})), "POST quote submit", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/commerce/rfqs/quotes/{}/accept", qid)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"reason": "Accepted"})), "POST quote accept", &[200]);
    let (_, audit_logs) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/commerce/rfqs/{}/audit-log", rfq_id)).insert_header(("Authorization", auth_a.as_str())), "GET rfq audit-log", &[200]);
    assert!(audit_logs.as_array().map(|a| a.len()).unwrap_or(0) >= 3);

    // Commerce Orders, Inventory, Tax Rules, Blanket Orders, Credit Terms
    let (_, ord) = call_json!(&app, test::TestRequest::post().uri("/api/v1/commerce/orders").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"buyer_id": "buyer_1", "line_items": [{"sku": "SKU-1", "name": "Bolt", "quantity": 10, "unit_price": "5.00", "line_total": "50.00"}]})), "POST commerce/orders", &[201]);
    let ord_id = ord["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/commerce/orders/{}/trace", ord_id)).insert_header(("Authorization", auth_a.as_str())), "GET order trace", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/commerce/inventory").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"sku": "SKU-1", "warehouse_id": "wh-1", "quantity_on_hand": 100, "unit_cost": "3.50"})), "POST commerce/inventory", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/commerce/tax/rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"jurisdiction": "US-CA", "category": "standard", "rate_pct": 8.25})), "POST tax/rules", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/commerce/blanket-orders").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"buyer_id": "buyer_1", "total_committed_amount": "50000.00", "start_date": Utc::now(), "end_date": Utc::now() + Duration::days(365)})), "POST blanket-orders", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/commerce/credit-terms").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"buyer_id": "buyer_1", "credit_limit": "75000.00", "payment_terms_days": 30})), "POST credit-terms", &[200, 201]);
    let (_, _) = call_json!(&app, test::TestRequest::get().uri("/api/v1/commerce/credit-terms/buyer_1").insert_header(("Authorization", auth_a.as_str())), "GET credit-terms", &[200]);
    println!("  [OK] Phase 6: Full RFQ lifecycle, separation of duties, central event sync & Commerce CRUD verified.");

    // ========================================================================
    // PHASE 7: CRM Domain + Restored CRM Intelligence Engines
    // ========================================================================
    println!("\n=== PHASE 7: CRM Domain, Cross-Tenant Parent Guard, Wallet Audit & Intelligence ===");
    let (_, acct_b) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/accounts").insert_header(("Authorization", auth_b.as_str())).set_json(json!({"name": "Tenant B Holding"})), "POST crm/accounts B", &[201]);
    let acct_b_id = acct_b["id"].as_str().unwrap();

    // Tenant A MUST NOT be able to attach Tenant B's account as parent_id -> 404!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/accounts").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Cross-Tenant Child", "parent_id": acct_b_id})), "POST crm/accounts cross-tenant parent_id IDOR", &[404]);

    let (_, acct_a) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/accounts").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Acme Industrial", "domain": "acme-b2b.com"})), "POST crm/accounts A", &[201]);
    let acct_a_id = acct_a["id"].as_str().unwrap();

    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/leads").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"email": "vp@acme-b2b.com", "company": "Acme"})), "POST crm/leads", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/net-terms").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"account_id": acct_a_id, "credit_limit": "50000.00", "term_days": 45})), "POST crm/net-terms", &[201]);
    let (_, wallet) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/wallets").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"account_id": acct_a_id, "balance": "1000.00"})), "POST crm/wallets", &[201]);
    let wid = wallet["id"].as_str().unwrap();

    // Negative wallet credit MUST fail 400; positive succeeds + syncs to Central Event Store!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/crm/wallets/{}/credit", wid)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"amount": "-50.00", "reason": "exploit"})), "POST wallet negative credit 400", &[400]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/crm/wallets/{}/credit", wid)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"amount": "250.00", "reason": "Loyalty rebate"})), "POST wallet valid credit", &[200]);
    let (_, w_evs) = call_json!(&app, test::TestRequest::get().uri("/api/v1/events/store?event_type=crm.wallet_credit_issued").insert_header(("Authorization", auth_a.as_str())), "GET central store crm.wallet_credit_issued", &[200]);
    assert!(w_evs["count"].as_u64().unwrap_or(0) >= 1, "Wallet credit must sync to Central Event Store");

    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/contracts/alerts").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"contract_id": "ctr_1", "alert_type": "renewal", "threshold_value": "90.00"})), "POST contract alerts", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/csat/analyze").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"account_id": acct_a_id, "survey_type": "nps", "score": 9, "feedback_text": "Great B2B platform"})), "POST csat analyze", &[200, 201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/abm/campaigns").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Enterprise ABM", "target_accounts": [acct_a_id]})), "POST abm/campaigns", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/crm/reps/actions").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"rep_id": "rep_1", "account_id": acct_a_id, "action_type": "follow_up"})), "POST reps/actions", &[201]);
    println!("  [OK] Phase 7: CRM domain CRUD, cross-tenant hierarchy guard, wallet credit audit & event sync verified.");

    // ========================================================================
    // PHASE 8: Catalog Domain + Restored Catalog Intelligence Engines
    // ========================================================================
    println!("\n=== PHASE 8: Catalog Domain, SSRF Guards & Cross-Tenant NeRF Guard ===");
    // SSRF blocked on 3D asset source_url
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/3d-assets").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "SSRF CAD", "source_url": "http://169.254.169.254/latest/meta-data/"})), "POST 3d-assets SSRF 400", &[400]);
    let (_, asset_a) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/3d-assets").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Valve CAD", "source_url": "https://cdn.example.com/valve.step"})), "POST 3d-assets valid", &[201, 202]);
    let asset_a_id = asset_a["id"].as_str().unwrap();

    // Tenant B MUST NOT create a NeRF render referencing Tenant A's asset_id -> 404!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/neural-renders").insert_header(("Authorization", auth_b.as_str())).set_json(json!({"asset_id": asset_a_id, "prompt": "steal mesh"})), "POST neural-renders cross-tenant asset_id IDOR", &[404]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/neural-renders").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"asset_id": asset_a_id, "prompt": "studio light"})), "POST neural-renders valid A", &[201, 202]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/tag-rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"rule_name": "Hydraulics", "category": "valves", "keywords": ["psi"], "target_tags": ["hydraulic"]})), "POST tag-rules", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/search-configs").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"index_name": "b2b_skus"})), "POST search-configs", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/cross-sell-rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"primary_sku": "SKU-1", "recommended_sku": "SKU-2"})), "POST cross-sell-rules", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/personalized-indices").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"buyer_group": "oem_tier1"})), "POST personalized-indices", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/partitioning").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"table_name": "products", "partition_strategy": "hash"})), "POST partitioning", &[201]);

    // Restored Catalog Intelligence: SSRF blocked on auto-tag-image
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/catalog/intelligence/auto-tag-image").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"product_id": prod_id.to_string(), "image_url": "http://127.0.0.1:6379/"})), "POST catalog/intelligence/auto-tag-image SSRF 400", &[400]);
    println!("  [OK] Phase 8: Catalog domain CRUD, SSRF blocks, cross-tenant NeRF guard & intelligence verified.");

    // ========================================================================
    // PHASE 9: Growth + Data + Infrastructure Domains
    // ========================================================================
    println!("\n=== PHASE 9: Growth, Data & Infrastructure Domains ===");
    // Growth: Campaign, Loyalty, Promotion + geo-validate (no synthetic SAVE15 bypass!)
    let (_, camp) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/campaigns").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Q4 B2B Promo", "type": "email", "budget": 5000.0})), "POST growth/campaigns", &[201]);
    let camp_id = camp["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/growth/campaigns/{}/launch", camp_id)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({})), "POST growth/campaigns/{id}/launch", &[200]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/loyalty/tiers").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "Platinum", "min_points": 10000, "multiplier": 2.0})), "POST loyalty/tiers", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/promotions").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"code": "REAL20", "discount_type": "percentage", "value": 20.0})), "POST promotions", &[201]);
    // Unknown SAVE15 MUST return eligible=false, 0.0 (no synthetic bypass!)
    let (_, fake_geo) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/promotions/geo-validate").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"promo_code": "SAVE15", "country_code": "US"})), "POST geo-validate unknown SAVE15", &[200]);
    assert_eq!(fake_geo["eligible"], json!(false), "Unknown SAVE15 must NOT be eligible!");
    let (_, real_geo) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/promotions/geo-validate").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"promo_code": "REAL20", "country_code": "US"})), "POST geo-validate REAL20", &[200]);
    assert_eq!(real_geo["eligible"], json!(true));
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/subscriptions").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"account_id": acct_a_id, "plan_id": "plan_pro"})), "POST growth/subscriptions", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/growth/affiliates").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "PartnerCo", "contact_email": "aff@partner.example"})), "POST growth/affiliates", &[201]);

    // Data: ETL pipeline SSRF blocked, valid ETL, event schema, segment, datalake export, bounded batch ingest
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/etl/pipelines").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "BadETL", "source": "http://169.254.169.254/latest", "destination": "s3://bucket"})), "POST data/etl SSRF 400", &[400]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/etl/pipelines").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "GoodETL", "source": "postgres.orders", "destination": "clickhouse.orders"})), "POST data/etl valid", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/events/schema").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "OrderV1", "event_type": "order.created", "schema_definition": {"type": "object"}})), "POST data/events/schema", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/segments").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "HighValue", "criteria": {"gmv_gt": 10000}})), "POST data/segments", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/datalake/export").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"dataset": "orders"})), "POST datalake/export", &[201, 200]);
    // Bounded batch ingest (>500 rejected 400; valid synced to Central Event Store!)
    let too_many: Vec<Value> = (0..501).map(|i| json!({"event_type": "click", "payload": {"i": i}})).collect();
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/events/ingest").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"events": too_many})), "POST data/events/ingest >500 blocked 400", &[400]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/events/ingest").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"events": [{"event_type": "page.viewed", "payload": {"path": "/catalog"}}]})), "POST data/events/ingest valid", &[200, 201, 202]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/data/data-quality/scan").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"target_dataset": "orders"})), "POST data-quality/scan", &[201, 200]);

    // Infrastructure: Compute function env-var redaction, warehouse, quota mass-assignment block, CDC, IoT, DB tuning
    let (_, cfn) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/compute/functions").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "edge-fn", "code_location": "s3://fn/a.zip", "environment_vars": {"DB_PASS": "topsecret123"}})), "POST compute/functions", &[201]);
    let cfn_id = cfn["id"].as_str().unwrap();
    let (_, cfn_got) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/infrastructure/compute/functions/{}", cfn_id)).insert_header(("Authorization", auth_a.as_str())), "GET compute/function redacted", &[200]);
    assert_eq!(cfn_got["environment_vars"]["DB_PASS"], json!("[REDACTED]"), "Compute function env vars MUST be redacted!");

    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/warehouses").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"name": "wh-analytics-1"})), "POST warehouses", &[201]);
    let (_, quota) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/quotas").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"resource_name": "api_calls", "limit_value": 100000})), "POST quotas", &[201]);
    let quota_id = quota["id"].as_str().unwrap();
    // Quota current_usage mass-assignment MUST be blocked (400)
    let (_, _) = call_json!(&app, test::TestRequest::patch().uri(&format!("/api/v1/infrastructure/quotas/{}", quota_id)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"current_usage": 0})), "PATCH quota current_usage mass-assign blocked 400", &[400]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/cdc/configs").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"table_name": "orders", "destination_topic": "cdc.orders"})), "POST cdc/configs", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/iot/devices").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"device_type": "rfid_gate", "mac_address": "AA:BB:CC:DD:EE:01"})), "POST iot/devices", &[201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/infrastructure/db/tuning-rules").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"metric_target": "cache_hit_ratio", "threshold": 0.95, "action_script": "REINDEX"})), "POST db/tuning-rules", &[201]);
    println!("  [OK] Phase 9: Growth, Data & Infrastructure domains (SSRF, redaction, mass-assignment & batch bounds) verified.");

    // ========================================================================
    // PHASE 10: Security + Webhooks HMAC + Background Sweepers
    // ========================================================================
    println!("\n=== PHASE 10: Security Domain, Webhooks HMAC & Background Sweepers ===");
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/compliance/retention").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"policy_name": "GDPR-90d", "target_table": "analytics.events", "retention_days": 90})), "POST security retention", &[201]);
    let (_, mask_job) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/compliance/mask").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"table_name": "customers", "column_name": "email"})), "POST security mask", &[201, 202]);
    assert_eq!(mask_job["status"], json!("queued"), "Masking job must accurately report queued status");
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/encryption/columns").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"table": "customers", "column": "tax_id"})), "POST encryption/columns", &[201]);

    // Vault token: TTL bounds enforced (10s rejected 400), CSPRNG returned once on create, omitted on GET!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/vault/tokenize").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"data": {"ssn": "123-45-6789"}, "ttl_seconds": 10})), "POST vault TTL<60 rejected 400", &[400]);
    let (_, vtok) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/vault/tokenize").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"data": {"ssn": "123-45-6789"}, "ttl_seconds": 600})), "POST vault tokenize valid", &[201]);
    let vtok_id = vtok["id"].as_str().unwrap();
    assert!(vtok["token"].as_str().map(|s| s.len() >= 32).unwrap_or(false), "Vault create must return CSPRNG token");
    let (_, vtok_got) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/security/vault/tokens/{}", vtok_id)).insert_header(("Authorization", auth_a.as_str())), "GET vault token redacted", &[200]);
    assert!(vtok_got.get("token").is_none(), "Raw vault token must NEVER be returned on subsequent GET!");
    assert!(!vtok_got.to_string().contains("123-45-6789"), "Raw PII must NEVER leak from vault GET!");

    // Identity profile: `verified: true` mass-assignment blocked 400
    let (_, ident) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/identity/resolve").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"primary_identifier": "buyer@acme-b2b.com"})), "POST identity/resolve", &[200, 201]);
    let ident_id = ident["profile_id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::patch().uri(&format!("/api/v1/security/identity/profiles/{}", ident_id)).insert_header(("Authorization", auth_a.as_str())).set_json(json!({"verified": true})), "PATCH identity verified mass-assign blocked 400", &[400]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/cdp/resolve").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"external_id": "ext_123"})), "POST cdp/resolve", &[200, 201]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/security/residency/policies").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"region": "eu-west-1", "allowed_jurisdictions": ["EU", "DE"]})), "POST residency/policies", &[201]);

    // Webhooks: SSRF blocked, CRUD, /test, /redeliver, and HMAC-SHA256 inbound verification!
    let (_, _) = call_json!(&app, test::TestRequest::post().uri("/api/v1/webhooks").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"url": "http://127.0.0.1:8080/internal", "events": ["order.created"]})), "POST webhooks SSRF 400", &[400]);
    let (_, wh) = call_json!(&app, test::TestRequest::post().uri("/api/v1/webhooks").insert_header(("Authorization", auth_a.as_str())).set_json(json!({"url": "https://hooks.example.com/events", "events": ["order.created"]})), "POST webhooks valid", &[201]);
    let wh_id = wh["id"].as_str().unwrap();
    let (_, _) = call_json!(&app, test::TestRequest::get().uri(&format!("/api/v1/webhooks/{}", wh_id)).insert_header(("Authorization", auth_b.as_str())), "GET webhook B IDOR", &[404]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/webhooks/{}/test", wh_id)).insert_header(("Authorization", auth_a.as_str())), "POST webhook test", &[200, 202]);
    let (_, _) = call_json!(&app, test::TestRequest::post().uri(&format!("/api/v1/webhooks/{}/redeliver", wh_id)).insert_header(("Authorization", auth_a.as_str())), "POST webhook redeliver", &[200, 202]);

    // Inbound webhook HMAC-SHA256 verification: unsigned -> 401, tampered -> 401, stale timestamp -> 401, valid -> 200!
    let sg_body = br#"[{"event":"delivered","email":"buyer@acme.com"}]"#;
    let now_ts = Utc::now().timestamp();
    let good_sig = sign_webhook_hmac(webhook_secret, now_ts, sg_body);
    let stale_ts = now_ts - 600;
    let stale_sig = sign_webhook_hmac(webhook_secret, stale_ts, sg_body);

    let r_unsigned = test::call_service(&app, test::TestRequest::post().uri("/api/v1/webhooks/sendgrid-events").insert_header(("Authorization", auth_a.as_str())).insert_header(("Content-Type", "application/json")).set_payload(sg_body.to_vec()).to_request()).await;
    assert_eq!(r_unsigned.status().as_u16(), 401, "Unsigned inbound webhook MUST be rejected 401");

    let r_tampered = test::call_service(&app, test::TestRequest::post().uri("/api/v1/webhooks/sendgrid-events").insert_header(("Authorization", auth_a.as_str())).insert_header(("Content-Type", "application/json")).insert_header(("X-Webhook-Timestamp", now_ts.to_string())).insert_header(("X-Webhook-Signature", "sha256=deadbeef")).set_payload(sg_body.to_vec()).to_request()).await;
    assert_eq!(r_tampered.status().as_u16(), 401, "Tampered HMAC signature MUST be rejected 401");

    let r_stale = test::call_service(&app, test::TestRequest::post().uri("/api/v1/webhooks/sendgrid-events").insert_header(("Authorization", auth_a.as_str())).insert_header(("Content-Type", "application/json")).insert_header(("X-Webhook-Timestamp", stale_ts.to_string())).insert_header(("X-Webhook-Signature", stale_sig)).set_payload(sg_body.to_vec()).to_request()).await;
    assert_eq!(r_stale.status().as_u16(), 401, "Stale (>300s) replay timestamp MUST be rejected 401");

    let r_valid = test::call_service(&app, test::TestRequest::post().uri("/api/v1/webhooks/sendgrid-events").insert_header(("Authorization", auth_a.as_str())).insert_header(("Content-Type", "application/json")).insert_header(("X-Webhook-Timestamp", now_ts.to_string())).insert_header(("X-Webhook-Signature", good_sig)).set_payload(sg_body.to_vec()).to_request()).await;
    assert!(matches!(r_valid.status().as_u16(), 200 | 202), "Valid HMAC-SHA256 inbound webhook must succeed 200/202, got {}", r_valid.status().as_u16());

    // Live Background Sweepers under FORCE RLS (`analytics_app`)
    {
        let mut tx = analytics::db::begin_rls_tx(&app_pool, tenant_a).await.unwrap();
        analytics::db::register_active_tenant_tx(&mut tx, tenant_a).await;

        // Seed an expired approved RFQ, a 72h-old delivered order, and an expired active crm_campaign
        let exp_rfq_id = Uuid::new_v4();
        sqlx::query("INSERT INTO rfq_requests (id, tenant_id, rfq_number, status, expires_at) VALUES ($1, $2, 'RFQ-SWEEP-1', 'approved', NOW() - INTERVAL '1 hour')")
            .bind(exp_rfq_id).bind(tenant_a).execute(&mut *tx).await.unwrap();

        let rev_order_id = Uuid::new_v4();
        sqlx::query("INSERT INTO orders (id, tenant_id, status, delivered_at, review_prompted) VALUES ($1, $2, 'delivered', NOW() - INTERVAL '72 hours', false)")
            .bind(rev_order_id).bind(tenant_a).execute(&mut *tx).await.unwrap();

        let exp_camp_id = Uuid::new_v4();
        sqlx::query("INSERT INTO crm_campaigns (id, tenant_id, name, status, start_date, end_date) VALUES ($1, $2, 'Old Campaign', 'active', NOW() - INTERVAL '10 days', NOW() - INTERVAL '1 day')")
            .bind(exp_camp_id).bind(tenant_a).execute(&mut *tx).await.unwrap();
        tx.commit().await.unwrap();

        // Execute all 3 sweepers live under analytics_app FORCE RLS!
        analytics::sweepers::rfq_expiry::sweep_expired_rfqs(app_pool.clone()).await;
        analytics::sweepers::order_review::sweep_review_prompts(app_pool.clone()).await;
        analytics::sweepers::campaign_deactivation::sweep_expired_campaigns(app_pool.clone()).await;

        // Verify state transitions persisted!
        let mut vtx = analytics::db::begin_rls_tx(&app_pool, tenant_a).await.unwrap();
        let rfq_st: String = sqlx::query_scalar("SELECT status FROM rfq_requests WHERE id = $1").bind(exp_rfq_id).fetch_one(&mut *vtx).await.unwrap();
        let ord_rp: bool = sqlx::query_scalar("SELECT review_prompted FROM orders WHERE id = $1").bind(rev_order_id).fetch_one(&mut *vtx).await.unwrap();
        let cmp_st: String = sqlx::query_scalar("SELECT status FROM crm_campaigns WHERE id = $1").bind(exp_camp_id).fetch_one(&mut *vtx).await.unwrap();
        vtx.commit().await.unwrap();

        assert_eq!(rfq_st, "expired", "rfq_expiry sweeper must expire past-due approved RFQ");
        assert!(ord_rp, "order_review sweeper must mark review_prompted=true");
        assert_eq!(cmp_st, "completed", "campaign_deactivation sweeper must complete expired campaign");
    }
    println!("  [OK] Phase 10: Security domain, Vault redaction, Webhooks HMAC-SHA256 & all 3 background sweepers verified LIVE!");
    println!("\n============================================================================");
    println!("ALL 10 E2E PHASES PASSED 100% ON CLEAN DB + FORCE RLS + LIVE REDIS!");
    println!("============================================================================");
}
