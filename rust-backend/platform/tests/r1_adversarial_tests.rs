use actix_web::{http::StatusCode, test, web, App, HttpResponse};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use jsonwebtoken::jwk::JwkSet;
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use platform::middleware::TenantAuthMiddleware;
use platform::tenant::{PricingTier, TenantContext};
use ring::rand::SystemRandom;
use ring::signature::{Ed25519KeyPair, KeyPair};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
struct TestJwtClaims {
    sub: Uuid,
    exp: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    tenant_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tier: Option<PricingTier>,
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    token_use: Option<String>,
}

fn generate_ephemeral_jwks() -> (EncodingKey, JwkSet, String, Vec<u8>) {
    let rng = SystemRandom::new();
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&rng).unwrap();
    let keypair = Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).unwrap();
    let pub_bytes = keypair.public_key().as_ref().to_vec();
    let x_b64 = URL_SAFE_NO_PAD.encode(&pub_bytes);
    let kid = "r1-test-ed25519".to_string();
    let jwks: JwkSet = serde_json::from_value(serde_json::json!({
        "keys": [{
            "kty": "OKP",
            "crv": "Ed25519",
            "kid": kid,
            "alg": "EdDSA",
            "use": "sig",
            "x": x_b64
        }]
    }))
    .unwrap();
    (EncodingKey::from_ed_der(pkcs8.as_ref()), jwks, kid, pub_bytes)
}

fn create_valid_token(
    enc_key: &EncodingKey,
    kid: &str,
    tenant_id: Uuid,
    user_id: Uuid,
    tier: PricingTier,
    exp_offset_secs: i64,
) -> String {
    let exp = (chrono::Utc::now() + chrono::Duration::seconds(exp_offset_secs)).timestamp() as usize;
    let claims = TestJwtClaims {
        sub: user_id,
        exp,
        tenant_id: Some(tenant_id),
        tier: Some(tier),
        role: Some("user".to_string()),
        token_use: Some("access".to_string()),
    };
    let mut header = Header::new(Algorithm::EdDSA);
    header.kid = Some(kid.to_string());
    encode(&header, &claims, enc_key).unwrap()
}

// ---------------------------------------------------------------------------
// Attack Vector 1: Malformed Authorization Headers & Algorithm Confusion
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_attack_malformed_auth_header_unknown_scheme() {
    let (_, jwks, _, _) = generate_ephemeral_jwks();
    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("Authorization", "Basic dXNlcjpwYXNz"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn test_attack_malformed_auth_header_invalid_jwt_structure() {
    let (_, jwks, _, _) = generate_ephemeral_jwks();
    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("Authorization", "Bearer not.a.valid.jwt.string"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn test_attack_hs256_algorithm_confusion_rejected() {
    let (_, jwks, kid, pub_bytes) = generate_ephemeral_jwks();
    let claims = TestJwtClaims {
        sub: Uuid::new_v4(),
        exp: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp() as usize,
        tenant_id: Some(Uuid::new_v4()),
        tier: Some(PricingTier::Enterprise),
        role: Some("admin".to_string()),
        token_use: Some("access".to_string()),
    };
    let mut header = Header::new(Algorithm::HS256);
    header.kid = Some(kid);
    let forged_hs256 = encode(&header, &claims, &EncodingKey::from_secret(&pub_bytes)).unwrap();

    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("Authorization", format!("Bearer {}", forged_hs256)))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(
        resp.status(),
        StatusCode::UNAUTHORIZED,
        "HS256 token signed with public key must be rejected"
    );
}

// ---------------------------------------------------------------------------
// Attack Vector 2: Empty Tokens & Unregistered Key Fallback
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_attack_empty_bearer_token() {
    let (_, jwks, _, _) = generate_ephemeral_jwks();
    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("Authorization", "Bearer "))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn test_attack_unregistered_api_key_fallback_bypass() {
    let (_, jwks, _, _) = generate_ephemeral_jwks();
    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route(
                "/test",
                web::get().to(|ctx: TenantContext| async move {
                    HttpResponse::Ok().json(serde_json::json!({
                        "tenant_id": ctx.tenant_id,
                        "permissions": ctx.permissions,
                    }))
                }),
            ),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("X-API-Key", "sk_unregistered_attacker_key_xyz"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

// ---------------------------------------------------------------------------
// Attack Vector 3: Expired Claims
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_attack_expired_jwt_claim() {
    let (enc_key, jwks, kid, _) = generate_ephemeral_jwks();
    let token = create_valid_token(
        &enc_key,
        &kid,
        Uuid::new_v4(),
        Uuid::new_v4(),
        PricingTier::Free,
        -3600,
    );

    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/test")
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

// ---------------------------------------------------------------------------
// Attack Vector 4: Forged X-Tenant-Id & X-Tenant-Tier Headers
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_attack_unauthenticated_forged_x_tenant_id_header() {
    let (_, jwks, _, _) = generate_ephemeral_jwks();
    let victim_tenant_id = Uuid::new_v4();

    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route(
                "/protected_route",
                web::get().to(|ctx: TenantContext| async move {
                    HttpResponse::Ok().json(serde_json::json!({
                        "tenant_id": ctx.tenant_id
                    }))
                }),
            ),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/protected_route")
        .insert_header(("X-Tenant-Id", victim_tenant_id.to_string()))
        .insert_header(("X-Tenant-Tier", "Enterprise"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[actix_web::test]
async fn test_attack_tenant_override_jwt_impersonation() {
    let (enc_key, jwks, kid, _) = generate_ephemeral_jwks();
    let tenant_a = Uuid::new_v4();
    let tenant_b = Uuid::new_v4();
    let user_a = Uuid::new_v4();

    let token_a = create_valid_token(&enc_key, &kid, tenant_a, user_a, PricingTier::Free, 3600);

    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route(
                "/protected_route",
                web::get().to(|ctx: TenantContext| async move {
                    HttpResponse::Ok().json(serde_json::json!({
                        "tenant_id": ctx.tenant_id,
                        "tier": ctx.tier.to_string(),
                    }))
                }),
            ),
    )
    .await;

    let req = test::TestRequest::get()
        .uri("/protected_route")
        .insert_header(("Authorization", format!("Bearer {}", token_a)))
        .insert_header(("X-Tenant-Id", tenant_b.to_string()))
        .insert_header(("X-Tenant-Tier", "Enterprise"))
        .to_request();

    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body: serde_json::Value = test::read_body_json(resp).await;

    assert_eq!(body["tenant_id"].as_str().unwrap(), tenant_a.to_string());
    assert_eq!(body["tier"].as_str().unwrap(), "Free");
}

// ---------------------------------------------------------------------------
// Attack Vector 5: Concurrency / Load
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_attack_concurrent_request_spike() {
    let (enc_key, jwks, kid, _) = generate_ephemeral_jwks();
    let app = test::init_service(
        App::new()
            .wrap(TenantAuthMiddleware::new().with_jwks(jwks))
            .route("/test", web::get().to(|| async { HttpResponse::Ok().finish() })),
    )
    .await;

    let token = create_valid_token(
        &enc_key,
        &kid,
        Uuid::new_v4(),
        Uuid::new_v4(),
        PricingTier::Growth,
        3600,
    );

    for _ in 0..100 {
        let req = test::TestRequest::get()
            .uri("/test")
            .insert_header(("Authorization", format!("Bearer {}", token)))
            .to_request();

        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::OK);
    }
}
