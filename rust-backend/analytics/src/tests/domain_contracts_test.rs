//! ============================================================================
//! analytics/src/tests/domain_contracts_test.rs
//!
//! Official Independent QA & API Contract Verification Test Suite
//!
//! Vetting contracts, serialization/deserialization, and domain invariants across:
//! 1. Data Engineering Domain (ETL pipelines, Schema registry, Lake exports, Segments)
//! 2. B2B Commerce Workflows Domain (Orders, Quotes, Replenishments, Credit-terms)
//! 3. Infrastructure & SRE Domain (Compute functions, Warehouses, Quotas, Outbox, CDC)
//! 4. Security & Compliance Domain (Retention, Masking, Vault tokens, Identity, Residency)
//! ============================================================================

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use chrono::{TimeZone, Utc};
    use rust_decimal::Decimal;
    use serde_json::{json, Value};
    use uuid::Uuid;

    use crate::handlers::commerce_handlers::*;
    use crate::handlers::rfq_handlers::*;

    // ========================================================================
    // 0. BUSINESS LOGIC INVARIANT CHECKERS
    // ========================================================================

    fn validate_email(email: &str) -> Result<(), &'static str> {
        let trimmed = email.trim();
        if trimmed.contains('@') && trimmed.contains('.') && !trimmed.starts_with('@') && !trimmed.ends_with('.') {
            Ok(())
        } else {
            Err("Invalid email format")
        }
    }

    // ── Data Engineering Invariants ─────────────────────────────────────────

    fn check_create_etl_pipeline_invariants(req: &CreateEtlPipelineRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Pipeline name cannot be empty");
        }
        if req.source.trim().is_empty() || req.destination.trim().is_empty() {
            return Err("Source and destination endpoints must be defined");
        }
        if req.source.trim().eq_ignore_ascii_case(req.destination.trim()) {
            return Err("Source and destination endpoints cannot be identical");
        }
        if let Some(batch) = req.batch_size {
            if batch <= 0 || batch > 1_000_000 {
                return Err("Batch size must be between 1 and 1,000,000");
            }
        }
        Ok(())
    }

    fn check_update_etl_pipeline_invariants(req: &UpdateEtlPipelineRequest) -> Result<(), &'static str> {
        if let Some(ref name) = req.name {
            if name.trim().is_empty() {
                return Err("Updated pipeline name cannot be empty");
            }
        }
        if let Some(batch) = req.batch_size {
            if batch <= 0 || batch > 1_000_000 {
                return Err("Updated batch size must be between 1 and 1,000,000");
            }
        }
        if let Some(ref status) = req.status {
            let valid = ["ready", "running", "paused", "failed", "completed"];
            if !valid.contains(&status.to_lowercase().as_str()) {
                return Err("Invalid ETL pipeline status");
            }
        }
        Ok(())
    }

    fn check_create_schema_registry_invariants(req: &CreateSchemaRegistryRequest) -> Result<(), &'static str> {
        if req.entity_name.trim().is_empty() {
            return Err("Schema entity name cannot be empty");
        }
        if req.fields.is_empty() {
            return Err("Schema fields definition cannot be empty");
        }
        if let Some(ref mode) = req.compatibility_mode {
            let valid = ["backward", "forward", "full", "none"];
            if !valid.contains(&mode.to_lowercase().as_str()) {
                return Err("Invalid schema compatibility mode");
            }
        }
        Ok(())
    }

    fn check_evolve_schema_invariants(req: &EvolveSchemaRequest) -> Result<(), &'static str> {
        if req.schema_id.trim().is_empty() {
            return Err("Schema ID cannot be empty");
        }
        if req.new_fields.is_empty() {
            return Err("New fields definition cannot be empty");
        }
        Ok(())
    }

    fn check_flight_export_invariants(req: &FlightExportRequest) -> Result<(), &'static str> {
        if req.query.trim().is_empty() {
            return Err("Flight export query cannot be empty");
        }
        Ok(())
    }

    fn check_parquet_export_invariants(req: &ParquetExportRequest) -> Result<(), &'static str> {
        if req.dataset.trim().is_empty() {
            return Err("Parquet export dataset cannot be empty");
        }
        if let Some(ref comp) = req.compression {
            let valid = ["snappy", "gzip", "zstd", "none", "lz4"];
            if !valid.contains(&comp.to_lowercase().as_str()) {
                return Err("Unsupported parquet compression format");
            }
        }
        Ok(())
    }

    fn check_create_segment_invariants(req: &CreateSegmentRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Segment name cannot be empty");
        }
        if !req.criteria.is_object() {
            return Err("Segment criteria must be a valid JSON object");
        }
        Ok(())
    }

    fn check_clickstream_event_invariants(req: &ClickstreamEventRequest) -> Result<(), &'static str> {
        if req.session_id.trim().is_empty() {
            return Err("Clickstream session ID cannot be empty");
        }
        if req.event_type.trim().is_empty() {
            return Err("Clickstream event type cannot be empty");
        }
        if req.path.trim().is_empty() {
            return Err("Clickstream path cannot be empty");
        }
        Ok(())
    }

    fn check_evaluate_segment_invariants(req: &EvaluateSegmentRequest) -> Result<(), &'static str> {
        if req.segment_id.trim().is_empty() {
            return Err("Segment ID cannot be empty");
        }
        if req.user_id.is_none() && req.account_id.is_none() {
            return Err("Either user_id or account_id must be provided for evaluation");
        }
        Ok(())
    }

    fn check_lineage_rule_invariants(req: &CreateLineageRuleRequest) -> Result<(), &'static str> {
        if req.source_table.trim().is_empty() || req.target_table.trim().is_empty() {
            return Err("Source and target tables cannot be empty");
        }
        if req.source_table.trim().eq_ignore_ascii_case(req.target_table.trim()) {
            return Err("Source and target tables cannot be identical");
        }
        if req.transformation_logic.trim().is_empty() {
            return Err("Transformation logic cannot be empty");
        }
        Ok(())
    }

    fn check_cleanse_job_invariants(req: &CreateCleanseJobRequest) -> Result<(), &'static str> {
        if req.target_table.trim().is_empty() {
            return Err("Cleanse target table cannot be empty");
        }
        if req.rules.is_empty() {
            return Err("Cleanse rules cannot be empty");
        }
        Ok(())
    }

    fn check_tokenize_invariants(req: &TokenizeRequest) -> Result<(), &'static str> {
        if req.pii_fields.is_empty() {
            return Err("Tokenize PII fields list cannot be empty");
        }
        Ok(())
    }

    fn check_archive_job_invariants(req: &ArchiveJobRequest) -> Result<(), &'static str> {
        if req.table_name.trim().is_empty() {
            return Err("Archive table name cannot be empty");
        }
        if req.retention_days <= 0 {
            return Err("Archive retention days must be strictly positive");
        }
        Ok(())
    }

    fn check_anomaly_detection_invariants(req: &AnomalyDetectionRequest) -> Result<(), &'static str> {
        if req.metric_name.trim().is_empty() {
            return Err("Metric name cannot be empty");
        }
        if let Some(sens) = req.sensitivity {
            if !(0.0..=1.0).contains(&sens) {
                return Err("Sensitivity must be between 0.0 and 1.0");
            }
        }
        Ok(())
    }

    // ── B2B Commerce Workflows Invariants ───────────────────────────────────

    fn check_order_item_invariants(item: &OrderItem) -> Result<(), &'static str> {
        if item.sku.trim().is_empty() {
            return Err("Order item SKU cannot be empty");
        }
        if item.name.trim().is_empty() {
            return Err("Order item name cannot be empty");
        }
        if item.quantity <= 0 {
            return Err("Order item quantity must be strictly positive");
        }
        if item.unit_price < Decimal::ZERO {
            return Err("Unit price cannot be negative");
        }
        let expected_total = item.unit_price * Decimal::from(item.quantity);
        if item.line_total != expected_total {
            return Err("Order item line_total must equal unit_price * quantity");
        }
        if let Some(rate) = item.tax_rate {
            if !(0.0..=100.0).contains(&rate) {
                return Err("Tax rate must be between 0.0 and 100.0 percent");
            }
        }
        Ok(())
    }

    fn check_create_order_invariants(req: &CreateOrderPayload) -> Result<(), &'static str> {
        if req.buyer_id.trim().is_empty() {
            return Err("Order buyer ID cannot be empty");
        }
        if req.line_items.is_empty() {
            return Err("Order line items cannot be empty");
        }
        for item in &req.line_items {
            check_order_item_invariants(item)?;
        }
        Ok(())
    }

    fn check_update_order_invariants(req: &UpdateOrderPayload) -> Result<(), &'static str> {
        if let Some(ref st) = req.status {
            let valid = ["draft", "pending_approval", "approved", "processing", "fulfilled", "cancelled", "refunded"];
            if !valid.contains(&st.to_lowercase().as_str()) {
                return Err("Invalid order lifecycle status");
            }
        }
        Ok(())
    }

    fn check_quote_item_invariants(item: &QuoteItem) -> Result<(), &'static str> {
        if item.sku.trim().is_empty() {
            return Err("Quote item SKU cannot be empty");
        }
        if item.quantity <= 0 {
            return Err("Quote item quantity must be strictly positive");
        }
        if item.unit_price < Decimal::ZERO {
            return Err("Unit price cannot be negative");
        }
        let expected = item.unit_price * Decimal::from(item.quantity);
        if item.total_price != expected {
            return Err("Quote item total_price must equal unit_price * quantity");
        }
        Ok(())
    }

    fn check_negotiate_quote_invariants(req: &NegotiateQuotePayload) -> Result<(), &'static str> {
        if req.counter_price <= Decimal::ZERO {
            return Err("Negotiation counter price must be strictly positive");
        }
        if req.reason.trim().is_empty() {
            return Err("Negotiation reason cannot be empty");
        }
        Ok(())
    }

    fn check_create_replenishment_invariants(req: &CreateReplenishmentPayload) -> Result<(), &'static str> {
        if req.buyer_id.trim().is_empty() {
            return Err("Replenishment buyer ID cannot be empty");
        }
        if req.product_id.trim().is_empty() {
            return Err("Replenishment product ID cannot be empty");
        }
        if req.quantity <= 0 {
            return Err("Replenishment quantity must be strictly positive");
        }
        if req.frequency_days <= 0 || req.frequency_days > 365 {
            return Err("Replenishment frequency must be between 1 and 365 days");
        }
        Ok(())
    }

    fn check_adjust_credit_terms_invariants(req: &AdjustCreditTermsPayload) -> Result<(), &'static str> {
        if req.buyer_id.trim().is_empty() {
            return Err("Buyer ID cannot be empty");
        }
        if let Some(lim) = req.credit_limit {
            if lim < Decimal::ZERO {
                return Err("Credit limit cannot be negative");
            }
        }
        if let Some(terms) = req.payment_terms_days {
            if terms <= 0 || terms > 365 {
                return Err("Payment terms must be between 1 and 365 days");
            }
        }
        if let Some(ref st) = req.status {
            let valid = ["active", "suspended", "under_review", "revoked"];
            if !valid.contains(&st.to_lowercase().as_str()) {
                return Err("Invalid credit terms status");
            }
        }
        Ok(())
    }

    fn check_create_blanket_order_invariants(req: &CreateBlanketOrderPayload) -> Result<(), &'static str> {
        if req.buyer_id.trim().is_empty() {
            return Err("Blanket order buyer ID cannot be empty");
        }
        if req.total_committed_amount <= Decimal::ZERO {
            return Err("Total committed amount must be strictly positive");
        }
        if req.start_date >= req.end_date {
            return Err("Start date must be strictly before end date");
        }
        Ok(())
    }

    fn check_drawdown_blanket_order_invariants(req: &DrawdownBlanketOrderPayload) -> Result<(), &'static str> {
        if req.drawdown_amount <= Decimal::ZERO {
            return Err("Drawdown amount must be strictly positive");
        }
        if req.order_reference.trim().is_empty() {
            return Err("Order reference cannot be empty");
        }
        Ok(())
    }

    fn check_create_ledger_entry_invariants(req: &CreateLedgerEntryPayload) -> Result<(), &'static str> {
        if req.account_code.trim().is_empty() {
            return Err("Ledger account code cannot be empty");
        }
        let et = req.entry_type.to_lowercase();
        if et != "debit" && et != "credit" {
            return Err("Ledger entry type must be either 'debit' or 'credit'");
        }
        if req.amount <= Decimal::ZERO {
            return Err("Ledger entry amount must be strictly positive");
        }
        if req.reference_id.trim().is_empty() {
            return Err("Ledger reference ID cannot be empty");
        }
        Ok(())
    }

    fn check_calculate_tax_invariants(req: &CalculateTaxPayload) -> Result<(), &'static str> {
        if req.jurisdiction.trim().is_empty() {
            return Err("Tax jurisdiction cannot be empty");
        }
        if req.category.trim().is_empty() {
            return Err("Product category cannot be empty");
        }
        if req.subtotal < Decimal::ZERO {
            return Err("Tax subtotal cannot be negative");
        }
        Ok(())
    }

    fn check_create_tax_rule_invariants(req: &CreateTaxRulePayload) -> Result<(), &'static str> {
        if req.jurisdiction.trim().is_empty() {
            return Err("Tax rule jurisdiction cannot be empty");
        }
        if req.category.trim().is_empty() {
            return Err("Tax rule category cannot be empty");
        }
        if !(0.0..=100.0).contains(&req.rate_pct) {
            return Err("Tax rule rate percentage must be between 0.0 and 100.0");
        }
        Ok(())
    }

    // ── Infrastructure & SRE Invariants ─────────────────────────────────────

    fn check_create_function_invariants(req: &CreateFunctionPayload) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Function name cannot be empty");
        }
        if req.code_location.trim().is_empty() {
            return Err("Function code location cannot be empty");
        }
        if let Some(mem) = req.memory_mb {
            if !(128..=10240).contains(&mem) {
                return Err("Function memory must be between 128MB and 10240MB");
            }
        }
        if let Some(timeout) = req.timeout_sec {
            if !(1..=900).contains(&timeout) {
                return Err("Function timeout must be between 1 and 900 seconds");
            }
        }
        if let Some(ref rt) = req.runtime {
            let valid = ["nodejs20", "nodejs18", "python311", "python312", "rust", "golang121"];
            if !valid.contains(&rt.to_lowercase().as_str()) {
                return Err("Unsupported function runtime");
            }
        }
        Ok(())
    }

    fn check_create_warehouse_invariants(req: &CreateWarehousePayload) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Warehouse name cannot be empty");
        }
        if let Some(clusters) = req.cluster_count {
            if !(1..=64).contains(&clusters) {
                return Err("Warehouse cluster count must be between 1 and 64");
            }
        }
        if let Some(mins) = req.auto_suspend_mins {
            if !(0..=1440).contains(&mins) {
                return Err("Auto-suspend minutes must be between 0 and 1440");
            }
        }
        if let Some(ref tier) = req.capacity_tier {
            let valid = ["standard_small", "standard_medium", "standard_large", "enterprise_xl"];
            if !valid.contains(&tier.to_lowercase().as_str()) {
                return Err("Invalid warehouse capacity tier");
            }
        }
        Ok(())
    }

    fn check_create_quota_invariants(req: &CreateQuotaPayload) -> Result<(), &'static str> {
        if req.resource_name.trim().is_empty() {
            return Err("Resource name cannot be empty");
        }
        if req.limit_value < 0 {
            return Err("Quota limit value cannot be negative");
        }
        if let Some(ref period) = req.reset_period {
            let valid = ["daily", "weekly", "monthly", "annual"];
            if !valid.contains(&period.to_lowercase().as_str()) {
                return Err("Invalid quota reset period");
            }
        }
        Ok(())
    }

    fn check_update_quota_invariants(req: &UpdateQuotaPayload) -> Result<(), &'static str> {
        if let Some(lim) = req.limit_value {
            if lim < 0 {
                return Err("Quota limit value cannot be negative");
            }
        }
        if let Some(usage) = req.current_usage {
            if usage < 0 {
                return Err("Current quota usage cannot be negative");
            }
        }
        Ok(())
    }

    fn check_create_cdc_config_invariants(req: &CreateCdcConfigPayload) -> Result<(), &'static str> {
        if req.table_name.trim().is_empty() {
            return Err("CDC table name cannot be empty");
        }
        if req.destination_topic.trim().is_empty() {
            return Err("CDC destination topic cannot be empty");
        }
        if let Some(ref mode) = req.capture_mode {
            let valid = ["all", "keys_only", "updated_columns", "full_row"];
            if !valid.contains(&mode.to_lowercase().as_str()) {
                return Err("Invalid CDC capture mode");
            }
        }
        Ok(())
    }

    fn check_create_replication_config_invariants(req: &CreateReplicationConfigPayload) -> Result<(), &'static str> {
        if req.source_region.trim().is_empty() || req.target_region.trim().is_empty() {
            return Err("Source and target regions cannot be empty");
        }
        if req.source_region.trim().eq_ignore_ascii_case(req.target_region.trim()) {
            return Err("Source and target regions cannot be identical");
        }
        if let Some(lag) = req.lag_tolerance_ms {
            if lag <= 0 {
                return Err("Lag tolerance must be strictly positive");
            }
        }
        Ok(())
    }

    fn check_trigger_edge_sync_invariants(req: &TriggerEdgeSyncPayload) -> Result<(), &'static str> {
        if req.edge_node_id.trim().is_empty() {
            return Err("Edge node ID cannot be empty");
        }
        if req.sync_target.trim().is_empty() {
            return Err("Sync target cannot be empty");
        }
        if let Some(ref dir) = req.direction {
            let valid = ["upstream", "downstream", "bidirectional"];
            if !valid.contains(&dir.to_lowercase().as_str()) {
                return Err("Invalid edge sync direction");
            }
        }
        Ok(())
    }

    fn check_create_iot_device_invariants(req: &CreateIotDevicePayload) -> Result<(), &'static str> {
        if req.device_type.trim().is_empty() {
            return Err("IoT device type cannot be empty");
        }
        let mac = req.mac_address.trim();
        if mac.len() < 12 || (!mac.contains(':') && !mac.contains('-')) {
            return Err("Invalid MAC address format");
        }
        if let Some(sec) = req.telemetry_interval_sec {
            if sec <= 0 || sec > 86400 {
                return Err("Telemetry interval must be between 1 and 86400 seconds");
            }
        }
        Ok(())
    }

    fn check_record_iot_telemetry_invariants(req: &RecordIotTelemetryPayload) -> Result<(), &'static str> {
        if req.device_id.trim().is_empty() {
            return Err("Device ID cannot be empty");
        }
        if let Some(bat) = req.battery_pct {
            if !(0.0..=100.0).contains(&bat) {
                return Err("Battery percentage must be between 0.0 and 100.0");
            }
        }
        Ok(())
    }

    fn check_ingest_erp_inventory_invariants(req: &IngestErpInventoryPayload) -> Result<(), &'static str> {
        if req.source_system.trim().is_empty() {
            return Err("ERP source system cannot be empty");
        }
        if req.batch_id.trim().is_empty() {
            return Err("ERP batch ID cannot be empty");
        }
        if req.records.is_empty() {
            return Err("ERP records batch cannot be empty");
        }
        Ok(())
    }

    fn check_create_db_tuning_rule_invariants(req: &CreateDbTuningRulePayload) -> Result<(), &'static str> {
        if req.metric_target.trim().is_empty() {
            return Err("Metric target cannot be empty");
        }
        if req.threshold <= 0.0 {
            return Err("Tuning threshold must be strictly positive");
        }
        if req.action_script.trim().is_empty() {
            return Err("Action script cannot be empty");
        }
        Ok(())
    }

    // ── Security & Compliance Invariants ────────────────────────────────────

    fn check_create_retention_policy_invariants(req: &CreateRetentionPolicyPayload) -> Result<(), &'static str> {
        if req.policy_name.trim().is_empty() {
            return Err("Retention policy name cannot be empty");
        }
        if req.target_table.trim().is_empty() {
            return Err("Target table cannot be empty");
        }
        if req.retention_days <= 0 {
            return Err("Retention days must be strictly positive");
        }
        if let Some(ref act) = req.action_type {
            let valid = ["archive", "purge", "anonymize"];
            if !valid.contains(&act.to_lowercase().as_str()) {
                return Err("Invalid retention action type");
            }
        }
        Ok(())
    }

    fn check_trigger_masking_job_invariants(req: &TriggerMaskingJobPayload) -> Result<(), &'static str> {
        if req.table_name.trim().is_empty() {
            return Err("Masking table name cannot be empty");
        }
        if req.column_name.trim().is_empty() {
            return Err("Masking column name cannot be empty");
        }
        if let Some(ref rule) = req.masking_rule {
            let valid = ["hash_sha256", "redact_full", "mask_email", "mask_phone", "tokenize", "pseudonymize"];
            if !valid.contains(&rule.to_lowercase().as_str()) {
                return Err("Invalid masking rule");
            }
        }
        Ok(())
    }

    fn check_create_vault_token_invariants(req: &CreateVaultTokenPayload) -> Result<(), &'static str> {
        if req.data.is_null() {
            return Err("Vault token payload data cannot be null");
        }
        if let Some(ttl) = req.ttl_seconds {
            if !(1..=2592000).contains(&ttl) {
                return Err("Vault token TTL must be between 1 and 2,592,000 seconds");
            }
        }
        if let Some(ref tt) = req.token_type {
            let valid = ["ephemeral", "renewable", "service", "delegated"];
            if !valid.contains(&tt.to_lowercase().as_str()) {
                return Err("Invalid vault token type");
            }
        }
        Ok(())
    }

    fn check_resolve_identity_invariants(req: &ResolveIdentityPayload) -> Result<(), &'static str> {
        if req.primary_identifier.trim().is_empty() {
            return Err("Primary identifier cannot be empty");
        }
        if let Some(ref it) = req.identity_type {
            let valid = ["email", "phone", "uuid", "external_id", "device_id"];
            if !valid.contains(&it.to_lowercase().as_str()) {
                return Err("Invalid identity type");
            }
            if it.to_lowercase() == "email" {
                validate_email(&req.primary_identifier)?;
            }
        }
        Ok(())
    }

    fn check_resolve_cdp_invariants(req: &ResolveCdpPayload) -> Result<(), &'static str> {
        if req.external_id.trim().is_empty() {
            return Err("CDP external ID cannot be empty");
        }
        if let Some(ref cs) = req.consent_status {
            let valid = ["granted", "denied", "pending"];
            if !valid.contains(&cs.to_lowercase().as_str()) {
                return Err("Invalid CDP consent status");
            }
        }
        Ok(())
    }

    fn check_create_residency_policy_invariants(req: &CreateResidencyPolicyPayload) -> Result<(), &'static str> {
        if req.region.trim().is_empty() {
            return Err("Residency region cannot be empty");
        }
        if req.allowed_jurisdictions.is_empty() {
            return Err("Allowed jurisdictions list cannot be empty");
        }
        if let Some(ref dc) = req.data_classification {
            let valid = ["public", "internal", "confidential", "restricted", "sovereign"];
            if !valid.contains(&dc.to_lowercase().as_str()) {
                return Err("Invalid data classification");
            }
        }
        Ok(())
    }

    fn check_create_encryption_column_invariants(req: &CreateEncryptionColumnPayload) -> Result<(), &'static str> {
        if req.table.trim().is_empty() || req.column.trim().is_empty() {
            return Err("Table and column names cannot be empty");
        }
        if let Some(ref alg) = req.algorithm {
            let valid = ["AES-256-GCM", "XChaCha20-Poly1305", "AES-128-GCM"];
            if !valid.contains(&alg.as_str()) {
                return Err("Unsupported encryption algorithm");
            }
        }
        Ok(())
    }

    // ========================================================================
    // 1. DATA ENGINEERING DOMAIN CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_etl_pipeline_serialization_and_defaults() {
        let raw = json!({
            "name": "Clickstream to Snowflake Ingest",
            "source": "kafka://prod-events-topic",
            "destination": "snowflake://analytics_db/public/events",
            "schedule": "0 */10 * * * *",
            "batch_size": 10000,
            "routing_rules": [
                {"filter": "event_type == 'checkout'", "route": "urgent_queue"}
            ]
        });

        let req: CreateEtlPipelineRequest = serde_json::from_value(raw).expect("Failed to deserialize CreateEtlPipelineRequest");
        assert_eq!(req.name, "Clickstream to Snowflake Ingest");
        assert_eq!(req.source, "kafka://prod-events-topic");
        assert_eq!(req.destination, "snowflake://analytics_db/public/events");
        assert_eq!(req.schedule, Some("0 */10 * * * *".to_string()));
        assert_eq!(req.batch_size, Some(10000));
        assert!(req.routing_rules.is_some());
        assert_eq!(req.routing_rules.as_ref().unwrap().len(), 1);

        assert!(check_create_etl_pipeline_invariants(&req).is_ok());
    }

    #[test]
    fn test_create_etl_pipeline_minimal_deserialization() {
        let raw = json!({
            "name": "Postgres CDC Sync",
            "source": "postgresql://pg_primary/orders",
            "destination": "s3://lake-bucket/orders"
        });

        let req: CreateEtlPipelineRequest = serde_json::from_value(raw).expect("Minimal pipeline deserialization failed");
        assert_eq!(req.name, "Postgres CDC Sync");
        assert_eq!(req.schedule, None);
        assert_eq!(req.batch_size, None);
        assert_eq!(req.routing_rules, None);

        assert!(check_create_etl_pipeline_invariants(&req).is_ok());
    }

    #[test]
    fn test_create_etl_pipeline_invariant_violations() {
        // Empty name
        let req1 = CreateEtlPipelineRequest {
            name: "   ".into(),
            source: "kafka://in".into(),
            destination: "s3://out".into(),
            schedule: None,
            batch_size: Some(1000),
            routing_rules: None,
        };
        assert_eq!(check_create_etl_pipeline_invariants(&req1), Err("Pipeline name cannot be empty"));

        // Identical source and destination
        let req2 = CreateEtlPipelineRequest {
            name: "Loop Pipe".into(),
            source: "kafka://same-topic".into(),
            destination: "kafka://same-topic".into(),
            schedule: None,
            batch_size: Some(500),
            routing_rules: None,
        };
        assert_eq!(check_create_etl_pipeline_invariants(&req2), Err("Source and destination endpoints cannot be identical"));

        // Invalid batch size
        let req3 = CreateEtlPipelineRequest {
            name: "Excessive Batch".into(),
            source: "src://1".into(),
            destination: "dst://2".into(),
            schedule: None,
            batch_size: Some(2_000_000),
            routing_rules: None,
        };
        assert_eq!(check_create_etl_pipeline_invariants(&req3), Err("Batch size must be between 1 and 1,000,000"));
    }

    #[test]
    fn test_etl_pipeline_response_and_update_contract() {
        let created_at = Utc.with_ymd_and_hms(2026, 9, 20, 10, 0, 0).unwrap();
        let res = EtlPipelineResponse {
            id: "pipe_a1b2c3d4".into(),
            name: "Inventory Sync".into(),
            source: "erp://wms/inventory".into(),
            destination: "pg://analytics/inventory".into(),
            schedule: Some("0 0 * * * *".into()),
            batch_size: 5000,
            status: "ready".into(),
            last_run_status: Some("success".into()),
            created_at,
        };

        let val = serde_json::to_value(&res).expect("Failed to serialize EtlPipelineResponse");
        assert_eq!(val["id"], "pipe_a1b2c3d4");
        assert_eq!(val["status"], "ready");
        assert_eq!(val["batch_size"], 5000);

        let update_req = UpdateEtlPipelineRequest {
            name: Some("Inventory Sync v2".into()),
            schedule: Some("0 */30 * * * *".into()),
            batch_size: Some(8000),
            status: Some("running".into()),
        };
        assert!(check_update_etl_pipeline_invariants(&update_req).is_ok());

        let invalid_update = UpdateEtlPipelineRequest {
            name: None,
            schedule: None,
            batch_size: None,
            status: Some("unsupported_state".into()),
        };
        assert_eq!(check_update_etl_pipeline_invariants(&invalid_update), Err("Invalid ETL pipeline status"));
    }

    #[test]
    fn test_schema_registry_and_evolution_contracts() {
        let raw = json!({
            "entity_name": "B2BInvoice",
            "fields": [
                {"name": "invoice_id", "type": "string", "nullable": false},
                {"name": "amount_cents", "type": "integer", "nullable": false},
                {"name": "tax_cents", "type": "integer", "nullable": true}
            ],
            "compatibility_mode": "backward"
        });

        let req: CreateSchemaRegistryRequest = serde_json::from_value(raw).expect("Deserialization failed");
        assert_eq!(req.entity_name, "B2BInvoice");
        assert_eq!(req.fields.len(), 3);
        assert_eq!(req.compatibility_mode, Some("backward".to_string()));
        assert!(check_create_schema_registry_invariants(&req).is_ok());

        // Evolve schema
        let evolve_raw = json!({
            "schema_id": "sch_inv_v1",
            "new_fields": [
                {"name": "discount_cents", "type": "integer", "nullable": true}
            ]
        });
        let evolve_req: EvolveSchemaRequest = serde_json::from_value(evolve_raw).expect("Evolve deserialization failed");
        assert_eq!(evolve_req.schema_id, "sch_inv_v1");
        assert_eq!(evolve_req.new_fields.len(), 1);
        assert!(check_evolve_schema_invariants(&evolve_req).is_ok());

        // Infer schema
        let infer_req: InferSchemaRequest = serde_json::from_value(json!({
            "sample_payload": {"id": "123", "score": 98.6}
        })).expect("Infer deserialization failed");
        assert!(infer_req.sample_payload.is_object());
    }

    #[test]
    fn test_lake_export_flight_and_parquet_contracts() {
        let flight_req: FlightExportRequest = serde_json::from_value(json!({
            "query": "SELECT * FROM timeseries_ledger WHERE year = 2026",
            "destination_table": "external_flight_sink"
        })).expect("Flight export deserialization failed");
        assert!(check_flight_export_invariants(&flight_req).is_ok());

        let parquet_req: ParquetExportRequest = serde_json::from_value(json!({
            "dataset": "b2b_sales_q3",
            "compression": "zstd"
        })).expect("Parquet export deserialization failed");
        assert!(check_parquet_export_invariants(&parquet_req).is_ok());

        let invalid_parquet = ParquetExportRequest {
            dataset: "my_data".into(),
            compression: Some("unsupported_comp".into()),
        };
        assert_eq!(check_parquet_export_invariants(&invalid_parquet), Err("Unsupported parquet compression format"));
    }

    #[test]
    fn test_segments_and_clickstream_contracts() {
        let seg_req: CreateSegmentRequest = serde_json::from_value(json!({
            "name": "High Volume Tier 1 Wholesalers",
            "description": "Accounts purchasing over $500K annually",
            "criteria": {
                "annual_spend_gt": 500000,
                "tier": "enterprise"
            }
        })).expect("Segment deserialization failed");
        assert!(check_create_segment_invariants(&seg_req).is_ok());

        // Clickstream event
        let click_req: ClickstreamEventRequest = serde_json::from_value(json!({
            "session_id": "sess_9001",
            "event_type": "view_rfq_details",
            "path": "/procurement/rfqs/rfq_888",
            "payload": {"referrer": "email_campaign"}
        })).expect("Clickstream deserialization failed");
        assert!(check_clickstream_event_invariants(&click_req).is_ok());

        // Evaluate segment requires user or account
        let eval_req: EvaluateSegmentRequest = serde_json::from_value(json!({
            "segment_id": "seg_123",
            "account_id": "acc_global_corp"
        })).expect("Evaluate deserialization failed");
        assert!(check_evaluate_segment_invariants(&eval_req).is_ok());

        let eval_invalid = EvaluateSegmentRequest {
            segment_id: "seg_123".into(),
            user_id: None,
            account_id: None,
        };
        assert_eq!(check_evaluate_segment_invariants(&eval_invalid), Err("Either user_id or account_id must be provided for evaluation"));
    }

    #[test]
    fn test_data_lineage_and_cleanse_contracts() {
        let lineage_req: CreateLineageRuleRequest = serde_json::from_value(json!({
            "source_table": "raw_erp_invoices",
            "target_table": "curated_invoices",
            "transformation_logic": "SELECT id, UPPER(vendor), amount * 1.05 FROM raw_erp_invoices"
        })).expect("Lineage rule deserialization failed");
        assert!(check_lineage_rule_invariants(&lineage_req).is_ok());

        let cleanse_req: CreateCleanseJobRequest = serde_json::from_value(json!({
            "target_table": "crm_contacts",
            "rules": [
                {"field": "email", "action": "trim_and_lowercase"},
                {"field": "phone", "action": "e164_normalize"}
            ]
        })).expect("Cleanse job deserialization failed");
        assert!(check_cleanse_job_invariants(&cleanse_req).is_ok());

        let token_req: TokenizeRequest = serde_json::from_value(json!({
            "payload": {"card_number": "4111222233334444", "cvv": "123"},
            "pii_fields": ["card_number", "cvv"]
        })).expect("Tokenize deserialization failed");
        assert!(check_tokenize_invariants(&token_req).is_ok());
    }

    #[test]
    fn test_archive_and_anomaly_contracts() {
        let arch_req: ArchiveJobRequest = serde_json::from_value(json!({
            "table_name": "raw_clickstream_logs",
            "retention_days": 180
        })).expect("Archive deserialization failed");
        assert!(check_archive_job_invariants(&arch_req).is_ok());

        let anom_req: AnomalyDetectionRequest = serde_json::from_value(json!({
            "metric_name": "order_checkout_dropoff_rate",
            "sensitivity": 0.95
        })).expect("Anomaly deserialization failed");
        assert!(check_anomaly_detection_invariants(&anom_req).is_ok());

        let invalid_anom = AnomalyDetectionRequest {
            metric_name: "test_metric".into(),
            sensitivity: Some(1.5),
        };
        assert_eq!(check_anomaly_detection_invariants(&invalid_anom), Err("Sensitivity must be between 0.0 and 1.0"));
    }

    // ========================================================================
    // 2. B2B COMMERCE WORKFLOWS DOMAIN CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_order_item_math_and_serialization() {
        let raw = json!({
            "sku": "SKU-TITANIUM-ROD-10MM",
            "name": "Grade 5 Titanium Bar 10mm",
            "quantity": 50,
            "unit_price": "24.50",
            "line_total": "1225.00",
            "tax_rate": 8.25
        });

        let item: OrderItem = serde_json::from_value(raw).expect("OrderItem deserialization failed");
        assert_eq!(item.sku, "SKU-TITANIUM-ROD-10MM");
        assert_eq!(item.quantity, 50);
        assert_eq!(item.unit_price, Decimal::from_str("24.50").unwrap());
        assert_eq!(item.line_total, Decimal::from_str("1225.00").unwrap());
        assert_eq!(item.tax_rate, Some(8.25));

        assert!(check_order_item_invariants(&item).is_ok());

        // Invariant mismatch in line_total math
        let corrupted_item = OrderItem {
            sku: "SKU-1".into(),
            name: "Item 1".into(),
            quantity: 10,
            unit_price: Decimal::from(15),
            line_total: Decimal::from(200), // Expected 150
            tax_rate: None,
        };
        assert_eq!(check_order_item_invariants(&corrupted_item), Err("Order item line_total must equal unit_price * quantity"));
    }

    #[test]
    fn test_create_order_payload_and_invariants() {
        let raw = json!({
            "buyer_id": "buyer_corp_7701",
            "supplier_id": "supp_industrial_metals",
            "currency": "USD",
            "line_items": [
                {
                    "sku": "COPPER-COIL-400",
                    "name": "Industrial Copper Coil 400m",
                    "quantity": 5,
                    "unit_price": "310.00",
                    "line_total": "1550.00"
                }
            ],
            "shipping_address": {
                "street": "100 Industrial Parkway",
                "city": "Cleveland",
                "state": "OH",
                "zip": "44101"
            },
            "billing_address": {
                "street": "100 Industrial Parkway",
                "city": "Cleveland",
                "state": "OH",
                "zip": "44101"
            },
            "metadata": {
                "po_number": "PO-2026-X8910"
            }
        });

        let payload: CreateOrderPayload = serde_json::from_value(raw).expect("CreateOrderPayload deserialization failed");
        assert_eq!(payload.buyer_id, "buyer_corp_7701");
        assert_eq!(payload.line_items.len(), 1);
        assert!(check_create_order_invariants(&payload).is_ok());

        let empty_items_order = CreateOrderPayload {
            buyer_id: "buyer_1".into(),
            supplier_id: None,
            currency: Some("USD".into()),
            line_items: vec![],
            shipping_address: None,
            billing_address: None,
            metadata: None,
        };
        assert_eq!(check_create_order_invariants(&empty_items_order), Err("Order line items cannot be empty"));
    }

    #[test]
    fn test_update_order_status_lifecycle_invariants() {
        let valid_update = UpdateOrderPayload {
            status: Some("approved".into()),
            shipping_status: Some("processing".into()),
            payment_status: Some("authorized".into()),
            metadata: Some(json!({"approved_by": "vp_operations"})),
        };
        assert!(check_update_order_invariants(&valid_update).is_ok());

        let invalid_update = UpdateOrderPayload {
            status: Some("unknown_state".into()),
            shipping_status: None,
            payment_status: None,
            metadata: None,
        };
        assert_eq!(check_update_order_invariants(&invalid_update), Err("Invalid order lifecycle status"));
    }

    #[test]
    fn test_quote_record_and_negotiation_contracts() {
        let created_at = Utc.with_ymd_and_hms(2026, 9, 21, 14, 0, 0).unwrap();
        let valid_until = Utc.with_ymd_and_hms(2026, 10, 21, 14, 0, 0).unwrap();

        let quote = QuoteRecord {
            id: "quot_9901".into(),
            tenant_id: Uuid::new_v4(),
            rfq_id: Some("rfq_4401".into()),
            supplier_id: "supp_tech_foundry".into(),
            buyer_id: "buyer_aerospace".into(),
            status: "submitted".into(),
            currency: "USD".into(),
            total_amount: Decimal::from_str("5400.00").unwrap(),
            items: vec![
                QuoteItem {
                    sku: "AERO-VALVE-01".into(),
                    description: Some("Pressure release valve".into()),
                    quantity: 12,
                    unit_price: Decimal::from_str("450.00").unwrap(),
                    total_price: Decimal::from_str("5400.00").unwrap(),
                }
            ],
            notes: Some("Volume discount applied at 10%".into()),
            valid_until,
            created_at,
            updated_at: created_at,
        };

        let val = serde_json::to_value(&quote).expect("QuoteRecord serialization failed");
        assert_eq!(val["id"], "quot_9901");
        assert_eq!(val["total_amount"], "5400.00");
        assert!(check_quote_item_invariants(&quote.items[0]).is_ok());

        // Negotiation contract
        let neg_raw = json!({
            "counter_price": "4950.00",
            "reason": "Competitor quote received with lower unit price",
            "target_delivery_date": "2026-11-15T00:00:00Z"
        });
        let neg_payload: NegotiateQuotePayload = serde_json::from_value(neg_raw).expect("NegotiateQuotePayload deserialization failed");
        assert_eq!(neg_payload.counter_price, Decimal::from_str("4950.00").unwrap());
        assert!(check_negotiate_quote_invariants(&neg_payload).is_ok());

        let invalid_neg = NegotiateQuotePayload {
            counter_price: Decimal::ZERO,
            reason: "Free request".into(),
            target_delivery_date: None,
        };
        assert_eq!(check_negotiate_quote_invariants(&invalid_neg), Err("Negotiation counter price must be strictly positive"));
    }

    #[test]
    fn test_rfq_status_state_machine_transitions() {
        // Valid transitions
        assert!(RfqStatus::Draft.can_transition_to(&RfqStatus::Submitted));
        assert!(RfqStatus::Draft.can_transition_to(&RfqStatus::Cancelled));
        assert!(RfqStatus::Submitted.can_transition_to(&RfqStatus::Approved));
        assert!(RfqStatus::Submitted.can_transition_to(&RfqStatus::Rejected));
        assert!(RfqStatus::Approved.can_transition_to(&RfqStatus::Quoted));
        assert!(RfqStatus::Quoted.can_transition_to(&RfqStatus::Accepted));
        assert!(RfqStatus::Quoted.can_transition_to(&RfqStatus::Rejected));

        // Invalid transitions
        assert!(!RfqStatus::Draft.can_transition_to(&RfqStatus::Accepted));
        assert!(!RfqStatus::Quoted.can_transition_to(&RfqStatus::Draft));
        assert!(!RfqStatus::Cancelled.can_transition_to(&RfqStatus::Submitted));
        assert!(!RfqStatus::Accepted.can_transition_to(&RfqStatus::Rejected));

        // Parsing
        assert_eq!(RfqStatus::from_str("draft").unwrap(), RfqStatus::Draft);
        assert_eq!(RfqStatus::from_str("submitted").unwrap(), RfqStatus::Submitted);
        assert!(RfqStatus::from_str("invalid_status").is_err());
    }

    #[test]
    fn test_replenishment_and_credit_terms_contracts() {
        let repl_raw = json!({
            "buyer_id": "buyer_logistics_hub",
            "product_id": "prod_thermal_labels",
            "quantity": 200,
            "frequency_days": 14,
            "metadata": {"auto_charge": true}
        });
        let repl_payload: CreateReplenishmentPayload = serde_json::from_value(repl_raw).expect("CreateReplenishmentPayload failed");
        assert_eq!(repl_payload.frequency_days, 14);
        assert!(check_create_replenishment_invariants(&repl_payload).is_ok());

        let invalid_repl = CreateReplenishmentPayload {
            buyer_id: "buyer_1".into(),
            product_id: "prod_1".into(),
            quantity: 0, // Invalid quantity
            frequency_days: 14,
            start_date: None,
            metadata: None,
        };
        assert_eq!(check_create_replenishment_invariants(&invalid_repl), Err("Replenishment quantity must be strictly positive"));

        // Credit terms adjustment
        let credit_raw = json!({
            "buyer_id": "buyer_heavy_equip",
            "credit_limit": "250000.00",
            "payment_terms_days": 60,
            "status": "active"
        });
        let credit_payload: AdjustCreditTermsPayload = serde_json::from_value(credit_raw).expect("AdjustCreditTermsPayload failed");
        assert_eq!(credit_payload.credit_limit, Some(Decimal::from_str("250000.00").unwrap()));
        assert_eq!(credit_payload.payment_terms_days, Some(60));
        assert!(check_adjust_credit_terms_invariants(&credit_payload).is_ok());
    }

    #[test]
    fn test_blanket_orders_and_ledger_contracts() {
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let end = Utc.with_ymd_and_hms(2026, 12, 31, 23, 59, 59).unwrap();

        let blanket = CreateBlanketOrderPayload {
            buyer_id: "buyer_auto_parts".into(),
            total_committed_amount: Decimal::from_str("1000000.00").unwrap(),
            currency: Some("USD".into()),
            start_date: start,
            end_date: end,
            metadata: Some(json!({"annual_contract_id": "AC-2026-AP"})),
        };
        assert!(check_create_blanket_order_invariants(&blanket).is_ok());

        // Inverted dates failure
        let corrupted_blanket = CreateBlanketOrderPayload {
            buyer_id: "buyer_auto_parts".into(),
            total_committed_amount: Decimal::from_str("100000.00").unwrap(),
            currency: Some("USD".into()),
            start_date: end,
            end_date: start,
            metadata: None,
        };
        assert_eq!(check_create_blanket_order_invariants(&corrupted_blanket), Err("Start date must be strictly before end date"));

        // Drawdown
        let drawdown = DrawdownBlanketOrderPayload {
            drawdown_amount: Decimal::from_str("45000.00").unwrap(),
            order_reference: "PO-RELEASE-001".into(),
            notes: Some("Initial Q1 delivery release".into()),
        };
        assert!(check_drawdown_blanket_order_invariants(&drawdown).is_ok());

        // Double-entry ledger
        let ledger_entry = CreateLedgerEntryPayload {
            account_code: "2100-ACCOUNTS-PAYABLE".into(),
            entry_type: "credit".into(),
            amount: Decimal::from_str("45000.00").unwrap(),
            currency: Some("USD".into()),
            reference_type: "blanket_drawdown".into(),
            reference_id: "drw_9911".into(),
            notes: Some("Releasing escrow for vendor supply".into()),
        };
        assert!(check_create_ledger_entry_invariants(&ledger_entry).is_ok());
    }

    #[test]
    fn test_dynamic_tax_and_checkout_saga_contracts() {
        let tax_calc = CalculateTaxPayload {
            jurisdiction: "US-CA".into(),
            subtotal: Decimal::from_str("1250.00").unwrap(),
            category: "electronics".into(),
            customer_vat_id: None,
        };
        assert!(check_calculate_tax_invariants(&tax_calc).is_ok());

        let tax_rule = CreateTaxRulePayload {
            jurisdiction: "EU-DE".into(),
            category: "saas_subscription".into(),
            rate_pct: 19.0,
            is_active: Some(true),
            rules: Some(json!({"exemption_allowed": true})),
        };
        assert!(check_create_tax_rule_invariants(&tax_rule).is_ok());

        let saga_payload: StartCheckoutSagaPayload = serde_json::from_value(json!({
            "order_id": "ord_8820",
            "buyer_id": "buyer_11",
            "payment_token": "tok_visa_4242",
            "reserve_stock": true,
            "apply_tax": true,
            "client_ip": "198.51.100.42"
        })).expect("StartCheckoutSagaPayload failed");
        assert_eq!(saga_payload.order_id, "ord_8820");
        assert!(saga_payload.reserve_stock);
    }

    // ========================================================================
    // 3. INFRASTRUCTURE & SRE DOMAIN CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_compute_functions_contracts_and_bounds() {
        let raw = json!({
            "name": "pdf_invoice_generator",
            "runtime": "nodejs20",
            "handler": "src/index.exportPdf",
            "code_location": "s3://infra-functions/pdf_invoice_generator_v1.zip",
            "memory_mb": 1024,
            "timeout_sec": 60,
            "environment_vars": {
                "FONT_DIR": "/var/fonts",
                "RENDER_ENGINE": "typst"
            }
        });

        let fn_payload: CreateFunctionPayload = serde_json::from_value(raw).expect("CreateFunctionPayload failed");
        assert_eq!(fn_payload.name, "pdf_invoice_generator");
        assert_eq!(fn_payload.runtime, Some("nodejs20".into()));
        assert_eq!(fn_payload.memory_mb, Some(1024));
        assert_eq!(fn_payload.timeout_sec, Some(60));
        assert!(check_create_function_invariants(&fn_payload).is_ok());

        // Memory out of bounds (128MB .. 10240MB)
        let invalid_mem = CreateFunctionPayload {
            name: "oversized_fn".into(),
            runtime: Some("rust".into()),
            handler: None,
            code_location: "s3://code".into(),
            memory_mb: Some(32768), // Exceeds 10GB limit
            timeout_sec: Some(30),
            environment_vars: None,
        };
        assert_eq!(check_create_function_invariants(&invalid_mem), Err("Function memory must be between 128MB and 10240MB"));

        // Timeout out of bounds (1s .. 900s)
        let invalid_timeout = CreateFunctionPayload {
            name: "infinite_fn".into(),
            runtime: Some("python311".into()),
            handler: None,
            code_location: "s3://code".into(),
            memory_mb: Some(512),
            timeout_sec: Some(3600), // Exceeds 900s limit
            environment_vars: None,
        };
        assert_eq!(check_create_function_invariants(&invalid_timeout), Err("Function timeout must be between 1 and 900 seconds"));
    }

    #[test]
    fn test_virtual_warehouse_contracts_and_capacity_tiers() {
        let wh_raw = json!({
            "name": "bi_reporting_wh",
            "region": "us-east-1",
            "capacity_tier": "standard_medium",
            "auto_suspend_mins": 10,
            "cluster_count": 4
        });

        let wh_payload: CreateWarehousePayload = serde_json::from_value(wh_raw).expect("CreateWarehousePayload failed");
        assert_eq!(wh_payload.name, "bi_reporting_wh");
        assert_eq!(wh_payload.capacity_tier, Some("standard_medium".into()));
        assert_eq!(wh_payload.cluster_count, Some(4));
        assert!(check_create_warehouse_invariants(&wh_payload).is_ok());

        let invalid_wh = CreateWarehousePayload {
            name: "bad_wh".into(),
            region: None,
            capacity_tier: Some("hyper_ultra_tier".into()),
            auto_suspend_mins: Some(15),
            cluster_count: Some(2),
        };
        assert_eq!(check_create_warehouse_invariants(&invalid_wh), Err("Invalid warehouse capacity tier"));
    }

    #[test]
    fn test_resource_quotas_contracts_and_reset_periods() {
        let quota_raw = json!({
            "resource_name": "monthly_api_calls",
            "limit_value": 5000000,
            "reset_period": "monthly"
        });

        let quota_payload: CreateQuotaPayload = serde_json::from_value(quota_raw).expect("CreateQuotaPayload failed");
        assert_eq!(quota_payload.limit_value, 5000000);
        assert!(check_create_quota_invariants(&quota_payload).is_ok());

        // Negative usage update rejection
        let invalid_update = UpdateQuotaPayload {
            limit_value: Some(10000),
            current_usage: Some(-500),
            status: Some("active".into()),
        };
        assert_eq!(check_update_quota_invariants(&invalid_update), Err("Current quota usage cannot be negative"));
    }

    #[test]
    fn test_change_data_capture_and_edge_sync_contracts() {
        let cdc_raw = json!({
            "table_name": "commerce_orders",
            "destination_topic": "cdc.orders.v1",
            "capture_mode": "full_row",
            "is_active": true
        });

        let cdc_payload: CreateCdcConfigPayload = serde_json::from_value(cdc_raw).expect("CreateCdcConfigPayload failed");
        assert_eq!(cdc_payload.table_name, "commerce_orders");
        assert_eq!(cdc_payload.capture_mode, Some("full_row".into()));
        assert!(check_create_cdc_config_invariants(&cdc_payload).is_ok());

        // Edge sync trigger
        let sync_raw = json!({
            "edge_node_id": "pos_terminal_frankfurt_09",
            "sync_target": "central_inventory_hub",
            "direction": "bidirectional"
        });
        let sync_payload: TriggerEdgeSyncPayload = serde_json::from_value(sync_raw).expect("TriggerEdgeSyncPayload failed");
        assert_eq!(sync_payload.edge_node_id, "pos_terminal_frankfurt_09");
        assert!(check_trigger_edge_sync_invariants(&sync_payload).is_ok());

        let invalid_sync = TriggerEdgeSyncPayload {
            edge_node_id: "node_1".into(),
            sync_target: "target_1".into(),
            direction: Some("sideways".into()),
        };
        assert_eq!(check_trigger_edge_sync_invariants(&invalid_sync), Err("Invalid edge sync direction"));
    }

    #[test]
    fn test_multi_region_replication_and_shards() {
        let repl_raw = json!({
            "source_region": "us-east-1",
            "target_region": "eu-central-1",
            "lag_tolerance_ms": 250,
            "mode": "active-active"
        });
        let repl_payload: CreateReplicationConfigPayload = serde_json::from_value(repl_raw).expect("CreateReplicationConfigPayload failed");
        assert_eq!(repl_payload.lag_tolerance_ms, Some(250));
        assert!(check_create_replication_config_invariants(&repl_payload).is_ok());

        // Same source and target failure
        let same_region = CreateReplicationConfigPayload {
            source_region: "us-west-2".into(),
            target_region: "us-west-2".into(),
            lag_tolerance_ms: Some(100),
            mode: Some("active-standby".into()),
        };
        assert_eq!(check_create_replication_config_invariants(&same_region), Err("Source and target regions cannot be identical"));

        // Shard rebalance
        let shard_rebal: RebalanceShardsPayload = serde_json::from_value(json!({
            "target_node_id": "db_node_europe_03",
            "max_records_per_shard": 1000000,
            "dry_run": false
        })).expect("RebalanceShardsPayload failed");
        assert_eq!(shard_rebal.max_records_per_shard, Some(1000000));
    }

    #[test]
    fn test_iot_telemetry_and_erp_ingest_contracts() {
        let iot_raw = json!({
            "device_type": "rfid_warehouse_scanner",
            "mac_address": "00:1B:44:11:3A:B7",
            "firmware_version": "2.4.1",
            "telemetry_interval_sec": 30,
            "metadata": {"aisle": "C-12", "zone": "cold_storage"}
        });
        let iot_dev: CreateIotDevicePayload = serde_json::from_value(iot_raw).expect("CreateIotDevicePayload failed");
        assert_eq!(iot_dev.device_type, "rfid_warehouse_scanner");
        assert!(check_create_iot_device_invariants(&iot_dev).is_ok());

        let telem_raw = json!({
            "device_id": "dev_rfid_9901",
            "metrics": {"tags_read": 1420, "temperature_celsius": -18.5},
            "battery_pct": 87.5,
            "signal_strength_dbm": -62
        });
        let telem_payload: RecordIotTelemetryPayload = serde_json::from_value(telem_raw).expect("RecordIotTelemetryPayload failed");
        assert_eq!(telem_payload.battery_pct, Some(87.5));
        assert!(check_record_iot_telemetry_invariants(&telem_payload).is_ok());

        // ERP Batch Ingest
        let erp_raw = json!({
            "source_system": "SAP_S4HANA",
            "batch_id": "BATCH_20261125_001",
            "records": [
                {"material_id": "MAT_001", "stock_units": 4500},
                {"material_id": "MAT_002", "stock_units": 820}
            ]
        });
        let erp_payload: IngestErpInventoryPayload = serde_json::from_value(erp_raw).expect("IngestErpInventoryPayload failed");
        assert_eq!(erp_payload.records.len(), 2);
        assert!(check_ingest_erp_inventory_invariants(&erp_payload).is_ok());

        // DB Tuning rule
        let tuning_rule = CreateDbTuningRulePayload {
            metric_target: "p99_read_latency_ms".into(),
            threshold: 150.0,
            action_script: "CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_temp ON orders (created_at DESC)".into(),
            is_active: Some(true),
        };
        assert!(check_create_db_tuning_rule_invariants(&tuning_rule).is_ok());
    }

    // ========================================================================
    // 4. SECURITY & COMPLIANCE DOMAIN CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_compliance_retention_policy_contracts() {
        let ret_raw = json!({
            "policy_name": "GDPR 7-Year Accounting Data Preservation",
            "target_table": "commerce_double_entry_ledger",
            "retention_days": 2555,
            "action_type": "archive"
        });

        let ret_payload: CreateRetentionPolicyPayload = serde_json::from_value(ret_raw).expect("CreateRetentionPolicyPayload failed");
        assert_eq!(ret_payload.policy_name, "GDPR 7-Year Accounting Data Preservation");
        assert_eq!(ret_payload.retention_days, 2555);
        assert_eq!(ret_payload.action_type, Some("archive".into()));
        assert!(check_create_retention_policy_invariants(&ret_payload).is_ok());

        let invalid_ret = CreateRetentionPolicyPayload {
            policy_name: "Negative Days".into(),
            target_table: "orders".into(),
            retention_days: -30,
            action_type: Some("archive".into()),
        };
        assert_eq!(check_create_retention_policy_invariants(&invalid_ret), Err("Retention days must be strictly positive"));

        let update_ret = UpdateRetentionPolicyPayload {
            retention_days: Some(3650),
            action_type: Some("purge".into()),
            is_active: Some(true),
        };
        let update_val = serde_json::to_value(&update_ret).expect("UpdateRetentionPolicyPayload failed");
        assert_eq!(update_val["retention_days"], 3650);
        assert_eq!(update_val["action_type"], "purge");
    }

    #[test]
    fn test_masking_jobs_and_column_encryption_contracts() {
        let mask_raw = json!({
            "table_name": "users_read_model",
            "column_name": "ssn_tax_id",
            "masking_rule": "hash_sha256"
        });

        let mask_payload: TriggerMaskingJobPayload = serde_json::from_value(mask_raw).expect("TriggerMaskingJobPayload failed");
        assert_eq!(mask_payload.masking_rule, Some("hash_sha256".into()));
        assert!(check_trigger_masking_job_invariants(&mask_payload).is_ok());

        let invalid_mask = TriggerMaskingJobPayload {
            table_name: "users".into(),
            column_name: "email".into(),
            masking_rule: Some("unsupported_hasher".into()),
        };
        assert_eq!(check_trigger_masking_job_invariants(&invalid_mask), Err("Invalid masking rule"));

        // Column encryption
        let enc_raw = json!({
            "table": "security_vault_tokens",
            "column": "token_secret",
            "algorithm": "AES-256-GCM"
        });
        let enc_payload: CreateEncryptionColumnPayload = serde_json::from_value(enc_raw).expect("CreateEncryptionColumnPayload failed");
        assert_eq!(enc_payload.algorithm, Some("AES-256-GCM".into()));
        assert!(check_create_encryption_column_invariants(&enc_payload).is_ok());
    }

    #[test]
    fn test_vault_tokens_contracts_and_ttl_invariants() {
        let vault_raw = json!({
            "data": {
                "stripe_secret_key": "sk_live_encrypted_value",
                "webhook_signing_secret": "whsec_sample"
            },
            "ttl_seconds": 3600,
            "token_type": "ephemeral"
        });

        let vault_payload: CreateVaultTokenPayload = serde_json::from_value(vault_raw).expect("CreateVaultTokenPayload failed");
        assert_eq!(vault_payload.ttl_seconds, Some(3600));
        assert_eq!(vault_payload.token_type, Some("ephemeral".into()));
        assert!(check_create_vault_token_invariants(&vault_payload).is_ok());

        // Null data payload violation
        let null_vault = CreateVaultTokenPayload {
            data: Value::Null,
            ttl_seconds: Some(300),
            token_type: Some("ephemeral".into()),
        };
        assert_eq!(check_create_vault_token_invariants(&null_vault), Err("Vault token payload data cannot be null"));

        // TTL out of bounds
        let excessive_ttl = CreateVaultTokenPayload {
            data: json!({"key": "val"}),
            ttl_seconds: Some(10_000_000), // Exceeds ~30 days
            token_type: Some("renewable".into()),
        };
        assert_eq!(check_create_vault_token_invariants(&excessive_ttl), Err("Vault token TTL must be between 1 and 2,592,000 seconds"));
    }

    #[test]
    fn test_identity_resolution_and_cdp_contracts() {
        let id_raw = json!({
            "primary_identifier": "procurement.director@globalaerospace.com",
            "identity_type": "email",
            "traits": {
                "first_name": "Eleanor",
                "company": "Global Aerospace Ltd",
                "clearance_level": "top_secret"
            }
        });

        let id_payload: ResolveIdentityPayload = serde_json::from_value(id_raw).expect("ResolveIdentityPayload failed");
        assert_eq!(id_payload.primary_identifier, "procurement.director@globalaerospace.com");
        assert!(check_resolve_identity_invariants(&id_payload).is_ok());

        // Invalid email identifier
        let bad_id = ResolveIdentityPayload {
            primary_identifier: "not-an-email".into(),
            identity_type: Some("email".into()),
            traits: None,
        };
        assert_eq!(check_resolve_identity_invariants(&bad_id), Err("Invalid email format"));

        // CDP Profile resolution
        let cdp_raw = json!({
            "external_id": "cust_sap_0099",
            "segments": ["tier1_eu_buyer", "auto_approval_eligible"],
            "audience_attributes": {"churn_risk": "low"},
            "consent_status": "granted"
        });
        let cdp_payload: ResolveCdpPayload = serde_json::from_value(cdp_raw).expect("ResolveCdpPayload failed");
        assert_eq!(cdp_payload.consent_status, Some("granted".into()));
        assert!(check_resolve_cdp_invariants(&cdp_payload).is_ok());

        let invalid_consent = ResolveCdpPayload {
            external_id: "ext_1".into(),
            segments: None,
            audience_attributes: None,
            consent_status: Some("undecided_invalid".into()),
        };
        assert_eq!(check_resolve_cdp_invariants(&invalid_consent), Err("Invalid CDP consent status"));
    }

    #[test]
    fn test_sovereign_data_residency_policy_contracts() {
        let res_raw = json!({
            "region": "eu-central-1",
            "allowed_jurisdictions": ["DE", "FR", "NL", "SE"],
            "data_classification": "sovereign",
            "is_enforced": true
        });

        let res_payload: CreateResidencyPolicyPayload = serde_json::from_value(res_raw).expect("CreateResidencyPolicyPayload failed");
        assert_eq!(res_payload.region, "eu-central-1");
        assert_eq!(res_payload.allowed_jurisdictions.len(), 4);
        assert_eq!(res_payload.data_classification, Some("sovereign".into()));
        assert!(check_create_residency_policy_invariants(&res_payload).is_ok());

        // Empty jurisdictions list
        let empty_jur = CreateResidencyPolicyPayload {
            region: "ap-southeast-1".into(),
            allowed_jurisdictions: vec![],
            data_classification: Some("confidential".into()),
            is_enforced: Some(true),
        };
        assert_eq!(check_create_residency_policy_invariants(&empty_jur), Err("Allowed jurisdictions list cannot be empty"));

        // Invalid data classification
        let invalid_class = CreateResidencyPolicyPayload {
            region: "us-east-1".into(),
            allowed_jurisdictions: vec!["US".into()],
            data_classification: Some("top_secret_alien".into()),
            is_enforced: Some(true),
        };
        assert_eq!(check_create_residency_policy_invariants(&invalid_class), Err("Invalid data classification"));
    }
}
