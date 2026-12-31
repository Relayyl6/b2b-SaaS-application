use actix_web::web;
use crate::handlers;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(crate::handlers::health));
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));

    cfg.service(
        web::resource("/inventory")
            .route(web::post().to(handlers::create_inventory).wrap(RequirePermission::new("inventory:write")))
    );

    cfg.service(
        web::resource("/inventory/{supplier_id}/{product_id}")
            .route(web::get().to(handlers::get_inventory_item).wrap(RequirePermission::new("inventory:read")))
            .route(web::delete().to(handlers::delete_product).wrap(RequirePermission::new("inventory:write")))
    );

    cfg.service(
        web::resource("/inventory/{supplier_id}")
            .route(web::get().to(handlers::get_inventory).wrap(RequirePermission::new("inventory:read")))
    );

    cfg.service(
        web::resource("/inventory/{supplier_id}/update")
            .route(web::post().to(handlers::update_stock).wrap(RequirePermission::new("inventory:write")))
    );
}

