<<<<<<< HEAD
use crate::handlers::*;
use actix_web::web;
=======
use actix_web::web;
use crate::handlers::*;
>>>>>>> eac663331d34137c4223482489047e4a77fa5213

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Wiring up the actual existing Analytics handlers
    cfg.route("/health", web::get().to(health));
    cfg.route("/", web::get().to(get_analytics));
    cfg.route("/", web::post().to(post_analytics));
}
