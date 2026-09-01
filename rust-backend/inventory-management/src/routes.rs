use actix_web::web;
use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(crate::handlers::health));
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler))
        .route("/inventory", web::post().to(handlers::create_inventory))
        .route(
            "/inventory/{supplier_id}/{product_id}",
            web::get().to(handlers::get_inventory_item),
        )
        .route(
            "/inventory/{supplier_id}",
            web::get().to(handlers::get_inventory),
        )
        .route(
            "/inventory/{supplier_id}/update",
            web::post().to(handlers::update_stock),
        )
        .route(
            "/inventory/{supplier_id}/{product_id}",
            web::delete().to(handlers::delete_product),
        );
}
