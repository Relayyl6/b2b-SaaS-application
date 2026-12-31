use actix_web::web;
use crate::handlers;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    cfg.route("/health", web::get().to(crate::handlers::health));

    cfg.service(
        web::resource("/products")
            .route(web::post().to(handlers::create_product).wrap(RequirePermission::new("catalog:write")))
    );

    cfg.service(
        web::resource("/products/bulk")
            .route(web::post().to(handlers::bulk_create).wrap(RequirePermission::new("catalog:write")))
    );

    cfg.service(
        web::resource("/products/search")
            .route(web::get().to(handlers::search_products).wrap(RequirePermission::new("catalog:read")))
    );

    cfg.service(
        web::resource("/products/{supplier_id}/{product_id}")
            .route(web::get().to(handlers::get_single_product).wrap(RequirePermission::new("catalog:read")))
            .route(web::put().to(handlers::update_product).wrap(RequirePermission::new("catalog:write")))
            .route(web::delete().to(handlers::delete_product).wrap(RequirePermission::new("catalog:write")))
    );

    cfg.service(
        web::resource("/products/{supplier_id}/{product_id}/assets")
            .route(web::post().to(handlers::register_product_asset).wrap(RequirePermission::new("catalog:write")))
            .route(web::get().to(handlers::list_product_assets).wrap(RequirePermission::new("catalog:read")))
    );

    cfg.service(
        web::resource("/products/{supplier_id}/{product_id}/assets/{asset_id}")
            .route(web::delete().to(handlers::delete_product_asset).wrap(RequirePermission::new("catalog:write")))
    );

    cfg.service(
        web::resource("/assets/cloudinary/sign-upload")
            .route(web::post().to(handlers::sign_cloudinary_upload).wrap(RequirePermission::new("catalog:write")))
    );

    cfg.service(
        web::resource("/products/{supplier_id}")
            .route(web::get().to(handlers::get_products_for_supplier).wrap(RequirePermission::new("catalog:read")))
    );

    // Category management
    cfg.service(
        web::resource("/categories")
            .route(web::post().to(handlers::create_category).wrap(RequirePermission::new("catalog:write")))
    );
    
    cfg.service(
        web::resource("/categories/{category_id}")
            .route(web::put().to(handlers::update_category).wrap(RequirePermission::new("catalog:write")))
    );
}