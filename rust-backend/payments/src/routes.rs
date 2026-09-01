use actix_web::web;
use crate::handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    // Wiring up the actual existing Stripe & Payment handlers
    cfg.route("/health", web::get().to(health));
    cfg.route("/intents", web::post().to(create_payment_intent));
    cfg.route("/intents/{id}", web::get().to(get_payment_intent));
    cfg.route("/{id}/succeed", web::post().to(mark_payment_succeeded));
    cfg.route("/{id}/fail", web::post().to(mark_payment_failed));
    cfg.route("/webhook", web::post().to(payment_webhook));
    cfg.route("/webhooks/billing", web::post().to(tenant_billing_webhook));
    cfg.route("/{id}/refund", web::post().to(refund_payment_endpoint));
    cfg.route("/{id}/transfer", web::post().to(transfer_payment_endpoint));
}
