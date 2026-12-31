use actix_web::web;
use crate::handlers::{get_analytics, post_analytics};
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Prometheus metrics endpoint (gated by TenantAuthMiddleware unless ALLOW_PUBLIC_METRICS=true)
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));

    // Root analytics query endpoints
    cfg.service(
        web::resource("/")
            .route(web::get().to(get_analytics).wrap(RequirePermission::new("analytics:read")))
            .route(web::post().to(post_analytics).wrap(RequirePermission::new("analytics:write"))),
    );
}
