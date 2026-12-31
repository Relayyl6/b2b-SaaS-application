//! ============================================================================
//! analytics/src/routes/analytics.rs
//!
//! Enterprise Analytics, OLAP Cubes, Views, RFM & LTV Domain Routes:
//! - Multi-Dimensional OLAP Cubes & Rollup Transformations
//! - Real-Time Dashboard Rendering, Custom Layouts & Scheduled Subscriptions
//! - Cost-Aware Distributed SQL Analytics & Zero-Copy Query Engines
//! - Cryptographic Privacy Clean-Room Multiparty Data Queries
//! - RFM (Recency, Frequency, Monetary) Customer Segmentation & Behavioral Clusters
//! - Predictive Lifetime Value (pLTV) Dynamic Cohort Analyses
//! - Streaming Real-Time Active Cart Telemetry & Session Monitoring
//! - Margin Guardrail Optimizations & Real-Time Gross Profit Protections
//! - Machine Learning Anomaly Detection Engines & Automated Outlier Traps
//! - Granular Customer Cohort Retention Matrices & Churn Forewarnings
//! - Cross-Industry B2B Performance & Pricing Benchmarking
//! - Feature Store Registration & Versioned Predictive Machine Learning Vector Caches
//! - Quote-to-Order Conversion Bottleneck Analytics & Win-Rate Trajectories
//! - Relationship Intelligence & Enterprise Expansion Opportunities
//!
//! Complies strictly with Multi-Tenant Row-Level Security (RLS) and ABAC policies.
//! ============================================================================

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::analytics_domain_handlers::*;

/// Configures all routes for the Enterprise Analytics Domain.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/analytics")
            // ── Dashboards CRUD & Subscriptions ────────────────────────────
            .service(
                web::scope("/dashboards")
                    .route("", web::post().to(create_dashboard).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_dashboards).wrap(RequirePermission::new("analytics:read")))
                    .route("/subscribe", web::post().to(subscribe_dashboard).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::get().to(get_dashboard).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_dashboard).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_dashboard).wrap(RequirePermission::new("analytics:admin")))
                    .route("/{id}/subscribe", web::post().to(subscribe_dashboard).wrap(RequirePermission::new("analytics:write"))),
            )

            // ── OLAP Cubes CRUD ────────────────────────────────────────────
            .service(
                web::scope("/cubes")
                    .route("", web::post().to(create_cube).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_cubes).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_cube).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_cube).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_cube).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Data Rollup Transformations CRUD ────────────────────────────
            .service(
                web::scope("/transformations")
                    .route("", web::post().to(create_transformation).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_transformations).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_transformation).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_transformation).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_transformation).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Analytical & Materialized Views CRUD ───────────────────────
            .service(
                web::scope("/views")
                    .route("", web::post().to(create_view).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_views).wrap(RequirePermission::new("analytics:read")))
                    .route("/sales-summary", web::get().to(get_sales_summary_view).wrap(RequirePermission::new("analytics:read")))
                    .route("/deploy", web::post().to(deploy_view).wrap(RequirePermission::new("analytics:admin")))
                    .route("/{id}", web::get().to(get_view).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_view).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_view).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Query Engines & Privacy Clean Rooms ────────────────────────
            .route("/query/adhoc", web::post().to(execute_adhoc_query).wrap(RequirePermission::new("analytics:read")))
            .route("/query/execute", web::post().to(execute_analytics_query).wrap(RequirePermission::new("analytics:read")))
            .route("/query", web::post().to(execute_analytics_query).wrap(RequirePermission::new("analytics:read")))
            .route("/query/cost-aware", web::post().to(execute_cost_aware_query).wrap(RequirePermission::new("analytics:read")))
            .route("/query/zero-copy", web::get().to(get_zero_copy_query).wrap(RequirePermission::new("analytics:read")))
            .route("/clean-room/query", web::post().to(execute_clean_room_query).wrap(RequirePermission::new("analytics:read")))

            // ── Reports CRUD ───────────────────────────────────────────────
            .service(
                web::scope("/reports")
                    .route("/generate", web::post().to(generate_report).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_reports).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_report).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_report).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── RFM Segmentation & Scoring CRUD ────────────────────────────
            .service(
                web::scope("/rfm-clusters")
                    .route("", web::post().to(create_rfm_cluster).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_rfm_clusters).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_rfm_cluster).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_rfm_cluster).wrap(RequirePermission::new("analytics:admin"))),
            )
            .service(
                web::scope("/rfm-scores")
                    .route("", web::post().to(create_rfm_score).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_rfm_scores).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_rfm_score).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_rfm_score).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Predictive LTV Cohorts CRUD ────────────────────────────────
            .service(
                web::scope("/ltv-cohorts")
                    .route("", web::post().to(create_ltv_cohort).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_ltv_cohorts).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_ltv_cohort).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_ltv_cohort).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Streaming Real-Time Active Carts & Sessions ────────────────
            .route("/streams/active-carts", web::get().to(get_active_carts_stream).wrap(RequirePermission::new("analytics:read")))
            .route("/streams/sessions", web::post().to(record_stream_session).wrap(RequirePermission::new("analytics:write")))
            .route("/streams/sessions/{id}", web::delete().to(delete_stream_session).wrap(RequirePermission::new("analytics:admin")))

            // ── Pricing Margins & Guardrail Configs CRUD ───────────────────
            .route("/pricing-margins", web::get().to(get_pricing_margins).wrap(RequirePermission::new("analytics:read")))
            .service(
                web::scope("/pricing-margins/configs")
                    .route("", web::post().to(create_pricing_margin_config).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_pricing_margin_configs).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_pricing_margin_config).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_pricing_margin_config).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_pricing_margin_config).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Anomaly Detection Engines & Rules CRUD ─────────────────────
            .route("/anomaly-detection", web::post().to(detect_anomalies_action).wrap(RequirePermission::new("analytics:write")))
            .service(
                web::scope("/anomaly-detection/rules")
                    .route("", web::post().to(create_anomaly_rule).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_anomaly_rules).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_anomaly_rule).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_anomaly_rule).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_anomaly_rule).wrap(RequirePermission::new("analytics:admin"))),
            )
            .route("/anomalies/active", web::get().to(get_active_anomalies).wrap(RequirePermission::new("analytics:read")))
            .route("/anomalies/gmv", web::get().to(get_gmv_anomalies).wrap(RequirePermission::new("analytics:read")))
            .route("/anomalies", web::get().to(list_anomalies).wrap(RequirePermission::new("analytics:read")))

            // ── Customer Retention Matrices & Configs CRUD ─────────────────
            .route("/retention", web::get().to(get_retention_overview).wrap(RequirePermission::new("analytics:read")))
            .service(
                web::scope("/retention/configs")
                    .route("", web::post().to(create_retention_config).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_retention_configs).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_retention_config).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_retention_config).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_retention_config).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Customer Lifetime Value (CLV) Models & Configs CRUD ────────
            .route("/clv", web::get().to(get_clv_overview).wrap(RequirePermission::new("analytics:read")))
            .service(
                web::scope("/clv/configs")
                    .route("", web::post().to(create_clv_config).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_clv_configs).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_clv_config).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_clv_config).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_clv_config).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Cross-Industry B2B Performance Benchmarks CRUD ─────────────
            .route("/benchmark", web::get().to(get_benchmark_overview).wrap(RequirePermission::new("analytics:read")))
            .service(
                web::scope("/benchmarks")
                    .route("", web::post().to(create_benchmark).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_benchmarks).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_benchmark).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_benchmark).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_benchmark).wrap(RequirePermission::new("analytics:admin"))),
            )
            .route("/insights/benchmark", web::post().to(get_benchmark_overview).wrap(RequirePermission::new("analytics:read")))

            // ── Machine Learning Feature Store CRUD ────────────────────────
            .service(
                web::scope("/ml/features")
                    .route("", web::get().to(list_ml_features).wrap(RequirePermission::new("analytics:read")))
                    .route("", web::post().to(create_ml_feature).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::get().to(get_ml_feature).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::patch().to(update_ml_feature).wrap(RequirePermission::new("analytics:write")))
                    .route("/{id}", web::delete().to(delete_ml_feature).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Analytics Materialization Sync Jobs ────────────────────────
            .route("/sync", web::post().to(trigger_analytics_sync).wrap(RequirePermission::new("analytics:admin")))
            .service(
                web::scope("/sync/jobs")
                    .route("", web::get().to(list_analytics_sync_jobs).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_analytics_sync_job).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_analytics_sync_job).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Predictive Cache Pre-Warming Jobs CRUD ─────────────────────
            .route("/cache-predict", web::post().to(trigger_cache_predict).wrap(RequirePermission::new("analytics:write")))
            .service(
                web::scope("/cache-predict/jobs")
                    .route("", web::get().to(list_cache_predict_jobs).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_cache_predict_job).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_cache_predict_job).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Quote-to-Order Conversion Trajectories CRUD ────────────────
            .service(
                web::scope("/quote-conversions")
                    .route("", web::post().to(create_quote_conversion).wrap(RequirePermission::new("analytics:write")))
                    .route("", web::get().to(list_quote_conversions).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::get().to(get_quote_conversion).wrap(RequirePermission::new("analytics:read")))
                    .route("/{id}", web::delete().to(delete_quote_conversion).wrap(RequirePermission::new("analytics:admin"))),
            )

            // ── Strategic Relationship Intelligence Insights ───────────────
            .route("/insights/relationships/opportunities", web::get().to(get_relationship_opportunities).wrap(RequirePermission::new("analytics:read")))
            .route("/insights/relationships/opportunities", web::post().to(create_relationship_opportunity).wrap(RequirePermission::new("analytics:write"))),
    );
}
