CREATE EXTENSION IF NOT EXISTS vector;
CREATE EXTENSION IF NOT EXISTS pgcrypto;
CREATE EXTENSION IF NOT EXISTS ltree;

-- Ensure foundational orders read-model exists before summary views reference it
CREATE TABLE IF NOT EXISTS orders (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id    UUID NOT NULL,
    user_id      UUID,
    account_id   UUID,
    supplier_id  UUID,
    product_id   UUID,
    items        JSONB NOT NULL DEFAULT '[]',
    qty          INT NOT NULL DEFAULT 0,
    total_amount NUMERIC(15, 2) NOT NULL DEFAULT 0,
    status       VARCHAR(64) NOT NULL DEFAULT 'pending',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Auto-generated foundation from 800+ feature architecture blueprints

CREATE TABLE IF NOT EXISTS ai_search_embeddings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    embedding vector(384) NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_search_embeddings (tenant_id, created_at DESC);
  CREATE INDEX ON ai_search_embeddings USING hnsw (embedding vector_cosine_ops);

CREATE TABLE IF NOT EXISTS ai_pricing_recommendations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    recommended_price NUMERIC(10, 2) NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_pricing_recommendations (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_inventory_forecasts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(100) NOT NULL,
    forecasted_demand INT NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_inventory_forecasts (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_support_chat_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    session_id UUID NOT NULL,
    message TEXT NOT NULL,
    reply TEXT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_support_chat_logs (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_procurement_agents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    rfq_id VARCHAR(50) NOT NULL,
    status VARCHAR(50) NOT NULL,
    best_offer_amount NUMERIC(10, 2),
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_procurement_agents (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_fraud_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    order_id UUID NOT NULL,
    fraud_score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_fraud_scores (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_document_extractions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_s3_key VARCHAR(255) NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_document_extractions (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_generated_content (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    content_hash VARCHAR(64) NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_generated_content (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_demand_forecasts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    category_id UUID NOT NULL,
    projected_volume NUMERIC(15, 2) NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_demand_forecasts (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_churn_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    company_id UUID NOT NULL,
    churn_probability FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_churn_predictions (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_contract_analysis_results (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_id UUID NOT NULL,
    risk_score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_contract_analysis_results (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_image_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    image_url VARCHAR(255) NOT NULL,
    quality_score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_image_scores (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_product_recommendations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    base_product_id UUID NOT NULL,
    recommended_product_id UUID NOT NULL,
    score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_product_recommendations (tenant_id, base_product_id);

CREATE TABLE IF NOT EXISTS ai_email_extractions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    email_message_id VARCHAR(255) NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_email_extractions (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_sentiment_analysis (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    source_id UUID NOT NULL,
    sentiment_score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_sentiment_analysis (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_supplier_risk_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    supplier_id UUID NOT NULL,
    risk_score FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_supplier_risk_scores (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_tax_classifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    suggested_tax_code VARCHAR(50) NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_tax_classifications (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_conversational_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    session_id UUID NOT NULL,
    intent VARCHAR(100) NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_conversational_sessions (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_defect_inspections (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    receipt_id UUID NOT NULL,
    is_defective BOOLEAN NOT NULL,
    confidence FLOAT NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_defect_inspections (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS ai_experiment_allocations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    experiment_id UUID NOT NULL,
    assigned_variant VARCHAR(50) NOT NULL,
    model_version VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_experiment_allocations (tenant_id, experiment_id);

CREATE TABLE IF NOT EXISTS ai_inventory_proposals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    source_warehouse_id UUID NOT NULL,
    target_warehouse_id UUID NOT NULL,
    quantity INT NOT NULL,
    confidence_score FLOAT NOT NULL,
    status VARCHAR(50) DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS ai_inventory_proposals_tenant_status ON ai_inventory_proposals (tenant_id, status);

-- [deduplicated duplicate table definition: ai_churn_predictions]
CREATE TABLE IF NOT EXISTS ai_price_optimizations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    customer_tier VARCHAR(50) NOT NULL,
    recommended_price DECIMAL(10,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_price_optimizations (tenant_id, sku);

CREATE TABLE IF NOT EXISTS ai_fraud_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    order_id UUID NOT NULL,
    risk_score FLOAT NOT NULL,
    action_taken VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_fraud_logs (tenant_id, risk_score);

CREATE TABLE IF NOT EXISTS ai_generated_pos (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    supplier_id UUID NOT NULL,
    total_estimated_cost DECIMAL(12,2) NOT NULL,
    status VARCHAR(50) DEFAULT 'draft',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_generated_pos (tenant_id, supplier_id);

CREATE TABLE IF NOT EXISTS ai_search_queries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    raw_query TEXT NOT NULL,
    vector_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_search_queries (tenant_id);

CREATE TABLE IF NOT EXISTS ai_abandonment_actions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL,
    action_type VARCHAR(50) NOT NULL,
    converted BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_abandonment_actions (tenant_id, cart_id);

CREATE TABLE IF NOT EXISTS ai_ticket_triage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    ticket_id UUID NOT NULL,
    category VARCHAR(100) NOT NULL,
    priority VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_ticket_triage (tenant_id, priority);

CREATE TABLE IF NOT EXISTS ai_lead_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    company_domain VARCHAR(255) NOT NULL,
    score FLOAT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_lead_scores (tenant_id, score DESC);

CREATE TABLE IF NOT EXISTS ai_generated_descriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    generated_text TEXT NOT NULL,
    approved BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_generated_descriptions (tenant_id, approved);

CREATE TABLE IF NOT EXISTS ai_environmental_forecasts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    region_id VARCHAR(100) NOT NULL,
    event_trigger VARCHAR(100) NOT NULL,
    demand_multiplier FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_environmental_forecasts (tenant_id, region_id);

CREATE TABLE IF NOT EXISTS ai_visual_searches (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    image_hash VARCHAR(64) NOT NULL,
    matched_sku VARCHAR(255),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_visual_searches (tenant_id, image_hash);

CREATE TABLE IF NOT EXISTS ai_catalog_preferences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    category_weights JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_catalog_preferences (tenant_id, user_id);

-- [deduplicated duplicate table definition: ai_tax_classifications]
CREATE TABLE IF NOT EXISTS ai_route_optimizations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    fleet_id VARCHAR(100) NOT NULL,
    original_distance FLOAT NOT NULL,
    optimized_distance FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_route_optimizations (tenant_id, fleet_id);

CREATE TABLE IF NOT EXISTS ai_seo_tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    title_tag VARCHAR(255) NOT NULL,
    meta_description TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_seo_tags (tenant_id, sku);

CREATE TABLE IF NOT EXISTS ai_competitor_prices (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    competitor_domain VARCHAR(255) NOT NULL,
    observed_price DECIMAL(10,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_competitor_prices (tenant_id, sku);

CREATE TABLE IF NOT EXISTS ai_voice_commands (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    user_id UUID NOT NULL,
    raw_transcript TEXT NOT NULL,
    parsed_intent JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_voice_commands (tenant_id, user_id);

CREATE TABLE IF NOT EXISTS ai_returns_triage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    return_id UUID NOT NULL,
    action_decided VARCHAR(50) NOT NULL,
    ai_confidence FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_returns_triage (tenant_id, action_decided);

CREATE TABLE IF NOT EXISTS ai_product_relations (
    source_sku VARCHAR(255) NOT NULL,
    target_sku VARCHAR(255) NOT NULL,
    tenant_id UUID NOT NULL,
    relation_weight FLOAT NOT NULL,
    PRIMARY KEY (tenant_id, source_sku, target_sku)
  );
  CREATE INDEX ON ai_product_relations (tenant_id, source_sku);

CREATE TABLE IF NOT EXISTS ai_negotiation_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    customer_id UUID NOT NULL,
    recommended_discount FLOAT NOT NULL,
    win_probability FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_negotiation_metrics (tenant_id, customer_id);

CREATE TABLE IF NOT EXISTS ai_experiment_results (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    experiment_id VARCHAR(100) NOT NULL,
    winning_variant VARCHAR(100),
    traffic_allocation JSONB NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_experiment_results (tenant_id, experiment_id);

CREATE TABLE IF NOT EXISTS ai_inventory_aging (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    risk_level VARCHAR(50) NOT NULL,
    suggested_action VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_inventory_aging (tenant_id, risk_level);

CREATE TABLE IF NOT EXISTS ai_customer_segments (
    customer_id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    cluster_id INT NOT NULL,
    cluster_name VARCHAR(100) NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_customer_segments (tenant_id, cluster_id);

CREATE TABLE IF NOT EXISTS ai_bi_query_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    natural_query TEXT NOT NULL,
    generated_sql TEXT NOT NULL,
    execution_time_ms INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_bi_query_logs (tenant_id);

CREATE TABLE IF NOT EXISTS ai_po_extractions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_s3_key VARCHAR(255) NOT NULL,
    extracted_data JSONB NOT NULL,
    confidence NUMERIC(4,3) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_po_extractions (tenant_id);

CREATE TABLE IF NOT EXISTS ai_inventory_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku_id UUID NOT NULL,
    predicted_demand INT NOT NULL,
    target_date DATE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_inventory_predictions (tenant_id, sku_id);

-- [deduplicated duplicate table definition: ai_price_optimizations]
CREATE TABLE IF NOT EXISTS ai_rfq_triage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    rfq_id UUID NOT NULL,
    priority_score INT NOT NULL,
    auto_routed_to UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_rfq_triage (tenant_id, priority_score);

-- [deduplicated duplicate table definition: ai_fraud_logs]
CREATE TABLE IF NOT EXISTS ai_product_tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    auto_tags TEXT[] NOT NULL,
    confidence NUMERIC(4,3) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_product_tags USING GIN (auto_tags);

CREATE TABLE IF NOT EXISTS ai_sla_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    order_id UUID NOT NULL,
    risk_score NUMERIC(4,3) NOT NULL,
    predicted_delay_hours INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_sla_predictions (tenant_id, risk_score);

CREATE TABLE IF NOT EXISTS ai_cache_patterns (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    url_pattern VARCHAR(255) NOT NULL,
    frequency INT NOT NULL,
    last_accessed TIMESTAMPTZ NOT NULL
  );
  CREATE INDEX ON ai_cache_patterns (tenant_id, frequency DESC);

CREATE TABLE IF NOT EXISTS ai_translations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    locale VARCHAR(10) NOT NULL,
    translated_content JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON ai_translations (product_id, locale);

CREATE TABLE IF NOT EXISTS ai_supply_risks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    supplier_id UUID NOT NULL,
    risk_score NUMERIC(4,3) NOT NULL,
    event_description TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_supply_risks (tenant_id, supplier_id);

CREATE TABLE IF NOT EXISTS ai_shipping_routes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    origin VARCHAR(20) NOT NULL,
    destination VARCHAR(20) NOT NULL,
    optimal_carrier VARCHAR(100) NOT NULL,
    cost DECIMAL(10,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_shipping_routes (origin, destination);

CREATE TABLE IF NOT EXISTS ai_gateway_metrics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    gateway_name VARCHAR(50) NOT NULL,
    success_rate NUMERIC(4,3) NOT NULL,
    avg_latency_ms INT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_cart_interventions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL,
    intervention_type VARCHAR(50) NOT NULL,
    target_user UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_cart_interventions (cart_id);

-- [deduplicated duplicate table definition: ai_churn_predictions]
CREATE TABLE IF NOT EXISTS ai_search_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    search_query TEXT NOT NULL,
    zero_results BOOLEAN NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_bulk_validations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    file_name VARCHAR(255) NOT NULL,
    error_count INT NOT NULL,
    auto_corrected_count INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_reconciliations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    invoice_id UUID NOT NULL,
    po_id UUID NOT NULL,
    is_matched BOOLEAN NOT NULL,
    variance_details JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_reconciliations (tenant_id, is_matched);

CREATE TABLE IF NOT EXISTS ai_product_associations (
    primary_sku UUID NOT NULL,
    associated_sku UUID NOT NULL,
    lift_score NUMERIC(5,4) NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (primary_sku, associated_sku)
  );

CREATE TABLE IF NOT EXISTS ai_tenant_traffic_profiles (
    tenant_id UUID PRIMARY KEY,
    avg_req_per_sec INT NOT NULL,
    burst_multiplier NUMERIC(3,2) NOT NULL,
    last_analyzed TIMESTAMPTZ NOT NULL
  );

CREATE TABLE IF NOT EXISTS ai_rma_decisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    order_id UUID NOT NULL,
    decision VARCHAR(50) NOT NULL,
    confidence NUMERIC(4,3) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_rma_decisions (tenant_id, decision);

CREATE TABLE IF NOT EXISTS ai_supplier_scores (
    supplier_id UUID PRIMARY KEY,
    composite_score NUMERIC(5,2) NOT NULL,
    metrics JSONB NOT NULL,
    calculated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_prewarm_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    target_pattern VARCHAR(255) NOT NULL,
    status VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

-- [deduplicated duplicate table definition: ai_tax_classifications]
CREATE TABLE IF NOT EXISTS ai_document_redactions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    original_s3_key VARCHAR(255) NOT NULL,
    redacted_s3_key VARCHAR(255) NOT NULL,
    fields_removed TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_watchdog_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    service_name VARCHAR(100) NOT NULL,
    action_taken VARCHAR(100) NOT NULL,
    reason TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS ai_swarm_executions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    swarm_id VARCHAR(64) UNIQUE NOT NULL,
    state JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ai_swarm_executions (tenant_id);

CREATE TABLE IF NOT EXISTS edge_model_deployments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    device_id VARCHAR(128) NOT NULL,
    model_version VARCHAR(32) NOT NULL,
    synced_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON edge_model_deployments (tenant_id, device_id);

CREATE TABLE IF NOT EXISTS digital_twin_simulations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    parameters JSONB NOT NULL,
    results JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON digital_twin_simulations (tenant_id);

CREATE TABLE IF NOT EXISTS neural_render_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    asset_url TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON neural_render_jobs (tenant_id, product_id);

CREATE TABLE IF NOT EXISTS b2b_graph_embeddings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    entity_id VARCHAR(128) NOT NULL,
    embedding vector(384),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON b2b_graph_embeddings USING hnsw (embedding vector_l2_ops);

CREATE TABLE IF NOT EXISTS federated_rounds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    model_id VARCHAR(64) NOT NULL,
    round_number INT NOT NULL,
    global_weights BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON federated_rounds (model_id, round_number);

CREATE TABLE IF NOT EXISTS rfp_analyses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_url TEXT NOT NULL,
    parsed_data JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON rfp_analyses (tenant_id);

CREATE TABLE IF NOT EXISTS product_auto_tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    tags JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON product_auto_tags (tenant_id, product_id);

CREATE TABLE IF NOT EXISTS procurement_bots (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(128) NOT NULL,
    rules JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON procurement_bots (tenant_id, sku);

CREATE TABLE IF NOT EXISTS contract_negotiations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    document_id UUID NOT NULL,
    version INT NOT NULL,
    ai_risk_score FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON contract_negotiations (tenant_id, document_id);

CREATE TABLE IF NOT EXISTS pricing_rl_models (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku_group VARCHAR(128) NOT NULL,
    model_weights BYTEA NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON pricing_rl_models (tenant_id, sku_group);

CREATE TABLE IF NOT EXISTS fraud_evaluations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    transaction_id VARCHAR(128) NOT NULL,
    risk_score FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON fraud_evaluations (tenant_id, risk_score);

CREATE TABLE IF NOT EXISTS iot_telemetry (
    id UUID NOT NULL DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    device_id VARCHAR(128) NOT NULL,
    metrics JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (id, created_at)
  );
  SELECT create_hypertable('iot_telemetry', 'created_at', if_not_exists => TRUE);

CREATE TABLE IF NOT EXISTS product_embeddings (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    embedding vector(768),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON product_embeddings USING hnsw (embedding vector_cosine_ops);

CREATE TABLE IF NOT EXISTS tax_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    jurisdiction VARCHAR(64) NOT NULL,
    rule_expression TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON tax_rules (tenant_id, jurisdiction);

CREATE TABLE IF NOT EXISTS analytics_sync_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sync_status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON analytics_sync_jobs (tenant_id);

CREATE TABLE IF NOT EXISTS inventory_events (
    id UUID DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    delta INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  SELECT create_hypertable('inventory_events', 'created_at', if_not_exists => TRUE);
  CREATE INDEX ON inventory_events (tenant_id, sku, created_at DESC);

CREATE TABLE IF NOT EXISTS dashboard_subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    socket_id VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON dashboard_subscriptions (tenant_id);

CREATE TABLE IF NOT EXISTS polars_query_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    query_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON polars_query_logs (tenant_id);

CREATE TABLE IF NOT EXISTS flight_export_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    bytes_exported BIGINT DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON flight_export_jobs (tenant_id);

CREATE TABLE IF NOT EXISTS tenant_transformations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sql_template TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON tenant_transformations (tenant_id);

CREATE TABLE IF NOT EXISTS olap_cube_definitions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    dimensions JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON olap_cube_definitions (tenant_id);

CREATE TABLE IF NOT EXISTS warehouse_allocations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    schema_name VARCHAR(255) UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON warehouse_allocations (tenant_id);

CREATE TABLE IF NOT EXISTS feature_store_metadata (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    feature_name VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON feature_store_metadata (tenant_id, feature_name);

CREATE TABLE IF NOT EXISTS event_schemas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    schema_definition JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON event_schemas (tenant_id, event_type);

CREATE TABLE IF NOT EXISTS data_lineage_edges (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    source_node VARCHAR(255) NOT NULL,
    target_node VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON data_lineage_edges (tenant_id, source_node);

CREATE TABLE IF NOT EXISTS query_cache_invalidation_log (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    table_mutated VARCHAR(255) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON query_cache_invalidation_log (tenant_id);

CREATE TABLE IF NOT EXISTS parquet_export_tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    s3_path VARCHAR(512) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON parquet_export_tasks (tenant_id);

CREATE TABLE IF NOT EXISTS retention_policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    table_name VARCHAR(255) NOT NULL,
    days_retained INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON retention_policies (tenant_id);

CREATE TABLE IF NOT EXISTS anomaly_alerts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    metric_name VARCHAR(255) NOT NULL,
    severity VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON anomaly_alerts (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS data_quality_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    table_name VARCHAR(255) NOT NULL,
    score_percentage DECIMAL(5,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON data_quality_scores (tenant_id);

CREATE TABLE IF NOT EXISTS encryption_keys (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    key_material BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON encryption_keys (tenant_id);

CREATE TABLE IF NOT EXISTS federation_configs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    remote_url VARCHAR(512) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON federation_configs (tenant_id);

CREATE TABLE IF NOT EXISTS products_vector (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    text_embedding VECTOR(384),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON products_vector USING hnsw (text_embedding vector_cosine_ops);

CREATE TABLE IF NOT EXISTS api_cost_limits (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    max_cost_per_minute INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON api_cost_limits (tenant_id);

CREATE TABLE IF NOT EXISTS tenant_functions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    wasm_binary BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON tenant_functions (tenant_id);

CREATE TABLE IF NOT EXISTS system_traces (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    trace_payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON system_traces (tenant_id, created_at DESC);

CREATE TABLE IF NOT EXISTS segmentation_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    rule_logic JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON segmentation_rules (tenant_id);

CREATE TABLE IF NOT EXISTS account_hierarchies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    path ltree NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON account_hierarchies USING gist (path);

CREATE TABLE IF NOT EXISTS industry_benchmarks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    industry_name VARCHAR(255) NOT NULL,
    metric_name VARCHAR(255) NOT NULL,
    noisy_value DECIMAL(10,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON industry_benchmarks (industry_name, metric_name);

CREATE TABLE IF NOT EXISTS idempotency_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    idempotency_key VARCHAR(255) UNIQUE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON idempotency_logs (tenant_id, idempotency_key);

CREATE TABLE IF NOT EXISTS lead_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    lead_id UUID NOT NULL,
    score INTEGER NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON lead_scores (tenant_id, lead_id);

CREATE TABLE IF NOT EXISTS report_generation_tasks (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    report_type VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON report_generation_tasks (tenant_id);

CREATE TABLE IF NOT EXISTS pii_vault (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    token VARCHAR(255) UNIQUE NOT NULL,
    encrypted_payload BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON pii_vault (tenant_id, token);

CREATE TABLE IF NOT EXISTS ledger_entries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    base_currency VARCHAR(3) NOT NULL,
    base_amount DECIMAL(19,4) NOT NULL,
    reporting_currency VARCHAR(3) NOT NULL,
    reporting_amount DECIMAL(19,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='ledger_entries' AND column_name='tenant_id') THEN CREATE INDEX IF NOT EXISTS idx_ledger_entries_tenant_id ON ledger_entries (tenant_id); END IF; END $$;

CREATE TABLE IF NOT EXISTS raw_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    event_type VARCHAR(255) NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON raw_events (tenant_id, event_type);

CREATE OR REPLACE VIEW tenant_sales_summary
  WITH (security_invoker = true) AS
  SELECT
    tenant_id,
    SUM(total_amount) AS total_gmv,
    COUNT(id) AS order_count
  FROM orders
  GROUP BY tenant_id;

CREATE TABLE IF NOT EXISTS data_lake_exports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    dataset VARCHAR(50) NOT NULL,
    s3_uri TEXT NOT NULL,
    status VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON data_lake_exports (tenant_id);

CREATE TABLE IF NOT EXISTS schema_inferences (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    entity_name VARCHAR(100) NOT NULL,
    inferred_json_schema JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON schema_inferences (tenant_id);

CREATE TABLE IF NOT EXISTS tenant_quotas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    api_tier VARCHAR(50) NOT NULL,
    max_requests_per_hour INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON tenant_quotas (tenant_id);

CREATE TABLE IF NOT EXISTS deduplication_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    target_table VARCHAR(100) NOT NULL,
    duplicates_found INT DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON deduplication_jobs (tenant_id);

CREATE TABLE IF NOT EXISTS event_store (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    aggregate_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    event_type VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    version INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(aggregate_id, version)
  );
  CREATE INDEX ON event_store (tenant_id, aggregate_id);

CREATE TABLE IF NOT EXISTS clickstream_windows (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    window_start TIMESTAMPTZ NOT NULL,
    window_end TIMESTAMPTZ NOT NULL,
    event_count INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON clickstream_windows (tenant_id, window_start);

CREATE TABLE IF NOT EXISTS query_performance_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    query_hash TEXT NOT NULL,
    avg_execution_time_ms FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON query_performance_logs (query_hash);

CREATE TABLE IF NOT EXISTS catalog_items (
    id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    -- fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, id)
  ) PARTITION BY LIST (tenant_id);
  -- Handled dynamically: CREATE TABLE catalog_items_t1 PARTITION OF catalog_items FOR VALUES IN ('uuid');

CREATE TABLE IF NOT EXISTS replication_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    target_region VARCHAR(50) NOT NULL,
    lsn_pointer BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON replication_logs (tenant_id, target_region);

CREATE TABLE IF NOT EXISTS etl_pipelines (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    configuration JSONB NOT NULL,
    last_run TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON etl_pipelines (tenant_id);

CREATE TABLE IF NOT EXISTS invoice_exports (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    byte_size BIGINT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON invoice_exports (tenant_id);

CREATE TABLE IF NOT EXISTS gmv_anomalies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    severity VARCHAR(20) NOT NULL,
    metrics JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON gmv_anomalies (tenant_id, created_at);

CREATE TABLE IF NOT EXISTS saga_states (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    saga_type VARCHAR(50) NOT NULL,
    current_step VARCHAR(50) NOT NULL,
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON saga_states (tenant_id, current_step);

CREATE TABLE IF NOT EXISTS inventory_levels (
    time TIMESTAMPTZ NOT NULL,
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    quantity INT NOT NULL
  );
  -- TimescaleDB specific hypertable creation
  SELECT create_hypertable('inventory_levels', 'time', if_not_exists => TRUE);

CREATE TABLE IF NOT EXISTS pii_audit_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    entity_id UUID NOT NULL,
    fields_masked JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON pii_audit_logs (tenant_id);

CREATE TABLE IF NOT EXISTS identity_graphs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    graph_data JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON identity_graphs (tenant_id);

CREATE TABLE IF NOT EXISTS margin_calculations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    sku VARCHAR(255) NOT NULL,
    computed_margin DECIMAL(10,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON margin_calculations (tenant_id, computed_margin);

CREATE TABLE IF NOT EXISTS tenant_compute_usage (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    compute_ms BIGINT NOT NULL,
    storage_bytes BIGINT NOT NULL,
    recorded_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON tenant_compute_usage (tenant_id, recorded_at);

CREATE TABLE IF NOT EXISTS ingestion_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    stream_name VARCHAR(100) NOT NULL,
    batch_size INT NOT NULL,
    status VARCHAR(20) DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ingestion_logs (tenant_id, stream_name);

CREATE TABLE IF NOT EXISTS cache_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    query_hash VARCHAR(255) NOT NULL,
    access_probability FLOAT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON cache_predictions (tenant_id, access_probability);

CREATE TABLE IF NOT EXISTS external_tables (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    table_name VARCHAR(100) NOT NULL,
    s3_path VARCHAR(500) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON external_tables (tenant_id, table_name);

CREATE TABLE IF NOT EXISTS cdc_checkpoints (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    lsn VARCHAR(100) NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON cdc_checkpoints (tenant_id);

CREATE TABLE IF NOT EXISTS federated_sources (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    source_name VARCHAR(100) NOT NULL,
    connection_uri VARCHAR(500) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON federated_sources (tenant_id, source_name);

CREATE TABLE IF NOT EXISTS etl_routing_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    priority_level INT NOT NULL,
    max_tps INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON etl_routing_rules (tenant_id);

CREATE TABLE IF NOT EXISTS tenant_schemas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    entity_name VARCHAR(100) NOT NULL,
    schema_definition JSONB NOT NULL,
    version INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON tenant_schemas (tenant_id, entity_name, version);

CREATE TABLE IF NOT EXISTS aggregation_views (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    view_name VARCHAR(100) NOT NULL,
    wasm_binary BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON aggregation_views (tenant_id, view_name);

CREATE TABLE IF NOT EXISTS vector_sync_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    embedding_status VARCHAR(20) DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON vector_sync_logs (tenant_id, embedding_status);

-- [deduplicated duplicate table definition: event_store]
CREATE TABLE IF NOT EXISTS data_residency_policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    allowed_regions TEXT[] NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON data_residency_policies (tenant_id);

CREATE TABLE IF NOT EXISTS token_vault (
    token_id VARCHAR(100) PRIMARY KEY,
    tenant_id UUID NOT NULL,
    encrypted_value BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON token_vault (tenant_id);

CREATE TABLE IF NOT EXISTS outbox_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    aggregate_type VARCHAR(100) NOT NULL,
    payload JSONB NOT NULL,
    published BOOLEAN DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='outbox_events' AND column_name='published') THEN CREATE INDEX IF NOT EXISTS idx_outbox_events_published_created ON outbox_events (published, created_at); END IF; END $$;

CREATE TABLE IF NOT EXISTS metric_baselines (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    metric_name VARCHAR(100) NOT NULL,
    mean FLOAT NOT NULL,
    std_dev FLOAT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON metric_baselines (tenant_id, metric_name);

CREATE TABLE IF NOT EXISTS archival_jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    records_archived INT NOT NULL,
    s3_key VARCHAR(500) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON archival_jobs (tenant_id);

CREATE TABLE IF NOT EXISTS clean_rooms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    initiator_tenant UUID NOT NULL,
    partner_tenant UUID NOT NULL,
    privacy_budget FLOAT NOT NULL DEFAULT 1.0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON clean_rooms (initiator_tenant, partner_tenant);

CREATE TABLE IF NOT EXISTS fraud_feature_definitions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    feature_name VARCHAR(100) NOT NULL,
    redis_key_pattern VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

-- [deduplicated duplicate table definition: data_lineage_edges]
CREATE TABLE IF NOT EXISTS shard_routing (
    tenant_id UUID PRIMARY KEY,
    physical_node VARCHAR(100) NOT NULL,
    is_migrating BOOLEAN DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS edge_sync_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    device_id VARCHAR(100) NOT NULL,
    mutation_count INT NOT NULL,
    sync_time TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON edge_sync_logs (tenant_id, device_id);

CREATE TABLE IF NOT EXISTS affiliate_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    affiliate_id UUID NOT NULL,
    event_type VARCHAR(50) NOT NULL,
    amount DECIMAL(12,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON affiliate_events (tenant_id, affiliate_id);

CREATE TABLE IF NOT EXISTS drip_nodes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    campaign_id UUID NOT NULL,
    delay_seconds INT NOT NULL,
    template_id UUID NOT NULL,
    condition_sql TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON drip_nodes (tenant_id, campaign_id);

CREATE TABLE IF NOT EXISTS promotions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    code VARCHAR(50) NOT NULL UNIQUE,
    rules_script TEXT NOT NULL,
    max_uses INT,
    current_uses INT DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  DO $$ BEGIN IF EXISTS (SELECT 1 FROM information_schema.columns WHERE table_schema='public' AND table_name='promotions' AND column_name='tenant_id') THEN CREATE INDEX IF NOT EXISTS idx_promotions_tenant_code ON promotions (tenant_id, code); END IF; END $$;

CREATE TABLE IF NOT EXISTS abm_accounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    domain VARCHAR(255) NOT NULL,
    firmographics JSONB,
    enrichment_status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON abm_accounts (tenant_id, domain);

-- [deduplicated duplicate table definition: lead_scores]
CREATE TABLE IF NOT EXISTS health_scores (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    score INT NOT NULL,
    risk_factors JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON health_scores (tenant_id, account_id);

CREATE TABLE IF NOT EXISTS nps_responses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    score INT NOT NULL CHECK (score >= 0 AND score <= 10),
    feedback TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON nps_responses (tenant_id, account_id);

CREATE TABLE IF NOT EXISTS reengagement_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    last_active_at TIMESTAMPTZ NOT NULL,
    campaign_triggered VARCHAR(100) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON reengagement_logs (tenant_id, account_id);

CREATE TABLE IF NOT EXISTS usage_triggers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    metric VARCHAR(50) NOT NULL,
    triggered_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX ON usage_triggers (tenant_id, account_id, metric, ((triggered_at AT TIME ZONE 'UTC')::date));

CREATE TABLE IF NOT EXISTS funnel_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    order_id UUID NOT NULL,
    stage VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  ALTER TABLE funnel_events ADD COLUMN IF NOT EXISTS tenant_id UUID;
  ALTER TABLE funnel_events ADD COLUMN IF NOT EXISTS order_id UUID;
  ALTER TABLE funnel_events ADD COLUMN IF NOT EXISTS stage VARCHAR(50);
  ALTER TABLE funnel_events ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT NOW();
  CREATE INDEX ON funnel_events (tenant_id, order_id, stage);

CREATE TABLE IF NOT EXISTS abandoned_carts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    cart_id UUID NOT NULL UNIQUE,
    account_id UUID NOT NULL,
    total DECIMAL(12,2) NOT NULL,
    abandoned_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON abandoned_carts (tenant_id, abandoned_at);

CREATE TABLE IF NOT EXISTS email_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    name VARCHAR(100) NOT NULL UNIQUE,
    subject_template TEXT NOT NULL,
    html_template TEXT NOT NULL,
    text_template TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON email_templates (tenant_id, name);

CREATE TABLE IF NOT EXISTS notification_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    channel VARCHAR(20) NOT NULL,
    status VARCHAR(20) NOT NULL,
    external_id VARCHAR(100),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON notification_logs (tenant_id, account_id, channel);

CREATE TABLE IF NOT EXISTS segments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    name VARCHAR(100) NOT NULL,
    sql_definition TEXT NOT NULL,
    refresh_interval_minutes INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE TABLE IF NOT EXISTS segment_members (
    segment_id UUID,
    account_id UUID NOT NULL,
    PRIMARY KEY (segment_id, account_id)
  );

-- Ensure subscriptions & subscription_events exist before indexing them
  CREATE TABLE IF NOT EXISTS subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    schedule_cron VARCHAR(50) NOT NULL,
    next_run TIMESTAMPTZ NOT NULL,
    status VARCHAR(20) DEFAULT 'active',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE TABLE IF NOT EXISTS subscription_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    subscription_id UUID NOT NULL,
    event_type VARCHAR(64) NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON subscriptions (tenant_id, date_trunc('month', created_at AT TIME ZONE 'UTC'));
  CREATE INDEX ON subscription_events (tenant_id, subscription_id, event_type);

CREATE TABLE IF NOT EXISTS touchpoints (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    channel VARCHAR(50) NOT NULL,
    campaign_id UUID,
    occurred_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON touchpoints (tenant_id, account_id, occurred_at);

CREATE TABLE IF NOT EXISTS partner_deals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    partner_id UUID NOT NULL,
    client_company VARCHAR(255) NOT NULL,
    estimated_value DECIMAL(12,2),
    status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON partner_deals (tenant_id, partner_id);

-- Uses existing quotes and orders tables, relies heavily on transaction blocks
  CREATE TABLE IF NOT EXISTS quote_conversions (
    quote_id UUID PRIMARY KEY,
    order_id UUID NOT NULL,
    converted_by UUID NOT NULL,
    converted_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS price_elasticity_models (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id UUID NOT NULL,
    base_price DECIMAL(12,2) NOT NULL,
    elasticity_coefficient DECIMAL(8,4) NOT NULL,
    calculated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON price_elasticity_models (product_id);

CREATE TABLE IF NOT EXISTS subscription_modifications (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    subscription_id UUID NOT NULL,
    old_plan VARCHAR(100),
    new_plan VARCHAR(100),
    prorated_amount DECIMAL(12,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON subscription_modifications (tenant_id, subscription_id);

CREATE TABLE IF NOT EXISTS churn_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    probability DECIMAL(3,2) NOT NULL,
    factors JSONB NOT NULL,
    computed_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON churn_predictions (tenant_id, probability DESC);

-- [deduplicated duplicate table definition: segments]
CREATE TABLE IF NOT EXISTS loyalty_ledger (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    amount INT NOT NULL,
    balance_after INT NOT NULL,
    reference_id UUID,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE UNIQUE INDEX no_double_spend ON loyalty_ledger (reference_id) WHERE amount < 0;

CREATE TABLE IF NOT EXISTS volume_rules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    product_id UUID NOT NULL,
    min_qty INT NOT NULL,
    max_qty INT,
    discount_pct DECIMAL(5,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON volume_rules (tenant_id, product_id);

ALTER TABLE orders ADD COLUMN IF NOT EXISTS account_id UUID;

CREATE OR REPLACE VIEW rfm_scores
  WITH (security_invoker = true) AS
  SELECT 
    tenant_id, account_id,
    NTILE(5) OVER (PARTITION BY tenant_id ORDER BY MAX(created_at)) as recency,
    NTILE(5) OVER (PARTITION BY tenant_id ORDER BY COUNT(id)) as frequency,
    NTILE(5) OVER (PARTITION BY tenant_id ORDER BY SUM(total_amount)) as monetary
  FROM orders
  GROUP BY tenant_id, account_id;

-- [deduplicated duplicate table definition: abandoned_carts]
CREATE TABLE IF NOT EXISTS quote_revisions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    quote_id UUID NOT NULL,
    tenant_id UUID NOT NULL,
    proposed_discount DECIMAL(5,2),
    status VARCHAR(50) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON quote_revisions (quote_id, created_at DESC);

CREATE TABLE IF NOT EXISTS rep_actions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    rep_id UUID NOT NULL,
    account_id UUID NOT NULL,
    action_data JSONB NOT NULL,
    score DECIMAL(5,4) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON rep_actions (rep_id, score DESC);

-- Normalized to PostgreSQL (replaces incompatible ClickHouse MergeTree DDL)
  CREATE TABLE IF NOT EXISTS abm_events (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID,
    user_id UUID,
    event_type TEXT NOT NULL,
    category TEXT,
    timestamp TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX IF NOT EXISTS idx_abm_events_tenant_account_ts ON abm_events (tenant_id, account_id, timestamp DESC);

CREATE TABLE IF NOT EXISTS campaign_copy (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    prompt JSONB NOT NULL,
    generated_content JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS contract_prices (
    contract_id UUID,
    sku VARCHAR(100) NOT NULL,
    price DECIMAL(10,2) NOT NULL,
    effective_from TIMESTAMPTZ NOT NULL,
    effective_to TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (contract_id, sku, effective_from)
  );
  CREATE INDEX ON contract_prices (sku);

CREATE TABLE IF NOT EXISTS clv_predictions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    historical_value DECIMAL(12,2) NOT NULL,
    predicted_value DECIMAL(12,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS subscriptions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    account_id UUID NOT NULL,
    schedule_cron VARCHAR(50) NOT NULL,
    next_run TIMESTAMPTZ NOT NULL,
    status VARCHAR(20) DEFAULT 'active'
  );
  CREATE INDEX ON subscriptions (next_run) WHERE status = 'active';

-- [deduplicated duplicate table definition: nps_responses]
CREATE TABLE IF NOT EXISTS rep_commissions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    rep_id UUID NOT NULL,
    order_id UUID NOT NULL,
    amount DECIMAL(12,2) NOT NULL,
    status VARCHAR(20) DEFAULT 'pending',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

CREATE TABLE IF NOT EXISTS geo_promotions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    country_code VARCHAR(2) NOT NULL,
    promo_code VARCHAR(50) NOT NULL,
    active BOOLEAN DEFAULT TRUE
  );
  CREATE INDEX ON geo_promotions (country_code) WHERE active = TRUE;

-- [deduplicated duplicate table definition: account_hierarchies]
CREATE TABLE IF NOT EXISTS identity_edges (
    tenant_id UUID NOT NULL,
    node_a VARCHAR(255) NOT NULL, -- e.g. cookie:xyz
    node_b VARCHAR(255) NOT NULL, -- e.g. email:buyer@corp.com
    confidence DECIMAL(3,2) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON identity_edges (node_a);

CREATE TABLE IF NOT EXISTS dynamic_price_rules (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    sku VARCHAR(100) NOT NULL,
    base_price DECIMAL(10,2) NOT NULL,
    min_stock_threshold INT NOT NULL,
    surge_multiplier DECIMAL(3,2) NOT NULL
  );

CREATE TABLE IF NOT EXISTS referrals (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    partner_id UUID NOT NULL,
    converted_order_id UUID,
    status VARCHAR(20) DEFAULT 'click',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

-- Normalized to PostgreSQL summary table (replaces incompatible ClickHouse SummingMergeTree DDL)
  CREATE TABLE IF NOT EXISTS retention_cube (
    tenant_id UUID NOT NULL,
    cohort_month DATE NOT NULL,
    activity_month DATE NOT NULL,
    active_accounts BIGINT NOT NULL DEFAULT 0,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, cohort_month, activity_month)
  );

CREATE TABLE IF NOT EXISTS product_associations (
    tenant_id UUID NOT NULL,
    base_sku VARCHAR(100) NOT NULL,
    suggested_sku VARCHAR(100) NOT NULL,
    lift_score DECIMAL(5,4) NOT NULL,
    PRIMARY KEY (tenant_id, base_sku, suggested_sku)
  );

CREATE TABLE IF NOT EXISTS email_suppressions (
    tenant_id UUID NOT NULL,
    email VARCHAR(255) NOT NULL,
    reason VARCHAR(50) NOT NULL,
    suppressed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tenant_id, email)
  );

CREATE TABLE IF NOT EXISTS account_preferences (
    account_id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL,
    opt_in BOOLEAN NOT NULL DEFAULT FALSE,
    interests JSONB DEFAULT '[]',
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );

-- [deduplicated duplicate table definition: churn_predictions]
CREATE TABLE IF NOT EXISTS loyalty_tiers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON loyalty_tiers (tenant_id);

CREATE TABLE IF NOT EXISTS replenishments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON replenishments (tenant_id);

CREATE TABLE IF NOT EXISTS volume_discounts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON volume_discounts (tenant_id);

CREATE TABLE IF NOT EXISTS quote_analytics (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON quote_analytics (tenant_id);

CREATE TABLE IF NOT EXISTS clickstream_segments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON clickstream_segments (tenant_id);

CREATE TABLE IF NOT EXISTS cart_recoveries (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON cart_recoveries (tenant_id);

CREATE TABLE IF NOT EXISTS cross_sells (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON cross_sells (tenant_id);

-- [deduplicated duplicate table definition: lead_scores]
CREATE TABLE IF NOT EXISTS rfm_clusters (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON rfm_clusters (tenant_id);

CREATE TABLE IF NOT EXISTS approval_nudges (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON approval_nudges (tenant_id);

CREATE TABLE IF NOT EXISTS contract_alerts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON contract_alerts (tenant_id);

CREATE TABLE IF NOT EXISTS ltv_cohorts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON ltv_cohorts (tenant_id);

CREATE TABLE IF NOT EXISTS catalog_indexes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON catalog_indexes (tenant_id);

CREATE TABLE IF NOT EXISTS promotion_budgets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON promotion_budgets (tenant_id);

-- [deduplicated duplicate table definition: referrals]
CREATE TABLE IF NOT EXISTS net_terms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON net_terms (tenant_id);

CREATE TABLE IF NOT EXISTS campaigns (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON campaigns (tenant_id);

CREATE TABLE IF NOT EXISTS crm_sync_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON crm_sync_logs (tenant_id);

CREATE TABLE IF NOT EXISTS data_forms (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON data_forms (tenant_id);

CREATE TABLE IF NOT EXISTS affiliate_ledgers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON affiliate_ledgers (tenant_id);

CREATE TABLE IF NOT EXISTS csat_sentiments (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON csat_sentiments (tenant_id);

CREATE TABLE IF NOT EXISTS review_solicitations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON review_solicitations (tenant_id);

CREATE TABLE IF NOT EXISTS wallets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON wallets (tenant_id);

CREATE TABLE IF NOT EXISTS event_tickets (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL,
    -- other fields
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
  );
  CREATE INDEX ON event_tickets (tenant_id);

