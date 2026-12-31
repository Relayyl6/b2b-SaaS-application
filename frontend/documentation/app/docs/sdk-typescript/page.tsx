import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview & Architecture", level: 2 },
  { id: "installation", title: "Installation & Setup", level: 2 },
  { id: "initialization", title: "Initialization & Scoping", level: 2 },
  { id: "client-ai", title: "1. AI & Decision Engine (client.ai)", level: 2 },
  { id: "client-commerce", title: "2. Commerce Workflows (client.commerce)", level: 2 },
  { id: "client-catalog", title: "3. Catalog & 3D Assets (client.catalog)", level: 2 },
  { id: "client-crm", title: "4. CRM & Net Terms (client.crm)", level: 2 },
  { id: "client-growth", title: "5. Growth & Retention (client.growth)", level: 2 },
  { id: "client-data", title: "6. Data Engineering & CDC (client.data)", level: 2 },
  { id: "client-infra", title: "7. Infrastructure & SRE (client.infrastructure)", level: 2 },
  { id: "client-security", title: "8. Security & Vault (client.security)", level: 2 },
  { id: "client-analytics", title: "9. Analytics & Cubes (client.analytics)", level: 2 },
  { id: "client-rfq", title: "10. RFQ Negotiations (client.rfq)", level: 2 },
  { id: "client-webhooks", title: "11. Webhooks & Subscriptions (client.webhooks)", level: 2 },
  { id: "client-services", title: "12. Direct Service Clients (orders, inventory, support)", level: 2 },
  { id: "error-handling", title: "Error Handling & Retries", level: 2 },
]

export default function SDKTypeScriptDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-sky-500/10 text-sky-400 border border-sky-500/20">
            TypeScript / Node.js
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            v1.4.0
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            All 14 Namespaces
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">TypeScript SDK (fabric-io)</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The official TypeScript / JavaScript SDK for the Commerce-as-a-Service (CaaS) platform. 
          Engineered for high-throughput enterprise backends, edge runtimes, and event-driven microservices. 
          Provides fully typed sub-clients for all 14 domain modules with automated tenant scoping, 
          resilient exponential retry loops, and end-to-end cryptographic integrity.
        </p>

        {/* Overview & Architecture */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview &amp; Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The <code>Fabric</code> client acts as the central orchestrator, initializing an isolated, connection-pooled 
            HTTP client that multiplexes requests across the 10 microservices behind the API Gateway. 
            Every request automatically embeds tenant Row-Level Security headers and cryptographically signs payload hashes.
          </p>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Zero Runtime Bloat</h3>
              <p className="text-xs text-muted-foreground">Built exclusively on native <code>fetch</code> (Node 18+, Bun, Deno, Vercel Edge, Cloudflare Workers).</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Strict Type Contracts</h3>
              <p className="text-xs text-muted-foreground">Over 150+ generated DTOs and OpenAPI schemas exported directly from <code>fabric-io/types</code>.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Automatic RLS Scoping</h3>
              <p className="text-xs text-muted-foreground">Every outgoing request carries verified <code>x-tenant-id</code> headers for DB isolation.</p>
            </div>
          </div>
        </section>

        {/* Installation & Setup */}
        <section id="installation" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Installation &amp; Setup</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Install <code>fabric-io</code> using your preferred package manager:
          </p>
          <DocsCodeBlock 
            language="bash"
            tabs={[
              { label: "npm", lang: "bash", code: "npm install fabric-io" },
              { label: "pnpm", lang: "bash", code: "pnpm add fabric-io" },
              { label: "yarn", lang: "bash", code: "yarn add fabric-io" },
              { label: "bun", lang: "bash", code: "bun add fabric-io" }
            ]}
          />
        </section>

        {/* Initialization & Scoping */}
        <section id="initialization" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Initialization &amp; Scoping</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Instantiate the <code>Fabric</code> class. Configuration supports sandbox testing against local microservices or production routing via the edge gateway:
          </p>
          <DocsCodeBlock 
            language="typescript"
            filename="src/caas-client.ts"
            code={`import { Fabric, FabricOptions } from 'fabric-io';

const config: FabricOptions = {
  apiKey: process.env.CAAS_SECRET_KEY!,       // sk_live_... or sk_test_...
  tenantId: process.env.CAAS_TENANT_ID,       // 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d
  environment: 'production',                  // 'production' | 'sandbox'
  baseUrl: process.env.CAAS_BASE_URL,         // Optional custom gateway URL
};

export const fabric = new Fabric(config);`}
          />
        </section>

        {/* 1. AI Client */}
        <section id="client-ai" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">1. AI &amp; Decision Engine (client.ai)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-purple-500/10 text-purple-400">7 Sub-Clients</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Provides access to ONNX machine learning models, real-time pricing elasticity algorithms, Bayesian inventory forecasting, 
            churn detection, and automated autonomous procurement agents.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Dynamic Pricing & Volume Rules ---
const pricingRule = await fabric.ai.pricing.createRule({
  rule_name: 'Aerospace Alloy Margin Guard',
  min_margin_pct: 22.5,
  max_discount_pct: 15.0,
  is_active: true
});

const calculated = await fabric.ai.pricing.computeDynamic({
  sku: 'TITANIUM-ROD-01',
  baseCost: 280.00,
  competitorPrice: 345.00,
  buyerContextId: 'acc_boeing_01'
});

// --- 2. Bayesian Demand & Stockout Forecasting ---
const demandForecast = await fabric.ai.forecasting.createDemandForecast({
  sku: 'VALVE-HYD-500',
  forecasted_units: 4500,
  period: '2026-Q4'
});

const stockoutRisk = await fabric.ai.forecasting.createInventoryForecast({
  sku: 'VALVE-HYD-500',
  warehouse_id: 'wh_frankfurt_01',
  projected_stockout_date: '2026-12-15T00:00:00Z',
  reorder_quantity: 6000
});

// --- 3. Autonomous Procurement Agents ---
const bot = await fabric.ai.procurement.createBot({
  bot_name: 'Fastener Replenishment Bot',
  category: 'Industrial Fasteners',
  target_savings_pct: 8.5,
  is_active: true
});

// --- 4. Supply Chain Digital Twin Simulation ---
const sim = await fabric.ai.digitalTwin.simulate({
  scenario_name: 'Panama Canal Drought Route Diversion',
  parameters: { lead_time_penalty_days: 14, carrier_surcharge_pct: 12.0 }
});

// --- 5. Direct Intelligent Operations ---
const search = await fabric.ai.semanticSearch({
  query: 'high pressure hydraulic fittings',
  top_k: 5
});

const fraudScore = await fabric.ai.evaluateFraudRisk({
  transaction_id: 'tx_998124',
  amount: 85000,
  ip_address: '194.25.0.1'
});`
              },
              {
                label: "cURL Equivalent",
                lang: "bash",
                code: `curl -X POST "https://api.caas-platform.com/v1/api/v1/ai/pricing/compute" \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{"sku": "TITANIUM-ROD-01", "base_cost": 280.00, "competitor_price": 345.00}'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "sku": "TITANIUM-ROD-01",
  "recommended_price": 328.50,
  "margin_pct": 24.2,
  "confidence_score": 0.94,
  "model_version": "onnx_elasticity_v3"
}`
              }
            ]}
          />
        </section>

        {/* 2. Commerce Client */}
        <section id="client-commerce" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">2. B2B Commerce Workflows (client.commerce)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-emerald-500/10 text-emerald-400">Distributed Sagas</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Coordinates distributed checkout sagas across inventory, logistics, and payments, manages multi-tier PO approval nudges, 
            blanket purchase agreements with drawdowns, and immutable double-entry ledger transactions.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Distributed Checkout Saga ---
const saga = await fabric.commerce.startCheckoutSaga({
  order_id: 'ord_b2b_99214',
  buyer_id: 'acc_transbaltic',
  reserve_stock: true,
  apply_tax: true
});
console.log('Saga State:', saga.status); // 'PENDING_PAYMENT' | 'RESERVED'

// Check saga progress or abort on timeout
const status = await fabric.commerce.getCheckoutSagaStatus(saga.id);
if (status.state === 'FAILED') {
  await fabric.commerce.abortCheckoutSaga(saga.id);
}

// --- 2. Multi-Tier PO Approval Nudges ---
await fabric.commerce.sendApprovalNudge({
  order_id: 'ord_b2b_99214',
  approver_role: 'FINANCE_DIRECTOR',
  urgent: true,
  notes: 'Order exceeds $100k threshold. Requires executive signoff.'
});

// --- 3. Blanket Purchase Agreements & Drawdowns ---
const blanket = await fabric.commerce.createBlanketOrder({
  buyer_id: 'acc_transbaltic',
  total_committed_amount: 1000000,
  start_date: '2026-01-01T00:00:00Z',
  end_date: '2026-12-31T23:59:59Z'
});

const drawdown = await fabric.commerce.drawdownBlanketOrder(blanket.id, {
  drawdown_amount: 45000,
  order_reference: 'ord_release_04',
  notes: 'Quarterly batch shipment #4'
});

// --- 4. Real-Time Tax Engine Calculation ---
const tax = await fabric.commerce.calculateTax({
  jurisdiction: 'DE',
  subtotal: 125000,
  category: 'INDUSTRIAL_MACHINERY',
  customer_vat_id: 'DE199201948'
});

// --- 5. Audit Lifecycle Trace ---
const trace = await fabric.commerce.traceOrderLifecycle('ord_b2b_99214');
console.log('Saga event steps:', trace.events);`
              },
              {
                label: "cURL Equivalent",
                lang: "bash",
                code: `curl -X POST "https://api.caas-platform.com/v1/api/v1/commerce/checkout/saga" \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{"order_id": "ord_b2b_99214", "buyer_id": "acc_transbaltic", "reserve_stock": true, "apply_tax": true}'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "saga_id": "saga_ck_889124",
  "status": "COMPLETED",
  "order_id": "ord_b2b_99214",
  "stock_reservation_id": "resv_99182",
  "tax_applied_usd": 0.00,
  "vat_exempt": true
}`
              }
            ]}
          />
        </section>

        {/* 3. Catalog Client */}
        <section id="client-catalog" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">3. Catalog &amp; 3D Matrix (client.catalog)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-blue-500/10 text-blue-400">Computer Vision &amp; 3D</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Generates USDZ/GLTF 3D assets, triggers neural photogrammetry renders, executes computer vision auto-tagging, 
            configures cross-sell graph recommendation rules, and manages database partitioning policies.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. 3D Digital Twin Mesh Generation ---
const asset3d = await fabric.catalog.generate3DAsset({
  product_id: 'prod_hydraulic_pump_40',
  source_images: [
    'https://cdn.caas-platform.com/raw/cad_front.png',
    'https://cdn.caas-platform.com/raw/cad_side.png'
  ],
  target_formats: ['gltf', 'usdz']
});

const assetStatus = await fabric.catalog.get3DAssetStatus(asset3d.id);
console.log('Rendering progress:', assetStatus.progress, '%');

// --- 2. Neural Photorealistic Render Pipeline ---
const neuralJob = await fabric.catalog.createNeuralRender({
  asset_id: asset3d.id,
  lighting_profile: 'studio_industrial',
  resolution: '4k'
});

// --- 3. Computer Vision Auto-Tagging ---
const tags = await fabric.catalog.autoTagProduct({
  image_url: 'https://cdn.caas-platform.com/catalog/gear_assembly.jpg',
  confidence_threshold: 0.88
});

// --- 4. Semantic Search Vector Configuration ---
await fabric.catalog.createSearchConfig({
  embedding_model: 'text-embedding-3-large',
  similarity_metric: 'cosine',
  hybrid_weight: 0.7
});

// --- 5. Cross-Sell Association Graph Rules ---
await fabric.catalog.createCrossSellRule({
  primary_category: 'Pneumatics',
  recommended_skus: ['HOSE-NBR-10', 'COUPLER-QUICK-BRASS'],
  min_cart_value: 500
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "id": "asset_3d_99182",
  "product_id": "prod_hydraulic_pump_40",
  "formats": {
    "gltf": "https://cdn.caas-platform.com/models/pump_40.gltf",
    "usdz": "https://cdn.caas-platform.com/models/pump_40.usdz"
  },
  "polycount": 48200,
  "status": "READY"
}`
              }
            ]}
          />
        </section>

        {/* 4. CRM Client */}
        <section id="client-crm" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">4. CRM &amp; Net Terms (client.crm)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-amber-500/10 text-amber-400">Account Hierarchies</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Underwrites corporate Net Terms credit facilities, manages hierarchical holding companies with rollup spend analytics, 
            in-app rebate wallets, contract renewal alert watchdogs, and Account-Based Marketing (ABM) pipelines.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Corporate Accounts & Subsidiary Hierarchies ---
const holdingCorp = await fabric.crm.createAccount({
  name: 'Nordic Industrial Holdings AB',
  industry: 'Heavy Manufacturing',
  domain: 'nordicindustrial.se'
});

const subsidiary = await fabric.crm.createAccount({
  name: 'Nordic Robotics Baltic OU',
  parent_id: holdingCorp.id
});

// Query rolled-up hierarchy spend across all children
const spend = await fabric.crm.getAccountHierarchySpend(holdingCorp.id);
console.log('Total Organization Spend:', spend.total_hierarchy_spend);

// --- 2. B2B Net Terms Credit Underwriting ---
const terms = await fabric.crm.createNetTerms({
  account_id: subsidiary.id,
  credit_limit: 750000,
  term_days: 60,
  grace_period_days: 10
});

// Adjust credit limit dynamically
await fabric.crm.adjustNetTerms({
  account_id: subsidiary.id,
  delta_amount: 250000,
  reason: 'Strong Q3 payment history & verified audited balance sheet'
});

// --- 3. In-App Rebate & Loyalty Wallets ---
const wallet = await fabric.crm.createWallet({
  account_id: subsidiary.id,
  currency: 'USD',
  credit_limit: 50000
});

await fabric.crm.issueWalletCredit({
  account_id: subsidiary.id,
  amount: 12500,
  reason: 'Annual Volume Tier Rebate 2026'
});

// --- 4. Contract Expiration Watchdog Alerts ---
await fabric.crm.createContractAlert({
  contract_id: 'ctr_enterprise_nordic_01',
  alert_type: 'EXPIRATION_WARNING_60_DAYS',
  threshold_value: 60,
  notify_emails: ['cfo@nordicindustrial.se', 'account-lead@caas-platform.com']
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "account_id": "acc_nordic_baltic_ou",
  "credit_limit": 1000000.00,
  "term_days": 60,
  "available_credit": 874250.00,
  "outstanding_balance": 125750.00,
  "status": "APPROVED"
}`
              }
            ]}
          />
        </section>

        {/* 5. Growth Client */}
        <section id="client-growth" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">5. Growth &amp; Retention (client.growth)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-rose-500/10 text-rose-400">Customer Lifecycle</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Powers multi-channel automated drip campaigns, cart abandonment recovery with dynamic discount incentives, 
            tiered loyalty programs, geo-fenced promotions with budget caps, surveys, NPS scoring, and affiliate partner ledgers.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Multi-Stage Drip Campaigns ---
const campaign = await fabric.growth.createCampaign({
  name: 'Q4 Machinery Inactive Buyer Re-Engagement',
  type: 'email_drip',
  budget: 25000,
  target_segment_id: 'seg_high_value_churn_risk'
});

await fabric.growth.launchCampaign(campaign.id, {
  throttle_rate_per_sec: 50
});

// --- 2. High-Value Cart Abandonment Recovery ---
await fabric.growth.triggerCartRecovery(campaign.id, {
  cart_id: 'cart_881924',
  buyer_id: 'acc_transbaltic',
  discount_code: 'RECOVER_5_PCT'
});

// --- 3. Tiered Loyalty & Multipliers ---
await fabric.growth.createLoyaltyTier({
  name: 'Platinum Procurement Council',
  min_points: 100000,
  multiplier: 1.5,
  benefits: ['Net-90 Option', 'Dedicated Logistics Concierge', 'Priority Stock Allocation']
});

// --- 4. Geo-Fenced Promotions with Strict Budget Caps ---
const promo = await fabric.growth.createPromotion({
  code: 'BENELUX2026',
  discount_type: 'percentage',
  value: 12.0,
  budget_cap: 50000
});

await fabric.growth.validateGeoPromotion({
  promo_code: 'BENELUX2026',
  country_code: 'BE',
  postal_code: '1000'
});

// --- 5. B2B Retainers & Recurring Subscriptions ---
const subscription = await fabric.growth.createSubscription({
  account_id: 'acc_transbaltic',
  plan_id: 'plan_spare_parts_retainer_tier2',
  billing_interval: 'month'
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "campaign_id": "camp_q4_reengage_88",
  "status": "LAUNCHED",
  "recipients_queued": 1420,
  "throttle_rate_per_sec": 50,
  "expected_duration_minutes": 0.47
}`
              }
            ]}
          />
        </section>

        {/* 6. Data Engineering Client */}
        <section id="client-data" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">6. Data Engineering &amp; CDC (client.data)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-cyan-500/10 text-cyan-400">Zero-ETL &amp; CDC</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manages Debezium Change Data Capture pipelines into ClickHouse, schema evolution registries, 
            privacy-preserving clean room queries, Apache Arrow Flight data transfers, and Parquet datalake exports.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Zero-ETL Replication Pipeline ---
const pipeline = await fabric.data.createEtlPipeline({
  source_connection: 'postgresql://master-db:5432/orders_db',
  target_warehouse: 'clickhouse://ch-cluster:9000/analytics',
  replication_mode: 'incremental_cdc',
  sync_frequency_seconds: 5
});

await fabric.data.runEtlPipeline(pipeline.id, { incremental: true });

// --- 2. Central Schema Registry & Inference ---
const schema = await fabric.data.createSchema({
  entity_name: 'telemetry_rfid_event',
  fields: [
    { name: 'pallet_id', type: 'string', required: true },
    { name: 'rssi_dbm', type: 'integer', required: true },
    { name: 'antenna_id', type: 'string', required: true }
  ],
  compatibility_mode: 'BACKWARD_TRANSITIVE'
});

// Automatically infer schema from sample JSON payload
const inferred = await fabric.data.inferSchema({
  sample_payload: { sensor_id: 'sn_99', reading_celsius: 42.1 }
});

// --- 3. Arrow Flight & Parquet Lakehouse Exports ---
await fabric.data.exportParquet({
  dataset: 'orders_2026_q3',
  compression: 'SNAPPY'
});

// --- 4. Data Lineage & Quality Scans ---
const qualityScan = await fabric.data.runDataQualityScan({
  target_dataset: 'orders_db.invoices',
  assertions: ['amount_due >= 0', 'currency IN ("USD", "EUR", "GBP")']
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "pipeline_id": "etl_orders_ch_01",
  "status": "RUNNING",
  "cdc_replication_lag_ms": 142,
  "rows_synced_last_minute": 8520,
  "target_table": "analytics.orders_cdc"
}`
              }
            ]}
          />
        </section>

        {/* 7. Infrastructure Client */}
        <section id="client-infra" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">7. Infrastructure &amp; SRE (client.infrastructure)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-orange-500/10 text-orange-400">Edge &amp; SRE</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Deploys serverless edge compute functions, scales virtual analytical warehouses, monitors transactional outbox relay queues, 
            synchronizes multi-region edge nodes, and ingests enterprise ERP inventory dumps.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Serverless Compute Functions ---
const edgeFn = await fabric.infrastructure.createFunction({
  name: 'custom-vat-validator-fn',
  runtime: 'nodejs20.x',
  code_bundle_url: 'https://cdn.caas-platform.com/functions/vat_validator.zip',
  memory_mb: 256,
  timeout_seconds: 5
});

// --- 2. Virtual Analytical Warehouses ---
const warehouse = await fabric.infrastructure.createWarehouse({
  name: 'q4_heavy_reporting_cluster',
  cluster_size: 'XLARGE',
  auto_suspend_minutes: 15
});

// --- 3. Transactional Outbox Relay Telemetry ---
const outbox = await fabric.infrastructure.getOutboxMetrics();
console.log('Average relay latency:', outbox.avg_latency_ms, 'ms');
console.log('Pending events:', outbox.pending_records);

// --- 4. Multi-Region Edge Node Synchronization ---
await fabric.infrastructure.triggerEdgeSync({
  edge_node_id: 'node_frankfurt_eu_01',
  sync_target: 'node_singapore_ap_01',
  direction: 'BIDIRECTIONAL'
});

// --- 5. Bulk ERP Inventory Batch Ingestion ---
await fabric.infrastructure.ingestErpInventory({
  source_system: 'SAP_S4HANA_PRD',
  batch_id: 'batch_20261125_01',
  records: [
    { sku: 'BEARING-CR-45', qty: 15000, wh: 'wh_stuttgart' },
    { sku: 'SEAL-NBR-90', qty: 85000, wh: 'wh_stuttgart' }
  ]
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "ingest_job_id": "ingest_sap_99182",
  "records_processed": 100000,
  "status": "COMPLETED",
  "duration_ms": 1420
}`
              }
            ]}
          />
        </section>

        {/* 8. Security Client */}
        <section id="client-security" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">8. Security &amp; Vault (client.security)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-red-500/10 text-red-400">Zero-Trust &amp; KMS</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Configures column-level envelope encryption with AWS KMS / GCP KMS, provides ephemeral zero-trust vault tokenization, 
            triggers automated PII masking jobs, and enforces sovereign data residency compliance policies.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Zero-Trust Ephemeral Vault Tokenization ---
const token = await fabric.security.tokenize({
  token_type: 'TAX_IDENTIFIER',
  data: { vat_number: 'DE992819284', tax_id: '88/192/00192' },
  ttl_seconds: 3600 // 1 hour expiration
});
console.log('Vault Token:', token.token); // tok_vault_99182...

// --- 2. Column-Level KMS Envelope Encryption ---
await fabric.security.createEncryptionColumn({
  table: 'customer_bank_accounts',
  column: 'iban_encrypted',
  algorithm: 'AES_256_GCM'
});

// --- 3. Automated PII Masking Pipeline ---
const maskingJob = await fabric.security.triggerMaskingJob({
  table_name: 'buyer_leads',
  column_name: 'phone_number',
  masking_rule: 'HASH_SHA256_PREFIX_PRESERVE'
});

// --- 4. Cross-Channel Identity Resolution (CDP) ---
const identity = await fabric.security.resolveIdentity({
  primary_identifier: 'purchasing@vikinglogistics.no',
  identity_type: 'CORPORATE_EMAIL',
  traits: { duns_number: '98-291-0928', company: 'Viking Logistics AS' }
});

// --- 5. Sovereign Data Residency Policies ---
await fabric.security.createResidencyPolicy({
  region: 'eu-west-1',
  allowed_jurisdictions: ['DE', 'FR', 'NL', 'SE', 'NO'],
  data_classification: 'RESTRICTED_PII',
  is_enforced: true
});`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "token": "tok_vault_99182a4c",
  "expires_at": "2026-11-25T23:30:00Z",
  "token_type": "TAX_IDENTIFIER",
  "created_at": "2026-11-25T22:30:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 9. Analytics Client */}
        <section id="client-analytics" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">9. Analytics &amp; Cubes (client.analytics)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-teal-500/10 text-teal-400">TimescaleDB &amp; OLAP</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Builds multi-dimensional OLAP cubes, deploys materialized analytical views, executes cost-aware SQL queries, 
            computes RFM clustering, tracks real-time active cart session streams, and monitors margin guardrails.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Multi-Dimensional Analytical Cube ---
const cube = await fabric.analytics.createCube({
  name: 'sales_by_dimension_cube',
  dimensions: ['tenant_id', 'product_category', 'region', 'buyer_tier'],
  measures: ['gmv_usd', 'margin_usd', 'order_volume', 'avg_fulfillment_hours']
});

// --- 2. Cost-Aware Query Execution ---
const queryResult = await fabric.analytics.executeCostAwareQuery({
  query: 'SELECT region, SUM(gmv_usd) FROM sales_by_dimension_cube GROUP BY region',
  max_cost_usd: 1.50,
  prefer_cached: true
});

// --- 3. Privacy-Preserving Clean Room Query ---
const cleanRoomResult = await fabric.analytics.executeCleanRoomQuery({
  query: 'SELECT industry, AVG(margin_pct) FROM platform_tenants GROUP BY industry',
  allowed_parties: ['org_nordic_consortium'],
  differential_privacy_epsilon: 0.5
});

// --- 4. RFM Customer Segmentation Clustering ---
await fabric.analytics.createRfmScore({
  customer_id: 'acc_transbaltic',
  recency: 4,
  frequency: 85,
  monetary: 450000,
  rfm_segment: 'CHAMPIONS'
});

// --- 5. Real-Time Active Cart Stream Telemetry ---
const stream = await fabric.analytics.getActiveCartsStream();
console.log('Live Abandoned Carts in Checkout:', stream.total_active);`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "cube_id": "cube_sales_dim_01",
  "status": "MATERIALIZED",
  "cardinality": 420000,
  "refresh_frequency": "5m",
  "last_refreshed_at": "2026-11-25T22:25:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 10. RFQ Client */}
        <section id="client-rfq" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">10. RFQ Negotiations (client.rfq)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-indigo-500/10 text-indigo-400">Bid Cycle</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manages the complete lifecycle of B2B Requests for Quotes (RFQs): request submission, supplier quote submissions, 
            formal counter-proposals, approval/rejection reasons, and cryptographic audit logs.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Create & Submit RFQ Request ---
const rfq = await fabric.rfq.create({
  buyer_id: 'acc_transbaltic',
  items: [
    { sku: 'VALVE-TITANIUM-80', requested_quantity: 500, target_unit_price: 380.00 }
  ],
  delivery_deadline: '2026-12-31T00:00:00Z',
  notes: 'Requires ISO 9001 compliance certificate'
});

// Submit into active supplier bidding pool
await fabric.rfq.submit(rfq.id, { reason: 'Ready for vendor quotes' });

// --- 2. Supplier Submits Quote ---
const quote = await fabric.rfq.createQuote(rfq.id, {
  supplier_id: 'supp_nordic_valves',
  quoted_total: 185000,
  valid_until: '2026-12-15T00:00:00Z',
  line_items: [
    { sku: 'VALVE-TITANIUM-80', quantity: 500, unit_price: 370.00, lead_time_days: 14 }
  ]
});

// --- 3. Accept Quote & Lock Terms ---
await fabric.rfq.acceptQuote(quote.id, {
  reason: 'Best unit price and fast 14-day turnaround'
});

// --- 4. Audit Trail Verification ---
const auditLog = await fabric.rfq.getAuditLog(rfq.id);
console.log('RFQ State Transitions:', auditLog);`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "quote_id": "quote_nv_88192",
  "rfq_id": "rfq_b2b_99214",
  "supplier_id": "supp_nordic_valves",
  "quoted_total": 185000.00,
  "status": "ACCEPTED",
  "converted_to_order_id": "ord_b2b_11928"
}`
              }
            ]}
          />
        </section>

        {/* 11. Webhooks Client */}
        <section id="client-webhooks" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">11. Webhooks &amp; Subscriptions (client.webhooks)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-pink-500/10 text-pink-400">HMAC-SHA256</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Registers durable webhook delivery subscriptions, rotates HMAC signing secrets, executes roundtrip delivery latency diagnostics, 
            and manually triggers DLQ redelivery for stalled endpoints.
          </p>
          <DocsCodeBlock 
            language="typescript"
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// --- 1. Register Webhook Subscription ---
const webhook = await fabric.webhooks.create({
  url: 'https://hub.enterprise.com/api/v1/caas-events',
  events: [
    'order.created', 
    'order.saga.completed', 
    'rfq.quote.submitted',
    'net_terms.credit_adjusted'
  ],
  secret: '<YOUR_WEBHOOK_SECRET>'
});

// --- 2. Test Delivery & Measure Roundtrip Latency ---
const diagnostic = await fabric.webhooks.testDelivery(webhook.id);
console.log('Delivered:', diagnostic.delivered);
console.log('Roundtrip Latency:', diagnostic.latency_ms, 'ms');

// --- 3. Trigger Dead Letter Queue Redelivery ---
const redelivery = await fabric.webhooks.triggerRedelivery(webhook.id);
console.log('Redelivery triggered:', redelivery.message);`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "id": "wh_sub_99182",
  "url": "https://hub.enterprise.com/api/v1/caas-events",
  "status": "ACTIVE",
  "events": ["order.created", "order.saga.completed", "rfq.quote.submitted"],
  "created_at": "2026-11-25T22:30:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 12. Direct Service Clients */}
        <section id="client-services" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <h2 className="text-2xl font-semibold tracking-tight">12. Direct Service Clients (orders, inventory, support)</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-slate-500/10 text-slate-400">Microservice Direct</span>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Direct specialized clients mapped to dedicated microservices for targeted point-to-point queries:
          </p>
          <DocsCodeBlock 
            language="typescript"
            filename="src/direct-clients.ts"
            code={`// --- 1. Orders Service Direct (client.orders) ---
const trace = await fabric.orders.getTrace({ order_id: 'ord_99214' });
const orderHistory = await fabric.orders.getHistory({ entity_id: 'ord_99214', limit: 20 });
await fabric.orders.sendApprovalNudge({ order_id: 'ord_99214', urgent: true });

// --- 2. Inventory Service Direct (client.inventory) ---
const stockHistory = await fabric.inventory.getHistory({ sku: 'BEARING-CR-45', limit: 50 });
const stockForecast = await fabric.inventory.getForecast({ sku: 'BEARING-CR-45', warehouse_id: 'wh_frankfurt' });

// --- 3. AI Support Triage Service (client.support) ---
const triage = await fabric.support.triageTicket({
  ticket_id: 'tkt_88192',
  message: 'Hydraulic pump pressure sensor is throwing error code E-402 on cold start.',
  customer_id: 'acc_transbaltic'
});
console.log('AI Sentiment & Priority:', triage.priority, triage.routing_category);`}
          />
        </section>

        {/* Error Handling & Retries */}
        <section id="error-handling" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Error Handling &amp; Retries</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The SDK automatically maps HTTP error statuses to strongly-typed exceptions. 
            Transient network errors (502, 503, 504) and 429 Rate Limits are retried automatically with exponential backoff:
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`import { Fabric } from 'fabric-io';

try {
  const result = await fabric.commerce.startCheckoutSaga({
    order_id: 'ord_nonexistent',
    buyer_id: 'acc_transbaltic',
    reserve_stock: true,
    apply_tax: true
  });
} catch (error: any) {
  // Check HTTP status code
  if (error.status === 404) {
    console.error('Resource not found:', error.message);
  } else if (error.status === 429) {
    console.warn('Rate limited. Retry after:', error.retryAfterSeconds);
  } else {
    console.error('Unexpected CaaS error:', error);
  }
}`}
          />
        </section>
      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-12 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
