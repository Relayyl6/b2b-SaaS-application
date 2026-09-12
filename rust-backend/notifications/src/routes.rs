use actix_web::web;
use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    cfg.route("/health", web::get().to(handlers::health))
        .route(
            "/notifications",
            web::post().to(handlers::create_notification),
        )
        .route(
            "/notifications",
            web::get().to(handlers::list_notifications),
        )
        .route(
            "/notifications/{id}",
            web::get().to(handlers::get_notification),
        )
        .route(
            "/notifications/{id}/read",
            web::put().to(handlers::mark_notification_read),
        )
        .route(
            "/notification-devices",
            web::post().to(handlers::register_device),
        )
        .route(
            "/notification-devices/user/{user_id}",
            web::get().to(handlers::list_user_devices),
        )
        .route(
            "/notification-devices/{id}",
            web::delete().to(handlers::disable_device),
        )
        .route(
            "/notification-preferences/user/{user_id}",
            web::get().to(handlers::get_preferences),
        )
        .route(
            "/notification-preferences/user/{user_id}",
            web::put().to(handlers::update_preferences),
        );

    cfg.route("/webhook-registrations", web::post().to(crate::webhooks::register_webhook));
    cfg.route("/webhook-registrations", web::get().to(crate::webhooks::list_webhooks));
    cfg.route("/webhook-registrations/{id}", web::delete().to(crate::webhooks::delete_webhook));
}
