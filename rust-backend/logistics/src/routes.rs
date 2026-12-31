use actix_web::web;

use crate::handlers;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    cfg.route("/health", web::get().to(handlers::health));

    cfg.service(
        web::resource("/shipments")
            .route(web::post().to(handlers::create_shipment).wrap(RequirePermission::new("logistics:write")))
    );

    cfg.service(
        web::resource("/shipments/{shipment_id}")
            .route(web::get().to(handlers::get_shipment).wrap(RequirePermission::new("logistics:read")))
    );

    cfg.service(
        web::resource("/shipments/supplier/{supplier_id}")
            .route(web::get().to(handlers::list_supplier_shipments).wrap(RequirePermission::new("logistics:read")))
    );

    cfg.service(
        web::resource("/shipments/{shipment_id}/status")
            .route(web::put().to(handlers::update_status).wrap(RequirePermission::new("logistics:write")))
    );

    cfg.service(
        web::resource("/shipments/order/{order_id}/cancel")
            .route(web::put().to(handlers::cancel_shipment_by_order).wrap(RequirePermission::new("logistics:write")))
    );
}

