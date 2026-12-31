use actix_web::web;
use crate::handlers::*;
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/suppliers")
            // Supplier Onboarding & Lifecycle
            .service(web::resource("")
                .route(web::post().to(create_supplier).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}")
                .route(web::get().to(get_supplier).wrap(RequirePermission::new("suppliers:read")))
                .route(web::patch().to(update_supplier).wrap(RequirePermission::new("suppliers:write")))
                .route(web::delete().to(delete_supplier).wrap(RequirePermission::new("suppliers:write"))))

            // Compliance & KYC/KYB
            .service(web::resource("/{id}/kyc/initiate")
                .route(web::post().to(initiate_kyc).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/kyc/documents")
                .route(web::post().to(upload_kyc_documents).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/kyc/status")
                .route(web::get().to(get_kyc_status).wrap(RequirePermission::new("suppliers:read"))))
            .service(web::resource("/kyc/webhooks")
                .route(web::post().to(kyc_webhooks).wrap(RequirePermission::new("suppliers:write"))))

            // Financials & Split Payouts
            .service(web::resource("/{id}/financial-accounts")
                .route(web::post().to(link_financial_account).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/payout-rules")
                .route(web::post().to(define_payout_rules).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/balances")
                .route(web::get().to(get_balances).wrap(RequirePermission::new("suppliers:read"))))
            .service(web::resource("/{id}/payouts/simulate")
                .route(web::post().to(simulate_payouts).wrap(RequirePermission::new("suppliers:write"))))

            // Dynamic Inventory & Syncing
            .service(web::resource("/{id}/inventory/sync")
                .route(web::post().to(sync_inventory).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/inventory/webhooks")
                .route(web::put().to(register_inventory_webhooks).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/inventory/health")
                .route(web::get().to(get_inventory_health).wrap(RequirePermission::new("suppliers:read"))))

            // Multi-Region & Geographical Routing
            .service(web::resource("/{id}/regions")
                .route(web::post().to(enable_region).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/search/geospatial")
                .route(web::get().to(search_suppliers_geospatial).wrap(RequirePermission::new("suppliers:read"))))

            // B2C Rental Lifecycle
            .service(web::resource("/{id}/rental-policies")
                .route(web::post().to(configure_rental_policies).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/disputes")
                .route(web::post().to(open_dispute).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/disputes/{dispute_id}/resolve")
                .route(web::patch().to(resolve_dispute).wrap(RequirePermission::new("suppliers:write"))))

            // Webhooks & Extensibility
            .service(web::resource("/{id}/webhooks/endpoints")
                .route(web::post().to(register_webhook_endpoint).wrap(RequirePermission::new("suppliers:write"))))
            .service(web::resource("/{id}/webhooks/logs")
                .route(web::get().to(get_webhook_logs).wrap(RequirePermission::new("suppliers:read"))))
            .service(web::resource("/{id}/webhooks/{event_id}/retry")
                .route(web::post().to(retry_webhook).wrap(RequirePermission::new("suppliers:write"))))
    );
}
