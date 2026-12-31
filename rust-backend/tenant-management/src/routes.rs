use actix_web::web;
use crate::handlers;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Health & metrics are infrastructure endpoints — no permission guard needed
    cfg.route("/health", web::get().to(handlers::health));
    cfg.route("/metrics", web::get().to(platform::metrics::metrics_handler));

    cfg.service(
        web::scope("/v1/tenants")
            // Tenant CRUD — only platform admins/internal services use these
            .service(web::resource("")
                .route(web::post().to(handlers::create_tenant).wrap(RequirePermission::new("tenants:write")))
                .route(web::get().to(handlers::list_tenants).wrap(RequirePermission::new("tenants:read"))))
            .service(web::resource("/{tenant_id}")
                .route(web::get().to(handlers::get_tenant).wrap(RequirePermission::new("tenants:read")))
                .route(web::put().to(handlers::update_tenant).wrap(RequirePermission::new("tenants:write")))
                .route(web::delete().to(handlers::delete_tenant).wrap(RequirePermission::new("tenants:write"))))
            // API Key management — tenant admins manage their own keys
            .service(web::resource("/{tenant_id}/keys")
                .route(web::get().to(handlers::list_api_keys).wrap(RequirePermission::new("api_keys:read")))
                .route(web::post().to(handlers::generate_api_key).wrap(RequirePermission::new("api_keys:write"))))
            .service(web::resource("/{tenant_id}/keys/{key_id}")
                .route(web::get().to(handlers::get_api_key).wrap(RequirePermission::new("api_keys:read")))
                .route(web::delete().to(handlers::revoke_api_key).wrap(RequirePermission::new("api_keys:write"))))
            // Custom field schema management
            .service(web::resource("/fields")
                .route(web::post().to(handlers::create_custom_field).wrap(RequirePermission::new("tenants:write"))))
            .service(web::resource("/fields/{entity_type}")
                .route(web::get().to(handlers::get_custom_fields).wrap(RequirePermission::new("tenants:read"))))
            // Agent profile updates (support agents)
            .service(web::resource("/{tenant_id}/agents/{user_id}")
                .route(web::put().to(handlers::update_agent_profile).wrap(RequirePermission::new("tenants:write"))))
    );
}
