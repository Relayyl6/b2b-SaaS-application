use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::data_handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/data")
            // ── ETL Pipelines CRUD ─────────────────────────────────────────
            .service(
                web::scope("/etl/pipelines")
                    .route("", web::post().to(data_create_etl_pipeline).wrap(RequirePermission::new("data:admin")))
                    .route("", web::get().to(data_list_etl_pipelines).wrap(RequirePermission::new("data:read")))
                    .route("/{id}", web::get().to(data_get_etl_pipeline).wrap(RequirePermission::new("data:read")))
                    .route("/{id}", web::patch().to(data_update_etl_pipeline).wrap(RequirePermission::new("data:write")))
                    .route("/{id}", web::delete().to(data_delete_etl_pipeline).wrap(RequirePermission::new("data:admin")))
                    .route("/{id}/run", web::post().to(data_run_etl_pipeline).wrap(RequirePermission::new("data:write")))
                    .route("/{id}/routing-rules", web::put().to(data_update_pipeline_routing_rules).wrap(RequirePermission::new("data:admin"))),
            )
            // Legacy unparameterized ETL aliases
            .route("/etl/run", web::post().to(data_run_etl_pipeline_legacy).wrap(RequirePermission::new("data:write")))
            .route("/etl/routing-rules", web::put().to(data_update_pipeline_routing_rules_legacy).wrap(RequirePermission::new("data:admin")))
            // ── Events Schema CRUD ─────────────────────────────────────────
            .service(
                web::scope("/events/schema")
                    .route("", web::post().to(data_create_event_schema).wrap(RequirePermission::new("data:admin")))
                    .route("", web::get().to(data_list_event_schemas).wrap(RequirePermission::new("data:read")))
                    .route("/{id}", web::get().to(data_get_event_schema).wrap(RequirePermission::new("data:read")))
                    .route("/{id}", web::patch().to(data_update_event_schema).wrap(RequirePermission::new("data:admin")))
                    .route("/{id}", web::delete().to(data_delete_event_schema).wrap(RequirePermission::new("data:admin"))),
            )
            // ── Schema Registry CRUD ───────────────────────────────────────
            .route("/schemas", web::post().to(data_create_schema).wrap(RequirePermission::new("data:admin")))
            .route("/schemas", web::get().to(data_list_schemas).wrap(RequirePermission::new("data:read")))
            .route("/schemas/{id}", web::get().to(data_get_schema).wrap(RequirePermission::new("data:read")))
            .route("/schemas/{id}", web::patch().to(data_update_schema).wrap(RequirePermission::new("data:admin")))
            .route("/schemas/{id}", web::delete().to(data_delete_schema).wrap(RequirePermission::new("data:admin")))
            .route("/schema/infer", web::post().to(data_infer_schema).wrap(RequirePermission::new("data:read")))
            .route("/schema/evolve", web::post().to(data_evolve_schema).wrap(RequirePermission::new("data:admin")))
            // ── Segments CRUD (literal paths BEFORE /{id}) ──────────────────
            .service(
                web::scope("/segments")
                    .route("", web::post().to(data_create_segment).wrap(RequirePermission::new("data:write")))
                    .route("", web::get().to(data_list_segments).wrap(RequirePermission::new("data:read")))
                    .route("/clickstream", web::post().to(data_evaluate_clickstream_segment).wrap(RequirePermission::new("data:write")))
                    .route("/evaluate", web::post().to(data_evaluate_segment).wrap(RequirePermission::new("data:write")))
                    .route("/{id}", web::get().to(data_get_segment).wrap(RequirePermission::new("data:read")))
                    .route("/{id}", web::patch().to(data_update_segment).wrap(RequirePermission::new("data:write")))
                    .route("/{id}", web::delete().to(data_delete_segment).wrap(RequirePermission::new("data:admin"))),
            )
            // ── Exports & Data Lake ────────────────────────────────────────
            .route("/exports/flight", web::post().to(data_export_flight).wrap(RequirePermission::new("data:write")))
            .route("/exports/parquet", web::post().to(data_export_parquet).wrap(RequirePermission::new("data:write")))
            .route("/datalake/export", web::post().to(data_datalake_export).wrap(RequirePermission::new("data:write")))
            .route("/datalake/exports", web::get().to(data_list_datalake_exports).wrap(RequirePermission::new("data:read")))
            .route("/datalake/exports/{id}", web::get().to(data_get_datalake_export).wrap(RequirePermission::new("data:read")))
            .route("/datalake/exports/{id}", web::delete().to(data_delete_datalake_export).wrap(RequirePermission::new("data:admin")))
            .route("/downloads/invoices.parquet", web::get().to(data_download_parquet).wrap(RequirePermission::new("data:read")))
            .route("/invoices.parquet", web::get().to(data_download_parquet).wrap(RequirePermission::new("data:read")))
            // ── Events Ingest ──────────────────────────────────────────────
            .route("/events/ingest", web::post().to(data_ingest_events).wrap(RequirePermission::new("data:write")))
            // ── Lineage + Rules CRUD (literal /rules BEFORE /{field}) ───────
            .route("/lineage", web::post().to(data_get_lineage).wrap(RequirePermission::new("data:read")))
            .route("/lineage", web::get().to(data_get_lineage).wrap(RequirePermission::new("data:read")))
            .route("/lineage/rules", web::post().to(data_create_lineage_rule).wrap(RequirePermission::new("data:admin")))
            .route("/lineage/rules", web::get().to(data_list_lineage_rules).wrap(RequirePermission::new("data:read")))
            .route("/lineage/rules/{id}", web::get().to(data_get_lineage_rule).wrap(RequirePermission::new("data:read")))
            .route("/lineage/rules/{id}", web::patch().to(data_update_lineage_rule).wrap(RequirePermission::new("data:admin")))
            .route("/lineage/rules/{id}", web::delete().to(data_delete_lineage_rule).wrap(RequirePermission::new("data:admin")))
            .route("/lineage/{field}", web::get().to(data_get_field_lineage).wrap(RequirePermission::new("data:read")))
            // ── Cleanse Jobs CRUD ──────────────────────────────────────────
            .route("/cleanse", web::post().to(data_create_cleanse_job).wrap(RequirePermission::new("data:admin")))
            .route("/cleanse/jobs", web::get().to(data_list_cleanse_jobs).wrap(RequirePermission::new("data:read")))
            .route("/cleanse/jobs/{id}", web::get().to(data_get_cleanse_job).wrap(RequirePermission::new("data:read")))
            .route("/cleanse/jobs/{id}", web::delete().to(data_delete_cleanse_job).wrap(RequirePermission::new("data:admin")))
            // ── Tokens CRUD ────────────────────────────────────────────────
            .route("/tokenize", web::post().to(data_tokenize_payload).wrap(RequirePermission::new("data:write")))
            .route("/tokens", web::get().to(data_list_tokens).wrap(RequirePermission::new("data:read")))
            .route("/tokens/{id}", web::get().to(data_get_token).wrap(RequirePermission::new("data:read")))
            .route("/tokens/{id}", web::delete().to(data_delete_token).wrap(RequirePermission::new("data:admin")))
            // ── Archive Jobs CRUD ──────────────────────────────────────────
            .route("/archive", web::post().to(data_create_archive_job).wrap(RequirePermission::new("data:admin")))
            .route("/archive/jobs", web::get().to(data_list_archive_jobs).wrap(RequirePermission::new("data:read")))
            .route("/archive/jobs/{id}", web::get().to(data_get_archive_job).wrap(RequirePermission::new("data:read")))
            .route("/archive/jobs/{id}", web::delete().to(data_delete_archive_job).wrap(RequirePermission::new("data:admin")))
            // ── Data Quality Scans CRUD ────────────────────────────────────
            .route("/data-quality/scan", web::post().to(data_create_data_quality_scan).wrap(RequirePermission::new("data:write")))
            .route("/data-quality/scans", web::get().to(data_list_data_quality_scans).wrap(RequirePermission::new("data:read")))
            .route("/data-quality/scans/{id}", web::get().to(data_get_data_quality_scan).wrap(RequirePermission::new("data:read")))
            .route("/data-quality/scans/{id}", web::delete().to(data_delete_data_quality_scan).wrap(RequirePermission::new("data:admin")))
            // ── Federated Queries CRUD ─────────────────────────────────────
            .route("/federated-query", web::post().to(data_create_federated_query).wrap(RequirePermission::new("data:write")))
            .route("/federation/query", web::post().to(data_create_federated_query).wrap(RequirePermission::new("data:write")))
            .route("/federated-queries", web::post().to(data_create_federated_query).wrap(RequirePermission::new("data:write")))
            .route("/federated-queries", web::get().to(data_list_federated_queries).wrap(RequirePermission::new("data:read")))
            .route("/federated-queries/{id}", web::get().to(data_get_federated_query).wrap(RequirePermission::new("data:read")))
            .route("/federated-queries/{id}", web::patch().to(data_update_federated_query).wrap(RequirePermission::new("data:write")))
            .route("/federated-queries/{id}", web::delete().to(data_delete_federated_query).wrap(RequirePermission::new("data:admin")))
            // ── Anomalies CRUD ─────────────────────────────────────────────
            .route("/anomalies", web::post().to(data_create_anomaly_detector).wrap(RequirePermission::new("data:write")))
            .route("/anomalies", web::get().to(data_list_anomalies).wrap(RequirePermission::new("data:read")))
            .route("/anomalies/{id}", web::get().to(data_get_anomaly).wrap(RequirePermission::new("data:read")))
            .route("/anomalies/{id}", web::delete().to(data_delete_anomaly).wrap(RequirePermission::new("data:admin"))),
    );
}
