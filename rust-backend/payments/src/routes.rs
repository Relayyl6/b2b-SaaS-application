use actix_web::web;
use crate::handlers::*;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Wiring up the actual existing Stripe & Payment handlers
    cfg.service(
        web::resource("/metrics")
            .route(web::get().to(platform::metrics::metrics_handler).wrap(RequirePermission::new("payments:read")))
    );
    cfg.service(
        web::resource("/health")
            .route(web::get().to(health).wrap(RequirePermission::new("payments:read")))
    );
    cfg.service(
        web::resource("/intents")
            .route(web::post().to(create_payment_intent).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/intents/{id}")
            .route(web::get().to(get_payment_intent).wrap(RequirePermission::new("payments:read")))
    );
    cfg.service(
        web::resource("/{id}/succeed")
            .route(web::post().to(mark_payment_succeeded).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/{id}/fail")
            .route(web::post().to(mark_payment_failed).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/webhook")
            .route(web::post().to(payment_webhook).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/webhooks/billing")
            .route(web::post().to(tenant_billing_webhook).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/{id}/refund")
            .route(web::post().to(refund_payment_endpoint).wrap(RequirePermission::new("payments:write")))
    );
    cfg.service(
        web::resource("/{id}/transfer")
            .route(web::post().to(transfer_payment_endpoint).wrap(RequirePermission::new("payments:write")))
    );
}
