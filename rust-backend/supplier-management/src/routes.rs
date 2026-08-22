use actix_web::web;
use crate::handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/v1/suppliers")
            // Supplier Onboarding & Lifecycle
            .route("", web::post().to(create_supplier))
            .route("/{id}", web::get().to(get_supplier))
            .route("/{id}", web::patch().to(update_supplier))
            .route("/{id}", web::delete().to(delete_supplier))
            
            // Compliance & KYC/KYB
            .route("/{id}/kyc/initiate", web::post().to(initiate_kyc))
            .route("/{id}/kyc/documents", web::post().to(upload_kyc_documents))
            .route("/{id}/kyc/status", web::get().to(get_kyc_status))
            .route("/kyc/webhooks", web::post().to(kyc_webhooks))
            
            // Financials & Split Payouts
            .route("/{id}/financial-accounts", web::post().to(link_financial_account))
            .route("/{id}/payout-rules", web::post().to(define_payout_rules))
            .route("/{id}/balances", web::get().to(get_balances))
            .route("/{id}/payouts/simulate", web::post().to(simulate_payouts))
            
            // Dynamic Inventory & Syncing
            .route("/{id}/inventory/sync", web::post().to(sync_inventory))
            .route("/{id}/inventory/webhooks", web::put().to(register_inventory_webhooks))
            .route("/{id}/inventory/health", web::get().to(get_inventory_health))
            
            // Multi-Region & Geographical Routing
            .route("/{id}/regions", web::post().to(enable_region))
            .route("/search/geospatial", web::get().to(search_suppliers_geospatial))
            
            // B2C Rental Lifecycle
            .route("/{id}/rental-policies", web::post().to(configure_rental_policies))
            .route("/{id}/disputes", web::post().to(open_dispute))
            .route("/{id}/disputes/{dispute_id}/resolve", web::patch().to(resolve_dispute))
            
            // Webhooks & Extensibility
            .route("/{id}/webhooks/endpoints", web::post().to(register_webhook_endpoint))
            .route("/{id}/webhooks/logs", web::get().to(get_webhook_logs))
            .route("/{id}/webhooks/{event_id}/retry", web::post().to(retry_webhook))
    );
}
