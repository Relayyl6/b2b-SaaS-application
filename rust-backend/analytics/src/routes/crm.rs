//! ============================================================================
//! analytics/src/routes/crm.rs
//!
//! Enterprise CRM & Account Intelligence Domain Routes:
//! - Lead Ingestion, Scoring, Attribution & Funnel Progression
//! - Hierarchical Parent/Child Account Graph, Custom Preferences & Activity Feed
//! - B2B Net Terms Credit Risk Modeling & Autonomous Limit Adjustments
//! - Multi-Currency Prepaid Wallets & Discretionary Credit Grants
//! - Proactive Renewal & Consumption Contract Alerts
//! - CRM Bi-Directional Synchronization Engines (Salesforce, HubSpot, Dynamics)
//! - CSAT/NPS Sentiment Analysis & Machine Learning Customer Feedback
//! - Real-Time AI Churn Prediction & Proactive Retention Playbooks
//! - Account-Based Marketing (ABM) High-Intent Campaign Targeting
//! - Abandoned B2B Cart Omnichannel Recovery Automations
//! - Autonomous Sales Rep Next-Best-Action Workflow Generation
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) and ABAC policies.
//! ============================================================================

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::crm_handlers::*;

/// Configures all routes for the Enterprise CRM & Account Intelligence Domain.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/crm")
            // ── Leads CRUD & Scoring ───────────────────────────────────────
            .service(
                web::scope("/leads")
                    .route("", web::post().to(create_lead).wrap(RequirePermission::new("crm:write")))
                    .route("", web::get().to(list_leads).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::get().to(get_lead).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::patch().to(update_lead).wrap(RequirePermission::new("crm:write")))
                    .route("/{id}", web::delete().to(delete_lead).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}/score", web::post().to(score_lead_handler).wrap(RequirePermission::new("crm:write"))),
            )
            .route("/lead/score", web::post().to(score_lead_handler).wrap(RequirePermission::new("crm:write")))
            .route("/lead/calculate-score", web::post().to(calculate_lead_score).wrap(RequirePermission::new("crm:write")))

            // ── Accounts CRUD & Hierarchy (literal /hierarchy BEFORE /{id})
            .service(
                web::scope("/accounts")
                    .route("", web::post().to(create_account).wrap(RequirePermission::new("crm:write")))
                    .route("", web::get().to(list_accounts).wrap(RequirePermission::new("crm:read")))
                    .route("/hierarchy", web::post().to(get_account_hierarchy).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::get().to(get_account).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::patch().to(update_account).wrap(RequirePermission::new("crm:write")))
                    .route("/{id}", web::delete().to(delete_account).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}/preferences", web::put().to(update_account_preferences).wrap(RequirePermission::new("crm:write")))
                    .route("/{id}/hierarchy", web::get().to(get_account_hierarchy).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}/hierarchy-spend", web::get().to(get_account_hierarchy_spend).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}/feed", web::get().to(get_account_feed).wrap(RequirePermission::new("crm:read"))),
            )

            // ── Net Terms CRUD & Limit Adjustments (literal /adjust BEFORE /{id})
            .service(
                web::scope("/net-terms")
                    .route("", web::post().to(create_net_terms).wrap(RequirePermission::new("crm:admin")))
                    .route("", web::get().to(list_net_terms).wrap(RequirePermission::new("crm:read")))
                    .route("/adjust", web::post().to(adjust_net_terms).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}", web::get().to(get_net_terms).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::put().to(update_net_terms).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}", web::patch().to(update_net_terms).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}", web::delete().to(delete_net_terms).wrap(RequirePermission::new("crm:admin"))),
            )

            // ── Wallets CRUD & Credit Grants ───────────────────────────────
            .service(
                web::scope("/wallets")
                    .route("", web::post().to(create_wallet).wrap(RequirePermission::new("crm:admin")))
                    .route("", web::get().to(list_wallets).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::get().to(get_wallet).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::patch().to(update_wallet).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}", web::delete().to(delete_wallet).wrap(RequirePermission::new("crm:admin")))
                    .route("/{id}/credit", web::post().to(issue_wallet_credit).wrap(RequirePermission::new("crm:admin"))),
            )
            .route("/wallet/credit", web::post().to(issue_wallet_credit).wrap(RequirePermission::new("crm:admin")))

            // ── Contract Alerts CRUD ───────────────────────────────────────
            .service(
                web::scope("/contracts")
                    .route("/alerts", web::post().to(create_contract_alert).wrap(RequirePermission::new("crm:write")))
                    .route("/alerts", web::get().to(list_contract_alerts).wrap(RequirePermission::new("crm:read")))
                    .route("/alerts/{id}", web::get().to(get_contract_alert).wrap(RequirePermission::new("crm:read")))
                    .route("/alerts/{id}", web::patch().to(update_contract_alert).wrap(RequirePermission::new("crm:write")))
                    .route("/alerts/{id}", web::delete().to(delete_contract_alert).wrap(RequirePermission::new("crm:admin"))),
            )
            .route("/contract/alert", web::post().to(create_contract_alert).wrap(RequirePermission::new("crm:write")))
            .route("/contract/alerts", web::post().to(create_contract_alert).wrap(RequirePermission::new("crm:write")))
            .route("/contract/alerts", web::get().to(list_contract_alerts).wrap(RequirePermission::new("crm:read")))
            .route("/contract/alerts/{id}", web::get().to(get_contract_alert).wrap(RequirePermission::new("crm:read")))
            .route("/contract/alerts/{id}", web::patch().to(update_contract_alert).wrap(RequirePermission::new("crm:write")))
            .route("/contract/alerts/{id}", web::delete().to(delete_contract_alert).wrap(RequirePermission::new("crm:admin")))

            // ── CRM Bi-Directional Synchronization ─────────────────────────
            .route("/sync/trigger", web::post().to(trigger_crm_sync).wrap(RequirePermission::new("crm:write")))
            .route("/sync/status", web::get().to(get_crm_sync_status).wrap(RequirePermission::new("crm:read")))
            .route("/sync/history", web::get().to(list_crm_sync_history).wrap(RequirePermission::new("crm:read")))
            .route("/sync/history/{id}", web::get().to(get_crm_sync_history_entry).wrap(RequirePermission::new("crm:read")))
            .route("/sync/history/{id}", web::delete().to(delete_crm_sync_history_entry).wrap(RequirePermission::new("crm:admin")))

            // ── CSAT & Feedback Sentiment ──────────────────────────────────
            .route("/csat/analyze", web::post().to(analyze_csat).wrap(RequirePermission::new("crm:write")))
            .route("/csat/results", web::get().to(list_csat_results).wrap(RequirePermission::new("crm:read")))
            .route("/csat/results/{id}", web::get().to(get_csat_result).wrap(RequirePermission::new("crm:read")))
            .route("/csat/results/{id}", web::delete().to(delete_csat_result).wrap(RequirePermission::new("crm:admin")))

            // ── Churn Prediction & Retention ───────────────────────────────
            .route("/churn/predict", web::post().to(predict_churn).wrap(RequirePermission::new("crm:write")))
            .route("/churn/predictions", web::get().to(list_churn_predictions).wrap(RequirePermission::new("crm:read")))
            .route("/churn/predictions/{id}", web::get().to(get_churn_prediction).wrap(RequirePermission::new("crm:read")))
            .route("/churn/predictions/{id}", web::delete().to(delete_churn_prediction).wrap(RequirePermission::new("crm:admin")))

            // ── Account-Based Marketing (ABM) Campaigns ────────────────────
            .route("/abm/engagement", web::get().to(get_abm_engagement).wrap(RequirePermission::new("crm:read")))
            .service(
                web::scope("/abm/campaigns")
                    .route("", web::post().to(create_abm_campaign).wrap(RequirePermission::new("crm:write")))
                    .route("", web::get().to(list_abm_campaigns).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::get().to(get_abm_campaign).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::patch().to(update_abm_campaign).wrap(RequirePermission::new("crm:write")))
                    .route("/{id}", web::delete().to(delete_abm_campaign).wrap(RequirePermission::new("crm:admin"))),
            )

            // ── Omnichannel Cart Recovery ──────────────────────────────────
            .route("/cart/recover", web::post().to(trigger_cart_recovery).wrap(RequirePermission::new("crm:write")))
            .route("/cart/recovery", web::post().to(trigger_cart_recovery).wrap(RequirePermission::new("crm:write")))
            .route("/cart/recovery-jobs", web::get().to(list_cart_recovery_jobs).wrap(RequirePermission::new("crm:read")))
            .route("/cart/recovery-jobs/{id}", web::get().to(get_cart_recovery_job).wrap(RequirePermission::new("crm:read")))
            .route("/cart/recovery-jobs/{id}", web::delete().to(delete_cart_recovery_job).wrap(RequirePermission::new("crm:admin")))

            // ── Restored & Hardened CRM Intelligence Engines ───────────────
            .service(
                web::scope("/intelligence")
                    .route("/score-lead", web::post().to(crate::handlers::crm_intelligence::crm_score_lead).wrap(RequirePermission::new("crm:write")))
                    .route("/calculate-lead-score", web::post().to(crate::handlers::crm_intelligence::crm_calculate_lead_score).wrap(RequirePermission::new("crm:write")))
                    .route("/cart-recovery", web::post().to(crate::handlers::crm_intelligence::crm_trigger_cart_recovery).wrap(RequirePermission::new("crm:write")))
                    .route("/predict-churn", web::post().to(crate::handlers::crm_intelligence::crm_predict_churn).wrap(RequirePermission::new("crm:read")))
                    .route("/contract-alert", web::post().to(crate::handlers::crm_intelligence::crm_setup_contract_alert).wrap(RequirePermission::new("crm:write"))),
            )

            // ── Sales Rep Next-Best-Action Workflow ─────────────────────────
            .route("/reps/next-actions", web::get().to(list_rep_next_actions).wrap(RequirePermission::new("crm:read")))
            .service(
                web::scope("/reps/actions")
                    .route("", web::post().to(create_rep_action).wrap(RequirePermission::new("crm:write")))
                    .route("", web::get().to(list_rep_actions).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::get().to(get_rep_action).wrap(RequirePermission::new("crm:read")))
                    .route("/{id}", web::patch().to(update_rep_action).wrap(RequirePermission::new("crm:write")))
                    .route("/{id}", web::delete().to(delete_rep_action).wrap(RequirePermission::new("crm:admin"))),
            ),
    );
}
