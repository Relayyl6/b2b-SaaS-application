use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/metrics")
            .route(web::get().to(platform::metrics::metrics_handler).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/health")
            .route(web::get().to(handlers::health).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/notifications")
            .route(web::post().to(handlers::create_notification).wrap(RequirePermission::new("notifications:write")))
            .route(web::get().to(handlers::list_notifications).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/notifications/{id}")
            .route(web::get().to(handlers::get_notification).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/notifications/{id}/read")
            .route(web::put().to(handlers::mark_notification_read).wrap(RequirePermission::new("notifications:write")))
    );
    cfg.service(
        web::resource("/notification-devices")
            .route(web::post().to(handlers::register_device).wrap(RequirePermission::new("notifications:write")))
    );
    cfg.service(
        web::resource("/notification-devices/user/{user_id}")
            .route(web::get().to(handlers::list_user_devices).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/notification-devices/{id}")
            .route(web::delete().to(handlers::disable_device).wrap(RequirePermission::new("notifications:write")))
    );
    cfg.service(
        web::resource("/notification-preferences/user/{user_id}")
            .route(web::get().to(handlers::get_preferences).wrap(RequirePermission::new("notifications:read")))
            .route(web::put().to(handlers::update_preferences).wrap(RequirePermission::new("notifications:write")))
    );
    cfg.service(
        web::resource("/webhook-registrations")
            .route(web::post().to(crate::webhooks::register_webhook).wrap(RequirePermission::new("notifications:write")))
            .route(web::get().to(crate::webhooks::list_webhooks).wrap(RequirePermission::new("notifications:read")))
    );
    cfg.service(
        web::resource("/webhook-registrations/{id}")
            .route(web::delete().to(crate::webhooks::delete_webhook).wrap(RequirePermission::new("notifications:write")))
    );
}

