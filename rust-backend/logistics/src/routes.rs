use actix_web::web;

use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    cfg.route("/health", web::get().to(handlers::health));
    cfg.route("/shipments", web::post().to(handlers::create_shipment));
    cfg.route(
        "/shipments/{shipment_id}",
        web::get().to(handlers::get_shipment),
    );
    cfg.route(
        "/shipments/supplier/{supplier_id}",
        web::get().to(handlers::list_supplier_shipments),
    );
    cfg.route(
        "/shipments/{shipment_id}/status",
        web::put().to(handlers::update_status),
    );
    cfg.route(
        "/shipments/order/{order_id}/cancel",
        web::put().to(handlers::cancel_shipment_by_order),
    );
}
