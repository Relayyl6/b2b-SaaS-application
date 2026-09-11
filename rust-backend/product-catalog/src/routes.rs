use actix_web::web;
use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));
    cfg.route("/health", web::get().to(crate::handlers::health));
    cfg.route("/products", web::post().to(handlers::create_product))
        .route("/products/bulk", web::post().to(handlers::bulk_create))
        .route("/products/search", web::get().to(handlers::search_products))
        .route(
            "/products/{supplier_id}/{product_id}",
            web::get().to(handlers::get_single_product),
        )
        .route(
            "/products/{supplier_id}/{product_id}",
            web::put().to(handlers::update_product),
        )
        .route(
            "/products/{supplier_id}/{product_id}",
            web::delete().to(handlers::delete_product),
        )
        .route(
            "/products/{supplier_id}/{product_id}/assets",
            web::post().to(handlers::register_product_asset),
        )
        .route(
            "/products/{supplier_id}/{product_id}/assets",
            web::get().to(handlers::list_product_assets),
        )
        .route(
            "/products/{supplier_id}/{product_id}/assets/{asset_id}",
            web::delete().to(handlers::delete_product_asset),
        )
        .route(
            "/assets/cloudinary/sign-upload",
            web::post().to(handlers::sign_cloudinary_upload),
        )
        .route(
            "/products/{supplier_id}",
            web::get().to(handlers::get_products_for_supplier),
        )
        // Category management — publishes category.created / category.updated events
        .route("/categories", web::post().to(handlers::create_category))
        .route("/categories/{category_id}", web::put().to(handlers::update_category));
}
