//! ============================================================================
//! analytics/src/routes/webhooks.rs
//!
//! Enterprise Webhook & Event Streaming Routes:
//! - Durable Multi-Tenant Outbox & Webhook Subscription CRUD
//! - Inbound HMAC-SHA256 Signature Verified Ingestion Endpoints
//! - Automated Support Triage Inbound Event Webhooks
//! - AI Cart Abandonment Ingestion & Retention Trigger Webhooks
//! - SendGrid & Third-Party Transactional Mail Event Webhooks
//! - Redelivery, DLQ, and Webhook Subscription Management
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) isolation.
//! ============================================================================

#![allow(unused)]

use actix_web::{web, HttpResponse};
use platform::middleware::RequirePermission;
use serde_json::json;
use crate::handlers::ai_domain_handlers::{
    create_webhook,
    delete_webhook,
    get_webhook,
    list_webhooks,
    receive_sendgrid_webhook,
    receive_triage_webhook,
    redeliver_webhook,
    test_webhook,
    update_webhook,
};
use crate::handlers::ai_handlers::ai_abandonment_webhook;
use crate::handlers::support_handlers::triage_webhook;

/// Configure Webhooks API routes for subscription management and inbound event ingestion.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/webhooks")
            // ── Inbound Webhook Event Ingestion (HMAC Signature Verified) ───
            .service(
                web::resource("/support-triage")
                    .route(
                        web::post()
                            .to(triage_webhook)
                            .wrap(RequirePermission::new("webhooks:write")),
                    ),
            )
            .service(
                web::resource("/abandonment")
                    .route(
                        web::post()
                            .to(ai_abandonment_webhook)
                            .wrap(RequirePermission::new("webhooks:write")),
                    ),
            )
            .service(
                web::resource("/triage")
                    .route(
                        web::post()
                            .to(receive_triage_webhook)
                            .wrap(RequirePermission::new("webhooks:write")),
                    ),
            )
            .service(
                web::resource("/sendgrid-events")
                    .route(
                        web::post()
                            .to(receive_sendgrid_webhook)
                            .wrap(RequirePermission::new("webhooks:write")),
                    ),
            )
            // ── Webhook Subscriptions Management (Tenant CRUD) ───────────────
            .service(
                web::resource("")
                    .route(
                        web::post()
                            .to(create_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    )
                    .route(
                        web::get()
                            .to(list_webhooks)
                            .wrap(RequirePermission::new("webhooks:read")),
                    ),
            )
            .service(
                web::resource("/")
                    .route(
                        web::post()
                            .to(create_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    )
                    .route(
                        web::get()
                            .to(list_webhooks)
                            .wrap(RequirePermission::new("webhooks:read")),
                    ),
            )
            .service(
                web::resource("/{id}")
                    .route(
                        web::get()
                            .to(get_webhook)
                            .wrap(RequirePermission::new("webhooks:read")),
                    )
                    .route(
                        web::patch()
                            .to(update_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    )
                    .route(
                        web::put()
                            .to(update_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    )
                    .route(
                        web::delete()
                            .to(delete_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    ),
            )
            // ── Webhook Subscription Health & Testing ─────────────────────────
            .service(
                web::resource("/{id}/test")
                    .route(
                        web::post()
                            .to(test_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    ),
            )
            .service(
                web::resource("/{id}/redeliver")
                    .route(
                        web::post()
                            .to(redeliver_webhook)
                            .wrap(RequirePermission::new("webhooks:admin")),
                    ),
            ),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};

    #[actix_web::test]
    async fn test_webhooks_route_registration() {
        let app = test::init_service(
            App::new().configure(configure)
        ).await;

        let req = test::TestRequest::get().uri("/webhooks").to_request();
        let resp = test::call_service(&app, req).await;
        // Should respond (401 unauthorized or 500 without db/auth context, proving route exists)
        assert!(resp.status().as_u16() != 404);
    }
}
