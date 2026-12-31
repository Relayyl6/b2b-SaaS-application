import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview & Features", level: 2 },
  { id: "installation", title: "Installation & Requirements", level: 2 },
  { id: "initialization", title: "Async Initialization & Scoping", level: 2 },
  { id: "ai-module", title: "AI & Decision Engine (client.ai)", level: 2 },
  { id: "commerce-module", title: "Commerce & Sagas (client.commerce)", level: 2 },
  { id: "catalog-module", title: "Catalog & 3D Assets (client.catalog)", level: 2 },
  { id: "crm-module", title: "CRM & Net Terms (client.crm)", level: 2 },
  { id: "growth-module", title: "Growth & Retention (client.growth)", level: 2 },
  { id: "data-module", title: "Data Engineering & CDC (client.data)", level: 2 },
  { id: "infra-module", title: "Infrastructure & SRE (client.infrastructure)", level: 2 },
  { id: "security-module", title: "Security & Vault (client.security)", level: 2 },
  { id: "analytics-module", title: "Analytics & Cubes (client.analytics)", level: 2 },
  { id: "rfq-module", title: "RFQ & Bidding (client.rfq)", level: 2 },
  { id: "webhooks-module", title: "Webhooks (client.webhooks)", level: 2 },
  { id: "errors", title: "Error Handling & Retries", level: 2 },
]

export default function SDKPythonDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-amber-500/10 text-amber-400 border border-amber-500/20">
            Python 3.9+
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            v1.4.0
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            asyncio &amp; Pydantic v2
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Python SDK (`caas-platform`)</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The official asynchronous Python client library for the Commerce-as-a-Service (CaaS) platform. 
          Built on <code>httpx</code>, <code>asyncio</code>, and Pydantic v2 models, offering non-blocking enterprise 
          integrations across all 14 platform subsystems with automated tenant isolation and connection pooling.
        </p>

        {/* Overview & Features */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview &amp; Features</h2>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Async First (httpx)</h3>
              <p className="text-xs text-muted-foreground">High-performance async/await interface with HTTP/2 and persistent connection pooling.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Pydantic v2 Models</h3>
              <p className="text-xs text-muted-foreground">Strict runtime payload validation with autocomplete and type checking in VS Code/PyCharm.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Tenant Isolation</h3>
              <p className="text-xs text-muted-foreground">Transparent injection of multi-tenant <code>x-tenant-id</code> headers for PostgreSQL RLS.</p>
            </div>
          </div>
        </section>

        {/* Installation */}
        <section id="installation" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Installation &amp; Requirements</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Requires Python 3.9 or newer. Install from PyPI or using your package manager of choice:
          </p>
          <DocsCodeBlock 
            language="bash"
            tabs={[
              { label: "pip", lang: "bash", code: "pip install caas-platform" },
              { label: "poetry", lang: "bash", code: "poetry add caas-platform" },
              { label: "uv", lang: "bash", code: "uv add caas-platform" }
            ]}
          />
        </section>

        {/* Async Initialization & Scoping */}
        <section id="initialization" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Async Initialization &amp; Scoping</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Initialize the client with your secret API key. Use the asynchronous context manager for automated resource teardown:
          </p>
          <DocsCodeBlock 
            language="python"
            filename="client_setup.py"
            code={`import os
import asyncio
from caas import CaaSClient

async def main():
    async with CaaSClient(
        api_key=os.environ["CAAS_SECRET_KEY"],       # sk_live_...
        tenant_id=os.environ.get("CAAS_TENANT_ID"),  # UUID for RLS
        environment="production",                    # "production" | "sandbox"
        timeout=15.0                                 # connection timeout in seconds
    ) as client:
        # All client subsystems ready for async execution
        pass

if __name__ == "__main__":
    asyncio.run(main())`}
          />
        </section>

        {/* AI Module */}
        <section id="ai-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">AI &amp; Decision Engine (`client.ai`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Execute dynamic ONNX pricing calculations, Bayesian demand forecasts, and supply chain digital twin simulations:
          </p>
          <DocsCodeBlock 
            language="python"
            tabs={[
              {
                label: "Python SDK",
                lang: "python",
                code: `# 1. Compute dynamic price recommendation
quote = await client.ai.pricing.compute_dynamic(
    sku="HYD-PUMP-200",
    base_cost=140.00,
    competitor_price=195.00,
    buyer_context_id="acc_transbaltic"
)
print(f"Recommended Price: USD {quote.recommended_price:.2f} (Margin: {quote.margin_pct}%)")

# 2. Generate Bayesian demand forecast
demand = await client.ai.forecasting.create_demand_forecast(
    sku="VALVE-TITANIUM-80",
    forecasted_units=5000,
    period="2026-Q4"
)

# 3. Simulate supply chain bottleneck with digital twin
simulation = await client.ai.digital_twin.simulate(
    scenario_name="Suez Canal Route Disruption",
    parameters={"lead_time_multiplier": 1.45, "port_congestion_index": 8.2}
)

# 4. Evaluate transaction fraud risk
fraud = await client.ai.evaluate_fraud_risk(
    transaction_id="tx_998124",
    amount=75000.00,
    ip_address="194.25.0.1"
)`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "sku": "HYD-PUMP-200",
  "recommended_price": 174.50,
  "margin_pct": 24.6,
  "confidence_score": 0.96,
  "model_version": "onnx_pricing_v4"
}`
              }
            ]}
          />
        </section>

        {/* Commerce Module */}
        <section id="commerce-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Commerce &amp; Sagas (`client.commerce`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Coordinate two-phase checkout sagas, issue PO approval nudges, manage blanket agreements, and calculate taxes:
          </p>
          <DocsCodeBlock 
            language="python"
            tabs={[
              {
                label: "Python SDK",
                lang: "python",
                code: `# 1. Start distributed checkout saga
saga = await client.commerce.start_checkout_saga(
    order_id="ord_b2b_99214",
    buyer_id="acc_transbaltic",
    reserve_stock=True,
    apply_tax=True
)
print(f"Saga Status: {saga.status}")

# 2. Multi-tier PO approval nudge
await client.commerce.send_approval_nudge(
    order_id="ord_b2b_99214",
    approver_role="FINANCE_DIRECTOR",
    urgent=True,
    notes="Exceeds $100k threshold. Awaiting executive signoff."
)

# 3. Establish Blanket Purchase Agreement
blanket = await client.commerce.create_blanket_order(
    buyer_id="acc_transbaltic",
    total_committed_amount=1_000_000,
    start_date="2026-01-01T00:00:00Z",
    end_date="2026-12-31T23:59:59Z"
)

# 4. Drawdown release against blanket order
drawdown = await client.commerce.drawdown_blanket_order(
    blanket_id=blanket.id,
    drawdown_amount=50_000,
    order_reference="ord_release_04"
)`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "saga_id": "saga_ck_889124",
  "status": "COMPLETED",
  "order_id": "ord_b2b_99214",
  "stock_reservation_id": "resv_99182"
}`
              }
            ]}
          />
        </section>

        {/* Catalog Module */}
        <section id="catalog-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Catalog &amp; 3D Assets (`client.catalog`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Trigger GLTF/USDZ 3D mesh photogrammetry generation, neural raytrace renders, and computer vision auto-tagging:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Trigger 3D CAD mesh reconstruction
asset_3d = await client.catalog.generate_3d_asset(
    product_id="prod_hydraulic_pump_40",
    source_images=[
        "https://cdn.caas-platform.com/raw/cad_front.png",
        "https://cdn.caas-platform.com/raw/cad_side.png"
    ],
    target_formats=["gltf", "usdz"]
)

# Check rendering completion status
status = await client.catalog.get_3d_asset_status(asset_3d.id)
print(f"Progress: {status.progress}% ({status.status})")

# Execute computer vision auto-tagging
tags = await client.catalog.auto_tag_product(
    image_url="https://cdn.caas-platform.com/catalog/gear_assembly.jpg",
    confidence_threshold=0.85
)`}
          />
        </section>

        {/* CRM Module */}
        <section id="crm-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">CRM &amp; Net Terms (`client.crm`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Underwrite Net Terms credit facilities, manage parent-subsidiary hierarchies, and issue in-app rebate credits:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Underwrite B2B Net-60 credit terms facility
terms = await client.crm.create_net_terms(
    account_id="acc_transbaltic",
    credit_limit=750_000,
    term_days=60,
    grace_period_days=10
)

# Query rollup spend across all subsidiaries
spend = await client.crm.get_account_hierarchy_spend("acc_transbaltic_holdings")
print(f"Total Organization Spend: USD {spend.total_hierarchy_spend:,.2f}")

# Issue volume rebate incentive into buyer wallet
await client.crm.issue_wallet_credit(
    account_id="acc_transbaltic",
    amount=15_000,
    reason="Q3 Volume Tier Attainment Rebate"
)`}
          />
        </section>

        {/* Growth Module */}
        <section id="growth-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Growth &amp; Retention (`client.growth`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Automate marketing drips, recover abandoned carts with dynamic incentives, and configure geo-fenced promotions:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Launch automated drip sequence with throttle protection
campaign = await client.growth.create_campaign(
    name="Q4 Machinery Inactive Buyer Re-Engagement",
    type="email_drip",
    budget=20_000,
    target_segment_id="seg_churn_risk"
)
await client.growth.launch_campaign(campaign.id, throttle_rate_per_sec=40)

# Recover high-value cart with coupon
await client.growth.trigger_cart_recovery(
    campaign_id=campaign.id,
    cart_id="cart_881924",
    buyer_id="acc_transbaltic",
    discount_code="SAVE_5_PCT"
)`}
          />
        </section>

        {/* Data Module */}
        <section id="data-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Data Engineering &amp; CDC (`client.data`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage Debezium CDC pipelines, schema registry definitions, and snappy-compressed Parquet exports:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Configure Zero-ETL CDC pipeline into ClickHouse
pipeline = await client.data.create_etl_pipeline(
    source_connection="postgresql://master-db:5432/orders_db",
    target_warehouse="clickhouse://ch-cluster:9000/analytics",
    replication_mode="incremental_cdc"
)

# Export columnar Parquet dataset to lakehouse
await client.data.export_parquet(
    dataset="orders_2026_q3",
    compression="SNAPPY"
)`}
          />
        </section>

        {/* Infrastructure Module */}
        <section id="infra-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Infrastructure &amp; SRE (`client.infrastructure`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Deploy serverless compute functions, virtual warehouses, and monitor transactional outbox relay queues:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Check transactional outbox lag and health
outbox = await client.infrastructure.get_outbox_metrics()
print(f"Average Relay Latency: {outbox.avg_latency_ms} ms | Pending: {outbox.pending_records}")

# Bulk ingest ERP inventory updates (SAP S/4HANA)
await client.infrastructure.ingest_erp_inventory(
    source_system="SAP_S4HANA_PRD",
    batch_id="batch_20261125_01",
    records=[{"sku": "BEARING-CR-45", "qty": 15000, "wh": "wh_stuttgart"}]
)`}
          />
        </section>

        {/* Security Module */}
        <section id="security-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Security &amp; Vault (`client.security`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Tokenize sensitive tax payloads into ephemeral vaults and enforce sovereign GDPR data residency policies:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Tokenize sensitive tax data into zero-trust vault
token = await client.security.tokenize(
    data={"vat_number": "DE992819284", "tax_id": "88/192/00192"},
    ttl_seconds=3600,
    token_type="TAX_IDENTIFIER"
)
print(f"Vault Token: {token.token}")

# Enforce sovereign EU data residency policy
await client.security.create_residency_policy(
    region="eu-west-1",
    allowed_jurisdictions=["DE", "FR", "NL", "SE", "NO"],
    is_enforced=True
)`}
          />
        </section>

        {/* Analytics Module */}
        <section id="analytics-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Analytics &amp; Cubes (`client.analytics`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Build multi-dimensional OLAP cubes and execute cost-aware analytical SQL queries:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Create multi-dimensional OLAP cube
cube = await client.analytics.create_cube(
    name="sales_by_region_cube",
    dimensions=["region", "product_category", "buyer_tier"],
    measures=["gmv_usd", "net_margin_usd", "order_count"]
)

# Execute cost-bounded analytical query
results = await client.analytics.execute_cost_aware_query(
    query="SELECT region, SUM(gmv_usd) FROM sales_by_region_cube GROUP BY region",
    max_cost_usd=2.00,
    prefer_cached=True
)`}
          />
        </section>

        {/* RFQ Module */}
        <section id="rfq-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">RFQ &amp; Bidding (`client.rfq`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage complete B2B Request For Quote bidding cycles from draft submission to accepted order conversion:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# 1. Create and submit RFQ specification
rfq = await client.rfq.create(
    buyer_id="acc_transbaltic",
    items=[{"sku": "VALVE-TITANIUM-80", "requested_quantity": 500, "target_unit_price": 380.00}],
    delivery_deadline="2026-12-31T00:00:00Z"
)
await client.rfq.submit(rfq.id, reason="Open for vendor bidding")

# 2. Supplier submits commercial quote
quote = await client.rfq.create_quote(
    rfq_id=rfq.id,
    supplier_id="supp_nordic_valves",
    quoted_total=185_000.00,
    line_items=[{"sku": "VALVE-TITANIUM-80", "quantity": 500, "unit_price": 370.00}]
)

# 3. Accept quote and convert to formal order
await client.rfq.accept_quote(quote.id, reason="Approved by procurement committee")`}
          />
        </section>

        {/* Webhooks Module */}
        <section id="webhooks-module" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Webhooks (`client.webhooks`)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Register durable webhook subscriptions and trigger dead-letter queue redeliveries:
          </p>
          <DocsCodeBlock 
            language="python"
            code={`# Register durable webhook subscription
webhook = await client.webhooks.create(
    url="https://hub.enterprise.com/api/v1/caas-events",
    events=["order.created", "order.saga.completed", "rfq.quote.submitted"],
    secret="<YOUR_WEBHOOK_SECRET>"
)

# Verify delivery health & latency
diagnostic = await client.webhooks.test_delivery(webhook.id)
print(f"Delivered: {diagnostic.delivered} | Latency: {diagnostic.latency_ms} ms")`}
          />
        </section>

        {/* Error Handling */}
        <section id="errors" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Error Handling &amp; Retries</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All HTTP 4xx and 5xx responses are wrapped into typed exceptions derived from <code>caas.errors.CaaSError</code>:
          </p>
          <DocsCodeBlock 
            language="python"
            filename="error_handling.py"
            code={`from caas.errors import (
    CaaSError,
    AuthenticationError,
    PermissionDeniedError,
    NotFoundError,
    RateLimitError
)

try:
    await client.commerce.start_checkout_saga(
        order_id="ord_unknown",
        buyer_id="acc_transbaltic"
    )
except RateLimitError as e:
    print(f"Rate limited. Backing off for {e.retry_after_seconds} seconds")
except NotFoundError as e:
    print(f"Resource not found: {e.message}")
except CaaSError as e:
    print(f"CaaS Platform error [{e.status_code}]: {e.code} - {e.message}")`}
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
