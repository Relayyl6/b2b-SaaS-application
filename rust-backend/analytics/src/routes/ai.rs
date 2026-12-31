//! ============================================================================
//! analytics/src/routes/ai.rs
//!
//! Enterprise Artificial Intelligence, Machine Learning & Forecasting Routes:
//! - Multi-Tier Dynamic & Volume Pricing Engine Endpoints
//! - Time-Series Bayesian Demand & Stockout Forecasting
//! - ML Churn Probability Scoring & Customer Retention Alerts
//! - High-Throughput Fraud Detection & Feature Store CRUD
//! - Vector Semantic Search & Computer Vision Image Scoring
//! - Supply Chain Digital Twin Monte Carlo Simulations
//! - Autonomous Procurement Negotiation & Purchase Order Generation Bots
//! - NLP Support Triage Classification & Automated Category Management
//! - Real-Time Conversational AI Copilot
//!
//! All endpoints enforce Multi-Tenant Isolation & Role-Based Permissions.
//! ============================================================================

#![allow(unused)]

use actix_web::{web, HttpResponse};
use platform::middleware::RequirePermission;
use crate::handlers::ai_domain_handlers::*;
use crate::handlers::dynamic_pricing::get_dynamic_price;
use crate::handlers::lead_scoring::score_lead;
use crate::handlers::procurement_handlers::ai_generate_pos;
use crate::handlers::support_handlers::{
    ai_support_triage,
    create_support_category,
    get_triage_analytics,
    list_support_categories,
};

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/ai")
            // ── Pricing Engine ────────────────────────────────────────────
            .service(
                web::scope("/pricing")
                    // Legacy root POST (body-based dynamic pricing)
                    .route("", web::post().to(get_dynamic_price).wrap(RequirePermission::new("ai:write")))
                    // Pricing Rules CRUD
                    .route("/rules", web::post().to(create_pricing_rule).wrap(RequirePermission::new("ai:write")))
                    .route("/rules", web::get().to(list_pricing_rules).wrap(RequirePermission::new("ai:read")))
                    .route("/rules/{id}", web::get().to(get_pricing_rule).wrap(RequirePermission::new("ai:read")))
                    .route("/rules/{id}", web::patch().to(update_pricing_rule).wrap(RequirePermission::new("ai:write")))
                    .route("/rules/{id}", web::put().to(update_pricing_rule).wrap(RequirePermission::new("ai:write")))
                    .route("/rules/{id}", web::delete().to(delete_pricing_rule).wrap(RequirePermission::new("ai:admin")))
                    // ML compute & latest pricing queries
                    .route("/compute", web::post().to(compute_pricing_action).wrap(RequirePermission::new("ai:write")))
                    .route("/product/{id}/latest", web::get().to(get_latest_product_pricing).wrap(RequirePermission::new("ai:read")))
                    // Volume pricing rules CRUD
                    .route("/volume-rules", web::post().to(create_volume_rule).wrap(RequirePermission::new("ai:write")))
                    .route("/volume-rules", web::get().to(list_volume_rules).wrap(RequirePermission::new("ai:read")))
                    .route("/volume-rules/{id}", web::get().to(get_volume_rule).wrap(RequirePermission::new("ai:read")))
                    .route("/volume-rules/{id}", web::patch().to(update_volume_rule).wrap(RequirePermission::new("ai:write")))
                    .route("/volume-rules/{id}", web::delete().to(delete_volume_rule).wrap(RequirePermission::new("ai:admin")))
                    // Legacy aliases (literal path BEFORE wildcard)
                    .route("/dynamic", web::get().to(list_pricing_rules).wrap(RequirePermission::new("ai:read")))
                    .route("/{recommendation_id}", web::get().to(get_pricing_rule).wrap(RequirePermission::new("ai:read"))),
            )
            // Legacy /ai/dynamic-price alias
            .route("/dynamic-price", web::post().to(get_dynamic_price).wrap(RequirePermission::new("ai:write")))
            // ── Recommendations CRUD ───────────────────────────────────────
            .route("/recommendations", web::post().to(crate::handlers::create_recommendation_config).wrap(RequirePermission::new("ai:write")))
            .route("/recommendations", web::get().to(crate::handlers::list_recommendation_configs).wrap(RequirePermission::new("ai:read")))
            .route("/recommendations/{id}", web::get().to(crate::handlers::get_recommendation_config).wrap(RequirePermission::new("ai:read")))
            .route("/recommendations/{id}", web::patch().to(crate::handlers::update_recommendation_config).wrap(RequirePermission::new("ai:write")))
            .route("/recommendations/{id}", web::delete().to(crate::handlers::delete_recommendation_config).wrap(RequirePermission::new("ai:admin")))
            // ── Demand Forecasting CRUD ───────────────────────────────────
            .route("/demand-forecast", web::post().to(create_demand_forecast).wrap(RequirePermission::new("ai:write")))
            .route("/demand-forecasts", web::get().to(list_demand_forecasts).wrap(RequirePermission::new("ai:read")))
            .route("/demand-forecasts/{id}", web::get().to(get_demand_forecast).wrap(RequirePermission::new("ai:read")))
            .route("/demand-forecasts/{id}", web::patch().to(update_demand_forecast).wrap(RequirePermission::new("ai:write")))
            .route("/demand-forecasts/{id}", web::delete().to(delete_demand_forecast).wrap(RequirePermission::new("ai:admin")))
            // ── Inventory Forecasting CRUD ────────────────────────────────
            .route("/inventory-forecast", web::post().to(create_inventory_forecast).wrap(RequirePermission::new("ai:write")))
            .route("/inventory-forecasts", web::get().to(list_inventory_forecasts).wrap(RequirePermission::new("ai:read")))
            .route("/inventory-forecasts/{id}", web::get().to(get_inventory_forecast).wrap(RequirePermission::new("ai:read")))
            .route("/inventory-forecasts/{id}", web::patch().to(update_inventory_forecast).wrap(RequirePermission::new("ai:write")))
            .route("/inventory-forecasts/{id}", web::delete().to(delete_inventory_forecast).wrap(RequirePermission::new("ai:admin")))
            // ── Churn Risk CRUD ───────────────────────────────────────────
            .route("/churn-risk", web::post().to(create_churn_assessment).wrap(RequirePermission::new("ai:write")))
            .route("/churn-assessments", web::get().to(list_churn_assessments).wrap(RequirePermission::new("ai:read")))
            .route("/churn-assessments/{id}", web::get().to(get_churn_assessment).wrap(RequirePermission::new("ai:read")))
            .route("/churn-assessments/{id}", web::patch().to(update_churn_assessment).wrap(RequirePermission::new("ai:write")))
            .route("/churn-assessments/{id}", web::delete().to(delete_churn_assessment).wrap(RequirePermission::new("ai:admin")))
            // ── Fraud Risk & Features CRUD ────────────────────────────────
            .route("/fraud-risk", web::post().to(evaluate_fraud_risk).wrap(RequirePermission::new("ai:write")))
            .route("/fraud/evaluate", web::post().to(evaluate_fraud_risk).wrap(RequirePermission::new("ai:write"))) // v3 legacy
            .route("/fraud-features", web::post().to(create_fraud_feature).wrap(RequirePermission::new("ai:write")))
            .route("/fraud-features", web::get().to(list_fraud_features).wrap(RequirePermission::new("ai:read")))
            .route("/fraud-features/{id}", web::get().to(get_fraud_feature).wrap(RequirePermission::new("ai:read")))
            .route("/fraud-features/{id}", web::patch().to(update_fraud_feature).wrap(RequirePermission::new("ai:write")))
            .route("/fraud-features/{id}", web::delete().to(delete_fraud_feature).wrap(RequirePermission::new("ai:admin")))
            // ── NLP & Media ───────────────────────────────────────────────
            .route("/semantic-search", web::post().to(execute_semantic_search_ai).wrap(RequirePermission::new("ai:write")))
            .route("/search/semantic", web::get().to(get_semantic_search_ai).wrap(RequirePermission::new("ai:read")))
            .route("/image-quality", web::post().to(evaluate_image_quality).wrap(RequirePermission::new("ai:write")))
            // ── Digital Twin Simulations CRUD ─────────────────────────────
            .route("/digital-twin/simulate", web::post().to(simulate_digital_twin).wrap(RequirePermission::new("ai:write")))
            .route("/digital-twin/simulations", web::get().to(list_digital_twin_simulations).wrap(RequirePermission::new("ai:read")))
            .route("/digital-twin/simulations/{id}", web::get().to(get_digital_twin_simulation).wrap(RequirePermission::new("ai:read")))
            .route("/digital-twin/simulations/{id}", web::patch().to(update_digital_twin_simulation).wrap(RequirePermission::new("ai:write")))
            .route("/digital-twin/simulations/{id}", web::delete().to(delete_digital_twin_simulation).wrap(RequirePermission::new("ai:admin")))
            // ── Specialized Agents ────────────────────────────────────────
            .route("/sales/rfp/parse", web::post().to(parse_sales_rfp).wrap(RequirePermission::new("ai:write")))
            .route("/sales/score-lead", web::post().to(score_lead).wrap(RequirePermission::new("ai:write")))
            .route("/contracts/negotiate", web::post().to(negotiate_contract_action).wrap(RequirePermission::new("ai:write")))
            .route("/marketing/abandonment", web::post().to(evaluate_abandonment_action).wrap(RequirePermission::new("ai:write")))
            .route("/marketing/abandonment-action", web::post().to(evaluate_abandonment_action).wrap(RequirePermission::new("ai:write"))) // legacy
            .route("/abandonment/evaluate", web::post().to(evaluate_abandonment_action).wrap(RequirePermission::new("ai:write")))
            // ── Procurement Bots CRUD ─────────────────────────────────────
            .service(
                web::scope("/procurement/bots")
                    .route("", web::post().to(create_procurement_bot).wrap(RequirePermission::new("ai:write")))
                    .route("", web::get().to(list_procurement_bots).wrap(RequirePermission::new("ai:read")))
                    .route("/configure", web::post().to(configure_procurement_bot).wrap(RequirePermission::new("ai:write")))
                    .route("/generate-pos", web::post().to(ai_generate_pos).wrap(RequirePermission::new("ai:write")))
                    .route("/{id}", web::get().to(get_procurement_bot).wrap(RequirePermission::new("ai:read")))
                    .route("/{id}", web::patch().to(update_procurement_bot).wrap(RequirePermission::new("ai:write")))
                    .route("/{id}", web::delete().to(delete_procurement_bot).wrap(RequirePermission::new("ai:admin"))),
            )
            // ── Support Triage CRUD ───────────────────────────────────────
            .service(
                web::scope("/support")
                    .route("/triage", web::post().to(ai_support_triage).wrap(RequirePermission::new("ai:write")))
                    .route("/analytics", web::get().to(get_triage_analytics).wrap(RequirePermission::new("ai:read")))
                    .route("/category", web::post().to(create_support_category_ai).wrap(RequirePermission::new("ai:write")))
                    .route("/categories", web::post().to(create_support_category_ai).wrap(RequirePermission::new("ai:write")))
                    .route("/categories", web::get().to(list_support_categories_ai).wrap(RequirePermission::new("ai:read")))
                    .route("/categories/{id}", web::get().to(get_support_category_ai).wrap(RequirePermission::new("ai:read")))
                    .route("/categories/{id}", web::patch().to(update_support_category_ai).wrap(RequirePermission::new("ai:write")))
                    .route("/categories/{id}", web::delete().to(delete_support_category_ai).wrap(RequirePermission::new("ai:admin"))),
            )
            // ── Restored & Hardened Operative ML Engines (/api/v1/ai/ml/*) ─
            .service(
                web::scope("/ml")
                    .route("/semantic-search", web::post().to(crate::handlers::ai_ml_engines::ai_semantic_search).wrap(RequirePermission::new("ai:read")))
                    .route("/dynamic-price", web::post().to(crate::handlers::ai_ml_engines::ai_get_dynamic_price).wrap(RequirePermission::new("ai:write")))
                    .route("/inventory-forecast", web::post().to(crate::handlers::ai_ml_engines::ai_get_inventory_forecast).wrap(RequirePermission::new("ai:read")))
                    .route("/fraud-risk", web::post().to(crate::handlers::ai_ml_engines::ai_evaluate_fraud_risk).wrap(RequirePermission::new("ai:write")))
                    .route("/demand-forecast", web::post().to(crate::handlers::ai_ml_engines::ai_get_demand_forecast).wrap(RequirePermission::new("ai:read")))
                    .route("/churn-risk", web::post().to(crate::handlers::ai_ml_engines::ai_get_churn_risk).wrap(RequirePermission::new("ai:read")))
                    .route("/image-quality", web::post().to(crate::handlers::ai_ml_engines::ai_score_image_quality).wrap(RequirePermission::new("ai:write")))
                    .route("/recommendations", web::post().to(crate::handlers::ai_ml_engines::ai_get_recommendations).wrap(RequirePermission::new("ai:read"))),
            )
            // ── Conversational AI Copilot ─────────────────────────────────
            .route("/chat", web::post().to(execute_ai_chat).wrap(RequirePermission::new("ai:write"))),
    );
}
