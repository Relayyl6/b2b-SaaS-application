import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Cpu, TrendingDown, ShieldAlert, Bot, Webhook, Zap, Activity, GitBranch } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "ai-architecture", title: "ONNX Dynamic Pricing & Inference Diagram", level: 2 },
  { id: "dynamic-pricing", title: "ONNX Dynamic Pricing Engine & Guardrails", level: 2 },
  { id: "time-series-forecasting", title: "Bayesian Demand & Stockout Forecasting", level: 2 },
  { id: "churn-and-fraud", title: "Churn Risk & Fraud Feature Store", level: 2 },
  { id: "digital-twins", title: "Digital Twin Supply Chain Simulations", level: 2 },
  { id: "procurement-bots", title: "Autonomous Procurement Bots", level: 2 },
  { id: "durable-webhooks", title: "Durable Webhooks & HMAC Verification", level: 2 },
]

export default function AiApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Badge */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-purple-500/10 text-purple-400 border border-purple-500/20 flex items-center gap-1.5">
              <Cpu className="h-3 w-3" />
              <span>Machine Learning &amp; Inference Engine</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            AI, Forecasting &amp; Digital Twin API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Enterprise machine learning, ONNX algorithmic dynamic pricing, Bayesian time-series demand forecasting, 
            supply chain digital twin simulations, autonomous procurement bots, and durable webhook event streaming.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The AI subsystem combines ONNX dynamic pricing engines with PostgreSQL pgvector embeddings and 
            Bayesian time-series estimators. All ML models run inside an embedded microsecond inference runtime 
            guaranteeing sub-10ms response times under 50,000+ requests per second.
          </p>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-6">
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-purple-400 font-bold text-lg mb-1">&lt;3ms ONNX</div>
              <div className="text-xs text-muted-foreground">In-process ONNX runtime evaluates dynamic quotes with zero HTTP network hops</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-blue-400 font-bold text-lg mb-1">pgvector HNSW</div>
              <div className="text-xs text-muted-foreground">Semantic product search and visual defect vector lookups directly in SQL</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-emerald-400 font-bold text-lg mb-1">HMAC Webhooks</div>
              <div className="text-xs text-muted-foreground">Durable event fan-out with SHA-256 signatures and dead-letter queue (DLQ)</div>
            </div>
          </div>
        </section>

        {/* Expo-Style Diagram: ONNX Dynamic Pricing & Feature Store Architecture */}
        <section id="ai-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            ONNX Dynamic Pricing &amp; Inference Diagram
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            Real-time inference flow from quote request to margin guardrail enforcement:
          </p>

          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              <div className="grid grid-cols-3 gap-4 mb-4">
                {/* Box 1: RFQ Quote Request */}
                <div className="rounded-xl border border-zinc-700 bg-zinc-900/90 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-zinc-200 mb-1 flex items-center justify-center gap-1.5">
                    <Zap className="h-3.5 w-3.5 text-blue-400" />
                    <span>Quote Request</span>
                  </div>
                  <div className="text-[11px] text-zinc-400 font-mono">
                    SKU, Base Cost, Volume,<br />
                    Competitor Scraping Price
                  </div>
                </div>

                {/* Box 2: ONNX Engine */}
                <div className="rounded-xl border border-purple-500/50 bg-purple-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-purple-400 mb-1 flex items-center justify-center gap-1.5">
                    <Cpu className="h-3.5 w-3.5 text-purple-400" />
                    <span>ONNX Dynamic Engine</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Inference Runtime<br />
                    Demand Elasticity Curve
                  </div>
                </div>

                {/* Box 3: Margin Guardrail Check */}
                <div className="rounded-xl border border-emerald-500/50 bg-emerald-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-emerald-400 mb-1 flex items-center justify-center gap-1.5">
                    <Activity className="h-3.5 w-3.5 text-emerald-400" />
                    <span>Margin Guardrail</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Enforces Min Margin 18.5%<br />
                    Clamps Max Discount 25%
                  </div>
                </div>
              </div>

              {/* Data Flow */}
              <div className="bg-zinc-900/40 rounded-xl p-3 border border-zinc-800 text-[11px] font-mono space-y-2">
                <div className="flex items-center justify-between text-zinc-400">
                  <span>1. Inbound Quote Vector:</span>
                  <span className="text-zinc-300">Feature vector assembled from TimescaleDB feature store in 0.8ms</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>2. ONNX Neural Pass:</span>
                  <span className="text-purple-300">Predicts optimal price maximizing conversion and revenue yield</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>3. Guardrail Enforcement:</span>
                  <span className="text-emerald-300">Validates pricing bounds before outputting approved price to buyer</span>
                </div>
              </div>

            </div>
          </div>
        </section>

        {/* 1. Dynamic Pricing */}
        <section id="dynamic-pricing" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              ONNX Dynamic Pricing Engine &amp; Guardrails
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage margin protection boundaries, competitor benchmark scrapers, and tiered bulk purchase discounts:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// 1. Provision Pricing Guardrail Rule
const rule = await fabric.ai.pricing.createRule({
  rule_name: 'Industrial Bearing Margin Guard',
  category: 'Bearings',
  min_margin_pct: 18.5,
  max_discount_pct: 25.0,
  is_active: true
});

console.log('Guardrail Rule ID:', rule.id);

// 2. Compute Real-Time Dynamic Price Quote
const quote = await fabric.ai.pricing.computePrice({
  sku: 'BEARING-CR-45',
  base_cost: 32.00,
  competitor_price: 44.50,
  current_demand_index: 1.25
});

console.log('Approved Dynamic Price:', quote.final_unit_price);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/ai/pricing/rules \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "rule_name": "Industrial Bearing Margin Guard",
    "category": "Bearings",
    "min_margin_pct": 18.5,
    "max_discount_pct": 25.0,
    "is_active": true
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "rule_guard_bearings_01",
  "rule_name": "Industrial Bearing Margin Guard",
  "min_margin_pct": 18.5,
  "max_discount_pct": 25.0,
  "enforcement_mode": "STRICT_HARD_LIMIT",
  "status": "ACTIVE",
  "created_at": "2026-11-25T15:15:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. Bayesian Forecasting */}
        <section id="time-series-forecasting" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Bayesian Demand &amp; Stockout Forecasting
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Evaluate time-series projections and warehouse stockout forecasts with continuous ML model adjustments:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Generate Bayesian Stockout Projection
const forecast = await fabric.ai.forecasting.createInventoryForecast({
  sku: 'BEARING-CR-45',
  warehouse_id: 'wh_frankfurt_01',
  projected_stockout_date: '2026-12-15T12:00:00Z',
  reorder_quantity: 5000
});

console.log('Projected Stockout Date:', forecast.projected_stockout_date);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/ai/inventory-forecast \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "sku": "BEARING-CR-45",
    "warehouse_id": "wh_frankfurt_01",
    "projected_stockout_date": "2026-12-15T12:00:00Z",
    "reorder_quantity": 5000
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "forecast_id": "fc_wh_fra_bearing_45",
  "sku": "BEARING-CR-45",
  "warehouse_id": "wh_frankfurt_01",
  "current_inventory": 1840,
  "daily_burn_rate": 142.5,
  "confidence_interval_95": ["2026-12-13T00:00:00Z", "2026-12-18T00:00:00Z"],
  "recommended_po_units": 5000
}`
              }
            ]}
          />
        </section>

        {/* 3. Churn and Fraud */}
        <section id="churn-and-fraud" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-rose-500/10 text-rose-400 font-mono text-xs font-bold border border-rose-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Churn Risk &amp; Fraud Feature Store
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Compute real-time buyer churn probability vectors and maintain high-throughput streaming fraud features:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Ingest High-Frequency Streaming Fraud Feature
await fabric.ai.features.ingestFraudFeature({
  entity_id: 'usr_991823',
  entity_type: 'user',
  feature_name: 'rapid_checkout_velocity_1h',
  feature_value: '12.0',
  risk_weight: 0.85
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/ai/fraud-features \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "entity_id": "usr_991823",
    "entity_type": "user",
    "feature_name": "rapid_checkout_velocity_1h",
    "feature_value": "12.0",
    "risk_weight": 0.85
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "feature_record_id": "feat_rec_88192",
  "entity_id": "usr_991823",
  "feature_name": "rapid_checkout_velocity_1h",
  "anomaly_detected": false,
  "risk_score_delta": +0.12,
  "stored_at": "2026-11-25T15:20:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 4. Digital Twins */}
        <section id="digital-twins" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-cyan-500/10 text-cyan-400 font-mono text-xs font-bold border border-cyan-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Digital Twin Supply Chain Simulations
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Execute, analyze, and manage Monte Carlo supply chain disruption models and route stress tests:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Trigger Monte Carlo Disruption Simulation
const sim = await fabric.ai.digitalTwin.triggerSimulation({
  simulation_name: 'Suez Canal Disruption + 20% Freight Hike',
  scenario_params: {
    lead_time_multiplier: 1.45,
    fuel_surcharge_pct: 20.0
  }
});

console.log('Simulation ID:', sim.simulation_id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/ai/digital-twin/simulate \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "simulation_name": "Suez Canal Disruption + 20% Freight Hike",
    "scenario_params": {
      "lead_time_multiplier": 1.45,
      "fuel_surcharge_pct": 20.0
    }
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "simulation_id": "sim_01j989912",
  "iterations_executed": 10000,
  "projected_inventory_depletion_risk": 0.38,
  "projected_cost_increase_usd": 128450.00,
  "recommended_contingency_stock_units": 8500
}`
              }
            ]}
          />
        </section>

        {/* 5. Autonomous Procurement Bots */}
        <section id="procurement-bots" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Autonomous Procurement Bots
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Configure automated supplier negotiation agents and RFQ discount counter-offer policies:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Provision Autonomous Procurement Negotiation Agent
const bot = await fabric.ai.procurement.createBot({
  bot_name: 'Rotational Cast Iron Negotiator',
  target_discount_pct: 12.5,
  max_negotiation_rounds: 4,
  auto_approve_threshold: 50000.00
});

console.log('Agent Provisioned:', bot.bot_id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/ai/procurement/bots \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "bot_name": "Rotational Cast Iron Negotiator",
    "target_discount_pct": 12.5,
    "max_negotiation_rounds": 4,
    "auto_approve_threshold": 50000.00
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "bot_id": "bot_proc_iron_01",
  "bot_name": "Rotational Cast Iron Negotiator",
  "status": "READY_ACTIVE",
  "rounds_completed": 0,
  "created_at": "2026-11-25T15:25:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 6. Durable Webhooks */}
        <section id="durable-webhooks" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              6
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Durable Webhooks &amp; HMAC Verification
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Subscribe to domain events with HMAC-SHA256 signature enforcement and exponential backoff retry policies:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Register Webhook Subscription
const webhook = await fabric.webhooks.create({
  url: 'https://partner-hub.enterprise.com/webhooks/events',
  events: ['order.created', 'invoice.paid', 'inventory.threshold_breached'],
  secret: '<YOUR_WEBHOOK_SECRET>'
});

console.log('Webhook Registered:', webhook.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/webhooks \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "url": "https://partner-hub.enterprise.com/webhooks/events",
    "events": ["order.created", "invoice.paid", "inventory.threshold_breached"],
    "secret": "<YOUR_WEBHOOK_SECRET>"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "wh_01j990012",
  "url": "https://partner-hub.enterprise.com/webhooks/events",
  "events": ["order.created", "invoice.paid", "inventory.threshold_breached"],
  "status": "ACTIVE",
  "signing_secret": "<YOUR_WEBHOOK_SECRET>",
  "created_at": "2026-11-25T15:28:00Z"
}`
              }
            ]}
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
