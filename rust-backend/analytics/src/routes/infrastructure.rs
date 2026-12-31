//! ============================================================================
//! analytics/src/routes/infrastructure.rs
//!
//! Enterprise Infrastructure & SRE Domain Routes:
//! - Serverless Compute Functions
//! - Virtual Data Warehouses
//! - Database Shards & Rebalancing
//! - Dynamic Resource Quotas
//! - Transactional Outbox Engine
//! - Change Data Capture (CDC)
//! - Edge Sync Node Synchronization
//! - Multi-Region Active-Active Replication
//! - Edge IoT Devices & Telemetry Fleet
//! - High-Throughput ERP Ingest Pipelines
//! - Autonomous DB Performance Tuning Rules
//! ============================================================================

use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::infrastructure_handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/infrastructure")
            // ── Compute Functions CRUD ─────────────────────────────────────
            .service(
                web::scope("/compute/functions")
                    .route("", web::post().to(create_compute_function).wrap(RequirePermission::new("infra:admin")))
                    .route("", web::get().to(list_compute_functions).wrap(RequirePermission::new("infra:read")))
                    .route("/{id}", web::get().to(get_compute_function).wrap(RequirePermission::new("infra:read")))
                    .route("/{id}", web::patch().to(update_compute_function).wrap(RequirePermission::new("infra:admin")))
                    .route("/{id}", web::delete().to(delete_compute_function).wrap(RequirePermission::new("infra:admin"))),
            )
            // ── Warehouses CRUD ────────────────────────────────────────────
            .service(
                web::scope("/warehouses")
                    .route("", web::post().to(create_warehouse).wrap(RequirePermission::new("infra:admin")))
                    .route("", web::get().to(list_warehouses).wrap(RequirePermission::new("infra:read")))
                    .route("/{id}", web::get().to(get_warehouse).wrap(RequirePermission::new("infra:read")))
                    .route("/{id}", web::patch().to(update_warehouse).wrap(RequirePermission::new("infra:admin")))
                    .route("/{id}", web::delete().to(delete_warehouse).wrap(RequirePermission::new("infra:admin"))),
            )
            .route("/warehouse/provision", web::post().to(provision_warehouse).wrap(RequirePermission::new("infra:admin")))
            // ── Shards CRUD ────────────────────────────────────────────────
            .route("/shards/rebalance", web::post().to(rebalance_shards).wrap(RequirePermission::new("infra:admin")))
            .route("/shards", web::get().to(list_shards).wrap(RequirePermission::new("infra:read")))
            .route("/shards/{id}", web::get().to(get_shard).wrap(RequirePermission::new("infra:read")))
            .route("/shards/{id}", web::delete().to(delete_shard).wrap(RequirePermission::new("infra:admin")))
            // ── Quotas CRUD ────────────────────────────────────────────────
            .route("/quotas", web::post().to(create_quota).wrap(RequirePermission::new("infra:admin")))
            .route("/quotas/current", web::get().to(get_current_quota).wrap(RequirePermission::new("infra:read")))
            .route("/quotas/{id}", web::get().to(get_quota).wrap(RequirePermission::new("infra:read")))
            .route("/quotas/{id}", web::patch().to(update_quota).wrap(RequirePermission::new("infra:admin")))
            .route("/quotas/{id}", web::delete().to(delete_quota).wrap(RequirePermission::new("infra:admin")))
            // ── Outbox Jobs CRUD ───────────────────────────────────────────
            .route("/outbox/metrics", web::get().to(get_outbox_metrics).wrap(RequirePermission::new("infra:read")))
            .route("/outbox/jobs", web::get().to(list_outbox_jobs).wrap(RequirePermission::new("infra:read")))
            .route("/outbox/jobs/{id}", web::get().to(get_outbox_job).wrap(RequirePermission::new("infra:read")))
            .route("/outbox/jobs/{id}", web::delete().to(delete_outbox_job).wrap(RequirePermission::new("infra:admin")))
            // ── CDC Configs CRUD ───────────────────────────────────────────
            .route("/cdc/status", web::get().to(get_cdc_status).wrap(RequirePermission::new("infra:read")))
            .route("/cdc/configs", web::post().to(create_cdc_config).wrap(RequirePermission::new("infra:admin")))
            .route("/cdc/configs", web::get().to(list_cdc_configs).wrap(RequirePermission::new("infra:read")))
            .route("/cdc/configs/{id}", web::get().to(get_cdc_config).wrap(RequirePermission::new("infra:read")))
            .route("/cdc/configs/{id}", web::patch().to(update_cdc_config).wrap(RequirePermission::new("infra:admin")))
            .route("/cdc/configs/{id}", web::delete().to(delete_cdc_config).wrap(RequirePermission::new("infra:admin")))
            // ── Edge Sync Jobs CRUD ────────────────────────────────────────
            .route("/edge/sync", web::post().to(trigger_edge_sync).wrap(RequirePermission::new("infra:write")))
            .route("/edge/sync/jobs", web::get().to(list_edge_sync_jobs).wrap(RequirePermission::new("infra:read")))
            .route("/edge/sync/jobs/{id}", web::get().to(get_edge_sync_job).wrap(RequirePermission::new("infra:read")))
            .route("/edge/sync/jobs/{id}", web::delete().to(delete_edge_sync_job).wrap(RequirePermission::new("infra:admin")))
            // ── Replication Configs CRUD ───────────────────────────────────
            .route("/replication/sync", web::post().to(trigger_replication_sync).wrap(RequirePermission::new("infra:write")))
            .route("/replication/configs", web::post().to(create_replication_config).wrap(RequirePermission::new("infra:admin")))
            .route("/replication/configs", web::get().to(list_replication_configs).wrap(RequirePermission::new("infra:read")))
            .route("/replication/configs/{id}", web::get().to(get_replication_config).wrap(RequirePermission::new("infra:read")))
            .route("/replication/configs/{id}", web::patch().to(update_replication_config).wrap(RequirePermission::new("infra:admin")))
            .route("/replication/configs/{id}", web::delete().to(delete_replication_config).wrap(RequirePermission::new("infra:admin")))
            // ── IoT Devices CRUD ───────────────────────────────────────────
            .route("/iot/telemetry", web::post().to(record_iot_telemetry).wrap(RequirePermission::new("infra:write")))
            .route("/iot/devices", web::post().to(create_iot_device).wrap(RequirePermission::new("infra:admin")))
            .route("/iot/devices", web::get().to(list_iot_devices).wrap(RequirePermission::new("infra:read")))
            .route("/iot/devices/{id}", web::get().to(get_iot_device).wrap(RequirePermission::new("infra:read")))
            .route("/iot/devices/{id}", web::patch().to(update_iot_device).wrap(RequirePermission::new("infra:admin")))
            .route("/iot/devices/{id}", web::delete().to(delete_iot_device).wrap(RequirePermission::new("infra:admin")))
            // ── Ingest Jobs CRUD ───────────────────────────────────────────
            .route("/ingest/erp/inventory", web::post().to(ingest_erp_inventory).wrap(RequirePermission::new("infra:write")))
            .route("/ingest/jobs", web::get().to(list_ingest_jobs).wrap(RequirePermission::new("infra:read")))
            .route("/ingest/jobs/{id}", web::get().to(get_ingest_job).wrap(RequirePermission::new("infra:read")))
            .route("/ingest/jobs/{id}", web::delete().to(delete_ingest_job).wrap(RequirePermission::new("infra:admin")))
            // ── DB Tuning Rules CRUD ───────────────────────────────────────
            .route("/db/tuning-recommendations", web::get().to(get_tuning_recommendations).wrap(RequirePermission::new("infra:read")))
            .route("/db/tuning-rules", web::post().to(create_db_tuning_rule).wrap(RequirePermission::new("infra:admin")))
            .route("/db/tuning-rules", web::get().to(list_db_tuning_rules).wrap(RequirePermission::new("infra:read")))
            .route("/db/tuning-rules/{id}", web::get().to(get_db_tuning_rule).wrap(RequirePermission::new("infra:read")))
            .route("/db/tuning-rules/{id}", web::patch().to(update_db_tuning_rule).wrap(RequirePermission::new("infra:admin")))
            .route("/db/tuning-rules/{id}", web::delete().to(delete_db_tuning_rule).wrap(RequirePermission::new("infra:admin"))),
    );
}
