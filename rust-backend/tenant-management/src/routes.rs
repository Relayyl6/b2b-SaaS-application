use actix_web::web;
use crate::handlers;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/tenants")
            .route("", web::post().to(handlers::create_tenant))
            .route("", web::get().to(handlers::list_tenants))
            .route("/{tenant_id}", web::get().to(handlers::get_tenant))
            .route("/{tenant_id}", web::put().to(handlers::update_tenant))
            .route("/{tenant_id}", web::delete().to(handlers::delete_tenant))
            .route("/{tenant_id}/keys", web::get().to(handlers::list_api_keys))
            .route("/{tenant_id}/keys", web::post().to(handlers::generate_api_key))
            .route("/{tenant_id}/keys/{key_id}", web::delete().to(handlers::revoke_api_key))
            .route("/fields", web::post().to(handlers::create_custom_field))
            .route("/fields/{entity_type}", web::get().to(handlers::get_custom_fields))
            .route("/{tenant_id}/agents/{user_id}", web::put().to(handlers::update_agent_profile))
    )
    .route("/health", web::get().to(handlers::health))
    .route("/metrics", web::get().to(platform::metrics::metrics_handler));
}
