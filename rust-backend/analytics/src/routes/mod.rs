pub mod ai;
pub mod analytics;
pub mod catalog;
pub mod commerce;
pub mod crm;
pub mod data;
pub mod events_store;
pub mod growth;
pub mod infrastructure;
pub mod security;
pub mod webhooks;

use actix_web::web;

/// Mount all domain routers under /api/v1 (primary) and /api/v3 (compat shim).
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1")
            .configure(ai::configure)
            .configure(commerce::configure)
            .configure(catalog::configure)
            .configure(crm::configure)
            .configure(growth::configure)
            .configure(data::configure)
            .configure(events_store::configure)
            .configure(analytics::configure)
            .configure(security::configure)
            .configure(infrastructure::configure)
            .configure(webhooks::configure),
    );
    // /api/v3 backwards-compatibility shim — only the endpoints that existed there
    cfg.service(
        web::scope("/api/v3")
            .configure(ai::configure)
            .configure(catalog::configure),
    );
}
