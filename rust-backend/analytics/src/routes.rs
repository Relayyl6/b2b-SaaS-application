use actix_web::web;
use crate::handlers::*;
use crate::handlers::lead_scoring::score_lead;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    // Wiring up the actual existing Analytics handlers
    cfg.route("/health", web::get().to(health));
    cfg.route("/", web::get().to(get_analytics));
    cfg.route("/", web::post().to(post_analytics));
}
