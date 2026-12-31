//! ============================================================================
//! analytics/src/routes/commerce.rs
//!
//! Enterprise B2B Commerce Workflows Domain Routes:
//! - RFQ Lifecycle & Quote Negotiation
//! - Order Sagas & Lifecycle Traceability
//! - Automated Replenishments & Subscription Orders
//! - Real-Time Inventory & Low-Stock Demand Forecasts
//! - Financial Transactions & Double-Entry Accounting
//! - Distributed Checkout Sagas
//! - Multi-Jurisdiction Dynamic Tax Rules
//! - Blanket Purchase Agreements (BPAs) & Net Terms
//! ============================================================================

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::commerce_handlers::*;
use crate::handlers::rfq_handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/commerce")
            // ── RFQ CRUD & State Machine (literal /quotes/* BEFORE /{id}) ──
            .service(
                web::scope("/rfqs")
                    .route("", web::post().to(create_rfq).wrap(RequirePermission::new("commerce:write")))
                    .route("", web::get().to(list_rfqs).wrap(RequirePermission::new("commerce:read")))
                    .route("/quotes/{quote_id}/submit", web::post().to(crate::handlers::rfq_handlers::submit_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/quotes/{quote_id}/accept", web::post().to(crate::handlers::rfq_handlers::accept_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}", web::get().to(get_rfq).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::patch().to(update_rfq).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}", web::delete().to(cancel_rfq).wrap(RequirePermission::new("commerce:admin")))
                    .route("/{id}/submit", web::post().to(submit_rfq).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/approve", web::post().to(approve_rfq).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/reject", web::post().to(reject_rfq).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/cancel", web::post().to(cancel_rfq).wrap(RequirePermission::new("commerce:admin")))
                    .route("/{id}/quotes", web::post().to(crate::handlers::rfq_handlers::create_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/audit", web::get().to(get_audit_log).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}/audit-log", web::get().to(get_audit_log).wrap(RequirePermission::new("commerce:read"))),
            )
            // ── Quotes CRUD & Negotiation ──────────────────────────────────
            .service(
                web::scope("/quotes")
                    .route("", web::post().to(create_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("", web::get().to(list_quotes).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::get().to(get_quote).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::patch().to(update_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}", web::delete().to(delete_quote).wrap(RequirePermission::new("commerce:admin")))
                    .route("/{id}/submit", web::post().to(submit_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/accept", web::post().to(accept_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/reject", web::post().to(reject_quote).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}/negotiate", web::post().to(negotiate_quote).wrap(RequirePermission::new("commerce:write"))),
            )
            // ── Orders CRUD & Lifecycle (literal paths BEFORE /{id}) ──────
            .service(
                web::scope("/orders")
                    .route("", web::post().to(create_order).wrap(RequirePermission::new("commerce:write")))
                    .route("", web::get().to(list_orders).wrap(RequirePermission::new("commerce:read")))
                    .route("/replenishments", web::post().to(create_replenishment).wrap(RequirePermission::new("commerce:write")))
                    .route("/replenishments", web::get().to(list_replenishments).wrap(RequirePermission::new("commerce:read")))
                    .route("/replenishments/{id}", web::get().to(get_replenishment).wrap(RequirePermission::new("commerce:read")))
                    .route("/replenishments/{id}", web::delete().to(delete_replenishment).wrap(RequirePermission::new("commerce:admin")))
                    .route("/approval-nudges", web::post().to(send_approval_nudge).wrap(RequirePermission::new("commerce:write")))
                    .route("/history", web::post().to(query_order_history).wrap(RequirePermission::new("commerce:read")))
                    .route("/history", web::get().to(list_order_history).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::get().to(get_order).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::patch().to(update_order).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}", web::delete().to(cancel_order).wrap(RequirePermission::new("commerce:admin")))
                    .route("/{id}/history", web::get().to(get_order_audit_history).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}/trace", web::get().to(trace_order_lifecycle).wrap(RequirePermission::new("commerce:read"))),
            )
            // ── Real-Time Inventory & Forecasting (literal paths BEFORE /{id})
            .service(
                web::scope("/inventory")
                    .route("", web::post().to(create_inventory_item).wrap(RequirePermission::new("commerce:write")))
                    .route("", web::get().to(list_inventory_items).wrap(RequirePermission::new("commerce:read")))
                    .route("/history", web::post().to(query_inventory_history).wrap(RequirePermission::new("commerce:read")))
                    .route("/history", web::get().to(list_inventory_history).wrap(RequirePermission::new("commerce:read")))
                    .route("/forecast", web::get().to(forecast_inventory_needs).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::get().to(get_inventory_item).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::patch().to(update_inventory_item).wrap(RequirePermission::new("commerce:write")))
                    .route("/{id}", web::delete().to(delete_inventory_item).wrap(RequirePermission::new("commerce:admin"))),
            )
            // ── Financial Transactions CRUD ───────────────────────────────
            .service(
                web::scope("/transactions")
                    .route("", web::post().to(record_transaction).wrap(RequirePermission::new("commerce:write")))
                    .route("", web::get().to(list_transactions).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::get().to(get_transaction).wrap(RequirePermission::new("commerce:read")))
                    .route("/{id}", web::delete().to(reverse_transaction).wrap(RequirePermission::new("commerce:admin")))
                    .route("/{id}/history", web::get().to(get_transaction_history).wrap(RequirePermission::new("commerce:read"))),
            )
            // ── Distributed Checkout Sagas ────────────────────────────────
            .route("/sagas/checkout", web::post().to(start_checkout_saga).wrap(RequirePermission::new("commerce:write")))
            .route("/sagas/checkout/{id}", web::get().to(get_checkout_saga_status).wrap(RequirePermission::new("commerce:read")))
            .route("/sagas/checkout/{id}", web::delete().to(abort_checkout_saga).wrap(RequirePermission::new("commerce:admin")))
            // ── Dynamic Tax Rules Engine ──────────────────────────────────
            .route("/tax/calculate", web::post().to(calculate_tax).wrap(RequirePermission::new("commerce:write")))
            .route("/tax/rules", web::post().to(create_tax_rule).wrap(RequirePermission::new("commerce:admin")))
            .route("/tax/rules", web::get().to(list_tax_rules).wrap(RequirePermission::new("commerce:read")))
            .route("/tax/rules/{id}", web::get().to(get_tax_rule).wrap(RequirePermission::new("commerce:read")))
            .route("/tax/rules/{id}", web::patch().to(update_tax_rule).wrap(RequirePermission::new("commerce:admin")))
            .route("/tax/rules/{id}", web::delete().to(delete_tax_rule).wrap(RequirePermission::new("commerce:admin")))
            // ── Finance, Ledger & Contract Pricing ────────────────────────
            .route("/finance/ledger/entry", web::post().to(create_ledger_entry).wrap(RequirePermission::new("commerce:admin")))
            .route("/finance/ledger/entries", web::get().to(list_ledger_entries).wrap(RequirePermission::new("commerce:read")))
            .route("/finance/ledger/entries/{id}", web::get().to(get_ledger_entry).wrap(RequirePermission::new("commerce:read")))
            .route("/billing/usage/{tenant_id}", web::get().to(get_billing_usage).wrap(RequirePermission::new("commerce:read")))
            .route("/contracts/price", web::get().to(get_contract_price).wrap(RequirePermission::new("commerce:read")))
            // ── Blanket Purchase Agreements & Credit Terms ────────────────
            .route("/blanket-orders", web::post().to(create_blanket_order).wrap(RequirePermission::new("commerce:write")))
            .route("/blanket-orders/{id}/drawdown", web::post().to(drawdown_blanket_order).wrap(RequirePermission::new("commerce:write")))
            .route("/credit-terms/{buyer_id}", web::get().to(get_credit_terms).wrap(RequirePermission::new("commerce:read")))
            .route("/credit-terms", web::post().to(adjust_credit_terms).wrap(RequirePermission::new("commerce:admin"))),
    );
}
