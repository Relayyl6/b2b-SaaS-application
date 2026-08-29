use actix_web::web;
use crate::handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
<<<<<<< HEAD
    // Non-authenticated routes
    cfg.route("/health", web::get().to(health));
    cfg.route("/payments/webhooks", web::post().to(payment_webhook));
}

pub fn configure_auth(cfg: &mut web::ServiceConfig) {
    // Authenticated routes
    cfg.route("/payments/intents", web::post().to(create_payment_intent));
    cfg.route("/payments/intents/{id}", web::get().to(get_payment_intent));
    cfg.route("/payments/intents/{id}/succeed", web::post().to(mark_payment_succeeded));
    cfg.route("/payments/intents/{id}/fail", web::post().to(mark_payment_failed));
    cfg.route("/payments/intents/{id}/refund", web::post().to(refund_payment_endpoint));
    cfg.route("/payments/intents/{id}/transfer", web::post().to(transfer_payment_endpoint));
=======
    // Wiring up the actual existing Stripe & Payment handlers
    cfg.route("/health", web::get().to(health));
    cfg.route("/intents", web::post().to(create_payment_intent));
    cfg.route("/intents/{id}", web::get().to(get_payment_intent));
    cfg.route("/{id}/succeed", web::post().to(mark_payment_succeeded));
    cfg.route("/{id}/fail", web::post().to(mark_payment_failed));
    cfg.route("/webhook", web::post().to(payment_webhook));
    cfg.route("/{id}/refund", web::post().to(refund_payment_endpoint));
    cfg.route("/{id}/transfer", web::post().to(transfer_payment_endpoint));
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}
