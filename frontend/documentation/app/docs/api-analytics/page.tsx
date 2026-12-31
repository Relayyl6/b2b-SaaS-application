import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "authentication", title: "Authentication & Scopes", level: 2 },
  { id: "rate-limits", title: "Rate Limits & Caching", level: 2 },
  { id: "errors", title: "Error Model", level: 2 },
  { id: "core-analytics", title: "Core Analytics Engine", level: 2 },
  { id: "metrics-reference", title: "Metrics Reference", level: 3 },
  { id: "group-by", title: "Group-By & Aggregation", level: 3 },
  { id: "ai-semantic-search", title: "AI Semantic Search", level: 2 },
  { id: "ai-pricing", title: "Dynamic Pricing", level: 2 },
  { id: "ai-inventory", title: "Inventory Forecasting", level: 2 },
  { id: "ai-demand", title: "Demand Forecasting", level: 2 },
  { id: "ai-fraud", title: "Fraud Risk Evaluation", level: 2 },
  { id: "ai-churn", title: "Churn Prediction", level: 2 },
  { id: "ai-recommendations", title: "Recommendations & Cross-Sells", level: 2 },
  { id: "ai-image", title: "Image Quality & Auto-Tagging", level: 2 },
  { id: "ai-abandonment", title: "Cart Abandonment Engine", level: 2 },
  { id: "ai-support", title: "Support Ticket Triage", level: 2 },
  { id: "ai-generated-routes", title: "AI & Machine Learning Routes", level: 2 },
  { id: "crm-lead-scoring", title: "CRM & Lead Scoring", level: 2 },
  { id: "crm-operations", title: "CRM Operations", level: 3 },
  { id: "procurement-rfq", title: "Procurement & RFQ", level: 2 },
  { id: "rfq-lifecycle", title: "RFQ Lifecycle", level: 3 },
  { id: "webhooks", title: "Webhooks & Events", level: 2 },
  { id: "sdk-typescript", title: "TypeScript SDK Quickstart", level: 2 },
]

export default function AnalyticsApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Analytics & AI API</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The brain of the CaaS platform. A single microservice combining
          TimescaleDB hypertable aggregations, ONNX-powered inference,
          pgvector semantic search, autonomous procurement agents, RFQ
          lifecycle orchestration, and predictive CRM scoring.
        </p>

        {/* ============================================================ */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The <code>analytics</code> microservice is not a metric counter. It
            hosts five distinct subsystems under one HTTP surface:
          </p>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li>
              <strong className="text-foreground">Core Analytics Engine</strong>{" "}
              — parameterized, whitelisted SQL over TimescaleDB hypertables for
              time-bucketed and grouped aggregations.
            </li>
            <li>
              <strong className="text-foreground">Semantic & Vector Search</strong>{" "}
              — <code>pgvector</code> cosine similarity against a 384-dimension
              local ONNX embedding model (<code>all-MiniLM-L6-v2</code>).
            </li>
            <li>
              <strong className="text-foreground">Predictive ML</strong> — fraud,
              churn, demand, inventory, pricing, image quality, and lead scoring.
              Each has a deterministic heuristic fallback when the ML sidecar is
              unavailable.
            </li>
            <li>
              <strong className="text-foreground">Autonomous Agents</strong> —
              cart-abandonment recovery, swarm deployment, digital-twin
              simulation, and procurement PO generation.
            </li>
            <li>
              <strong className="text-foreground">Workflow Orchestration</strong> —
              RFQ lifecycle state machine, support ticket triage, and CRM
              operations.
            </li>
          </ul>
          <div className="rounded-md border border-border bg-muted/50 p-4 text-sm text-muted-foreground">
            <strong className="text-foreground">Base URL:</strong>{" "}
            <code>https://api.yourplatform.com/api/v1</code>
            <br />
            <strong className="text-foreground">Content-Type:</strong>{" "}
            <code>application/json</code>
            <br />
            <strong className="text-foreground">Date format:</strong> RFC 3339 /
            ISO 8601 (<code>2024-03-15T14:30:00Z</code>)
          </div>
        </section>

        {/* ============================================================ */}
        <section id="authentication" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Authentication &amp; Scopes
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every request must carry a tenant-scoped bearer token. The gateway
            resolves it into a{" "}
            <code className="text-foreground">TenantContext</code>, which the
            service uses for row-level security, cache partitioning, and
            scope enforcement. Requests without a resolvable tenant context
            return <code>401 Unauthorized</code>.
          </p>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-3 text-sm mb-6">
            {[
              ["analytics:read", "Query core analytics hypertables"],
              ["analytics:write", "POST analytics payloads, run mutations"],
              ["ai:read", "Semantic search, recommendations, forecasts"],
              ["ai:write", "Trigger ML inference, agents, campaigns"],
              ["crm:read", "Lead scores, churn, CSAT, wallet balances"],
              ["crm:write", "Adjust terms, issue credits, trigger syncs"],
              ["procurement:read", "RFQ listings, quotes, audit logs"],
              ["procurement:write", "Create RFQs, submit/approve quotes"],
              ["support:read", "Triage results, category analytics"],
              ["support:write", "Triage tickets, manage categories"],
            ].map(([scope, desc]) => (
              <div
                key={scope}
                className="flex items-start gap-3 rounded border border-border bg-muted p-3"
              >
                <code className="text-xs shrink-0 text-foreground">{scope}</code>
                <span className="text-xs text-muted-foreground">{desc}</span>
              </div>
            ))}
          </div>
          <DocsCodeBlock
            language="bash"
            code={`curl https://api.yourplatform.com/api/v1/analytics \\
  -H "Authorization: Bearer $PLATFORM_TOKEN" \\
  -H "X-Tenant-Id: 8f3e...c21" \\
  -G --data-urlencode "metric=revenue" \\
     --data-urlencode "window=weekly" \\
     --data-urlencode "group_by=product_id" \\
     --data-urlencode "limit=25"`}
          />
        </section>

        {/* ============================================================ */}
        <section id="rate-limits" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Rate Limits &amp; Caching
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The service caches aggressively. Most read endpoints return
            precomputed responses from Redis unless the underlying data is
            fresh enough to invalidate. Responses carry a{" "}
            <code>cached: boolean</code> field so you can distinguish live
            computation from a cache hit.
          </p>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Endpoint class</th>
                  <th className="text-left py-2 pr-4 font-semibold">Cache TTL</th>
                  <th className="text-left py-2 font-semibold">Notes</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>GET /analytics</code></td>
                  <td className="py-2 pr-4">None</td>
                  <td className="py-2">Direct hypertable query — always live</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>/ai/search/semantic</code></td>
                  <td className="py-2 pr-4">1 hour</td>
                  <td className="py-2">Keyed on query + filters + tenant hash</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>/ai/pricing/dynamic</code></td>
                  <td className="py-2 pr-4">10 min</td>
                  <td className="py-2">All pricing inputs in cache key</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>/ai/fraud/evaluate</code></td>
                  <td className="py-2 pr-4">5 min</td>
                  <td className="py-2">Short TTL for active order window</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>/ai/churn/risk</code></td>
                  <td className="py-2 pr-4">1 hour</td>
                  <td className="py-2">Per company_id + time window</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>/catalog/3d-asset/:id/status</code></td>
                  <td className="py-2 pr-4">3s / 1h</td>
                  <td className="py-2">3s while rendering, 1h once complete</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4"><code>/commerce/rfqs/:id</code></td>
                  <td className="py-2 pr-4">5 min</td>
                  <td className="py-2">Invalidated on any state transition</td>
                </tr>
              </tbody>
            </table>
          </div>
          <p className="leading-7 text-muted-foreground">
            Limits are enforced per tenant at the gateway layer. Default burst
            is 60 requests/second, sustained 20 requests/second, with a
            separate, stricter pool for the ML-inference routes (10 rps) that
            call out to the ONNX sidecar.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="errors" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Error Model
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All errors share a single envelope. The <code>error</code> field is
            a stable machine-readable code; <code>message</code> is
            human-readable and may change without a version bump.
          </p>
          <DocsCodeBlock
            language="json"
            code={`{
  "error": "bad_request",
  "message": "group_by column not allowed: user_password",
  "request_id": "req_8f3e21c..."
}`}
          />
          <div className="overflow-x-auto mt-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Status</th>
                  <th className="text-left py-2 pr-4 font-semibold">Code</th>
                  <th className="text-left py-2 font-semibold">Typical cause</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">400</td>
                  <td className="py-2 pr-4"><code>bad_request</code></td>
                  <td className="py-2">Invalid filter, unknown metric, non-whitelisted group_by</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">401</td>
                  <td className="py-2 pr-4"><code>unauthorized</code></td>
                  <td className="py-2">Missing or expired tenant context</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">404</td>
                  <td className="py-2 pr-4"><code>not_found</code></td>
                  <td className="py-2">RFQ, quote, product, job, or customer not in tenant</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">422</td>
                  <td className="py-2 pr-4"><code>invalid_transition</code></td>
                  <td className="py-2">RFQ state machine rejected the requested move</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">429</td>
                  <td className="py-2 pr-4"><code>rate_limited</code></td>
                  <td className="py-2">Burst pool exhausted</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4">500</td>
                  <td className="py-2 pr-4"><code>internal</code> / <code>database</code></td>
                  <td className="py-2">ML sidecar down (fallback paths still fire), SQL failure</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* ============================================================ */}
        <section id="core-analytics" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Core Analytics Engine
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Directly query TimescaleDB hypertables for aggregated metrics,
            cohorts, and funnels. Every request is dynamically compiled through{" "}
            <code>sqlx::QueryBuilder</code> with strict column whitelisting —
            the filter keys and <code>group_by</code> columns you send are
            validated against a per-metric allowlist before a query string is
            ever constructed.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /analytics
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                analytics:read
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /analytics
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                analytics:write
              </span>
            </div>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">Query Parameters</h3>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Param</th>
                  <th className="text-left py-2 pr-4 font-semibold">Type</th>
                  <th className="text-left py-2 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>metric</code></td>
                  <td className="py-2 pr-4">string</td>
                  <td className="py-2"><strong className="text-foreground">Required.</strong> One of the whitelisted metric names below.</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>window</code></td>
                  <td className="py-2 pr-4">string</td>
                  <td className="py-2"><code>hourly</code> | <code>daily</code> | <code>weekly</code> | <code>monthly</code>. Defaults to the hypertable's native bucket.</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>group_by</code></td>
                  <td className="py-2 pr-4">csv</td>
                  <td className="py-2">Comma-separated column list. Each column must appear in the metric's allowlist.</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>aggregate_field</code></td>
                  <td className="py-2 pr-4">string</td>
                  <td className="py-2">Overrides the default aggregate column for the metric.</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>order_by</code></td>
                  <td className="py-2 pr-4">string</td>
                  <td className="py-2"><code>value_desc</code> | <code>value_asc</code> | <code>day_desc</code> | <code>day_asc</code>.</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4"><code>limit</code></td>
                  <td className="py-2 pr-4">int</td>
                  <td className="py-2">Row cap on the outer query.</td>
                </tr>
              </tbody>
            </table>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Time Buckets
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            <code>parse_window_to_interval</code> translates the{" "}
            <code>window</code> value into a TimescaleDB{" "}
            <code>INTERVAL</code> literal. Any unrecognized window falls back
            to <code>1 day</code>. All time predicates anchor on the hypertable's{" "}
            <code>day</code> column.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="metrics-reference" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Metrics Reference
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Each metric maps to a specific hypertable and a default aggregate
            column. The <code>allowed_group_by</code> list is enforced
            server-side; anything outside it returns{" "}
            <code>400 bad_request</code>.
          </p>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Metric</th>
                  <th className="text-left py-2 pr-4 font-semibold">Hypertable</th>
                  <th className="text-left py-2 pr-4 font-semibold">Default agg</th>
                  <th className="text-left py-2 font-semibold">Allowed group_by</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>revenue</code></td>
                  <td className="py-2 pr-4"><code>revenue_metrics</code></td>
                  <td className="py-2 pr-4"><code>revenue</code></td>
                  <td className="py-2"><code>tenant_id, product_id, supplier_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>signups</code></td>
                  <td className="py-2 pr-4"><code>user_metrics</code></td>
                  <td className="py-2 pr-4"><code>signups</code></td>
                  <td className="py-2"><code>tenant_id, user_id, device_type, country, campaign_source</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>orders</code></td>
                  <td className="py-2 pr-4"><code>order_metrics</code></td>
                  <td className="py-2 pr-4"><code>orders</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>product_views</code></td>
                  <td className="py-2 pr-4"><code>product_view_metrics</code></td>
                  <td className="py-2 pr-4"><code>views</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>product_metrics</code></td>
                  <td className="py-2 pr-4"><code>product_perf_metrics</code></td>
                  <td className="py-2 pr-4"><code>sold_qty</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>inventory</code></td>
                  <td className="py-2 pr-4"><code>inventory_metrics</code></td>
                  <td className="py-2 pr-4"><code>restocked_qty</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>delivery</code></td>
                  <td className="py-2 pr-4"><code>delivery_metrics</code></td>
                  <td className="py-2 pr-4"><code>shipped_count</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>payments</code></td>
                  <td className="py-2 pr-4"><code>payment_metrics</code></td>
                  <td className="py-2 pr-4"><code>payments</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
                <tr>
                  <td className="py-2 pr-4"><code>notifications</code></td>
                  <td className="py-2 pr-4"><code>notification_metrics</code></td>
                  <td className="py-2 pr-4"><code>alerts</code></td>
                  <td className="py-2"><code>tenant_id</code></td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* ============================================================ */}
        <section id="group-by" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Group-By &amp; Aggregation
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            When <code>group_by</code> is present, the engine emits an
            aggregated <code>SELECT group_cols, SUM(agg) AS value</code> with
            a <code>GROUP BY</code> and a default{" "}
            <code>ORDER BY value DESC</code>. When it's absent, you get a raw
            row dump ordered by <code>day DESC</code>.
          </p>
          <DocsCodeBlock
            language="typescript"
            code={`// Weekly revenue, grouped by product, top 25
const { result } = await client.analytics.query({
  metric: "revenue",
  window: "weekly",
  group_by: "product_id",
  order_by: "value_desc",
  limit: 25,
});

// result is a JSON array:
// [
//   { "product_id": "prd_8a...", "value": 148230.00 },
//   { "product_id": "prd_2c...", "value": 98120.50 },
// ]`}
          />
          <p className="leading-7 text-muted-foreground mt-6 mb-4">
            Arbitrary filter keys that are not part of the reserved set are
            treated as equality predicates and validated against a union of{" "}
            <code>allowed_group_by</code> and a set of JSONB-derived columns (
            <code>product_id</code>, <code>signup_source</code>,{" "}
            <code>country</code>, <code>payment_method</code>,{" "}
            <code>channel</code>, <code>supplier_id</code>).
          </p>
          <DocsCodeBlock
            language="typescript"
            code={`// Revenue for a single product, weekly buckets
const res = await client.analytics.query({
  metric: "revenue",
  window: "weekly",
  product_id: "prd_8a91...",
});`}
          />
          <div className="rounded-md border border-border bg-muted/50 p-4 text-sm text-muted-foreground mt-6">
            <strong className="text-foreground">Note:</strong> The response
            includes the fully-resolved SQL as{" "}
            <code className="text-foreground">"sql"</code> alongside the{" "}
            <code>"result"</code> array. This is intentional — it makes
            performance debugging in production tractable and lets you
            reproduce queries directly in psql.
          </div>
        </section>

        {/* ============================================================ */}
        <section id="ai-semantic-search" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            AI Semantic Search
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Powered by <code>pgvector</code> and a local ONNX model producing
            384-dimension embeddings. Search runs cosine similarity over{" "}
            <code>ai_search_embeddings</code>, joined live against{" "}
            <code>products</code> and <code>categories</code>. Scores below{" "}
            <code>min_score</code> are discarded before the{" "}
            <code>LIMIT</code> is applied.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/search/semantic
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">Request body</h3>
          <DocsCodeBlock
            language="typescript"
            code={`{
  query: string;              // required, natural-language
  limit?: number;             // default 20, max 100
  minScore?: number;          // default 0.3, cosine similarity floor
  includeMetadata?: boolean;  // attach product JSONB metadata
  category?: string;          // exact category name filter
  filters?: Record<string, string>;  // brand, color, size, material, type
}`}
          />

          <DocsCodeBlock
            language="typescript"
            code={`const results = await client.analytics.semanticSearch({
  query: "heavy duty warehouse shelving",
  limit: 20,
  minScore: 0.3,
  includeMetadata: true,
  filters: { material: "steel" },
});

// {
//   results: [
//     {
//       product_id: "prd_...",
//       name: "Industrial Steel Shelving Unit",
//       score: 0.84,
//       category: "Warehouse",
//       price: 1299.00,
//       image_url: "https://...",
//       metadata: { ... }
//     }
//   ],
//   total: 12,
//   query: "heavy duty warehouse shelving",
//   model_version: "all-MiniLM-L6-v2",
//   execution_time_ms: 47,
//   cached: false
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Caching &amp; invalidation
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            The cache key is a SHA-256 hash over{" "}
            <code>
              tenant_id + query + limit + min_score + include_metadata +
              category + sorted(filters)
            </code>
            . This means two callers issuing the identical search with
            identical filters share a cache entry, but changing any single
            input — including a filter value — produces a distinct key.
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            Search queries are logged asynchronously to{" "}
            <code>ai_search_queries</code> for analytics. This logging is
            fire-and-forget and never blocks the response.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-pricing" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Dynamic Pricing
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Multi-factor price recommendation. The engine blends demand trend,
            inventory pressure, competitive positioning, seasonality, customer
            segment, and quantity discounts into a final price, then clamps
            the result between <code>cost × 1.1</code> and{" "}
            <code>base_price × 1.5</code>.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/pricing/dynamic
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const price = await client.analytics.dynamicPrice({
  productId: "prd_8a91...",
  customerId: "cus_2c4d...",
  quantity: 250,
  demandScore: 0.72,          // 0..1, optional
  competitivePrice: 1199.00,  // optional; falls back to 30d avg selling price
  seasonalityFactor: 1.15,    // clamped to [0.5, 2.0]
  customerSegment: "wholesale",
});

// {
//   product_id: "prd_8a91...",
//   recommended_price: 1099.50,
//   original_price: 1299.00,
//   price_range_min: 989.55,
//   price_range_max: 1209.45,
//   confidence: 0.85,
//   pricing_strategy: "competitive_pricing",
//   factors_considered: [...],
//   model_version: "v2.0_dynamic_pricing",
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">Strategy labels</h3>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-4">
            <li><code>premium_pricing</code> — final price &gt; base × 1.2</li>
            <li><code>promotional_pricing</code> — final price &lt; base × 0.85</li>
            <li><code>competitive_pricing</code> — competitive ratio &gt; 1.1</li>
            <li><code>dynamic_pricing</code> — everything else</li>
          </ul>
          <p className="leading-7 text-muted-foreground">
            Every recommendation is inserted into{" "}
            <code>ai_pricing_recommendations</code> as an append-only audit
            trail. Unlike most other AI endpoints, this one never UPSERTs —
            you get a full history of every price the system has ever
            suggested.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-inventory" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Inventory Forecasting
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            SKU-level demand projection with confidence intervals, reorder
            points, and safety stock. Uses a weighted blend of 7/30/90-day
            demand velocity, then applies a z-score multiplier for the
            requested confidence level.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/inventory/forecast
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const forecast = await client.analytics.inventoryForecast({
  sku: "SKU-8891-A",
  horizonDays: 60,
  confidenceLevel: 0.95,
  includeReorderPoints: true,
});

// {
//   sku: "SKU-8891-A",
//   product_id: "prd_8a91...",
//   forecasted_demand: 1420,
//   confidence_interval: [1180, 1660],
//   reorder_point: 340,
//   safety_stock: 96,
//   lead_time_demand: 244,
//   days_of_inventory: 28.4,
//   model_version: "v2.0_inventory_forecast",
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            Z-score selection: <code>0.90 → 1.645</code>,{" "}
            <code>0.95 → 1.960</code>, <code>0.99 → 2.576</code>. Anything
            else defaults to 95%. When <code>include_reorder_points</code> is
            true, the service computes lead time demand as{" "}
            <code>daily_demand × avg_days_between_orders</code>, and safety
            stock as <code>daily_demand × 2</code>.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-demand" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Demand Forecasting
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Category- or product-scoped demand projection over a 90-day
            historical window. Computes day-of-week seasonality, a linear
            trend component, and variance-derived confidence intervals. The
            raw historical series can be optionally embedded in the response
            for charting.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/demand/forecast
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const forecast = await client.analytics.demandForecast({
  categoryId: "cat_9f3a...",
  productId: "prd_8a91...",   // optional; scopes to a single product
  horizonDays: 90,
  confidenceLevel: 0.95,
  granularity: "day",
  includeHistory: true,
});

// {
//   category_id: "cat_9f3a...",
//   projected_sales: 4820,
//   confidence_interval_lower: 4110,
//   confidence_interval_upper: 5530,
//   confidence: 0.95,
//   seasonality_factor: 1.18,
//   trend_direction: "upward",
//   growth_rate: 0.082,
//   model_version: "v2.0_demand_forecast",
//   historical_data: [
//     { date: "2024-01-01T00:00:00Z", value: 142, revenue: 182400 },
//     ...
//   ],
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            Trend direction thresholds: <code>upward</code> if slope &gt; 0.5,{" "}
            <code>downward</code> if slope &lt; -0.5, otherwise{" "}
            <code>stable</code>. Growth rate is clamped to{" "}
            <code>[-1.0, 10.0]</code> to keep pathological inputs from
            producing absurd projections.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-fraud" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Fraud Risk Evaluation
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Eight-factor additive scoring model over a single order. Each
            triggered factor contributes a weighted increment and a
            structured <code>FraudRiskFactor</code> with severity, a
            description, and a recommendation string. Final score is clamped
            to <code>[0.0, 0.99]</code>.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/fraud/evaluate
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">Factors</h3>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Factor</th>
                  <th className="text-left py-2 pr-4 font-semibold">Trigger</th>
                  <th className="text-left py-2 font-semibold">Score Δ</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>unusually_high_amount</code></td>
                  <td className="py-2 pr-4">Order &gt; 5× customer avg</td>
                  <td className="py-2">+0.30</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>high_order_velocity</code></td>
                  <td className="py-2 pr-4">&gt;3 orders in last hour</td>
                  <td className="py-2">+0.25</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>new_account</code></td>
                  <td className="py-2 pr-4">Account &lt; 24h old</td>
                  <td className="py-2">+0.20</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>high_cancellation_rate</code></td>
                  <td className="py-2 pr-4">&gt;30% cancellation rate</td>
                  <td className="py-2">+0.20</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>billing_shipping_mismatch</code></td>
                  <td className="py-2 pr-4">Different countries</td>
                  <td className="py-2">+0.15</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>high_velocity_new_customer</code></td>
                  <td className="py-2 pr-4">&gt;5 orders in first 30 days</td>
                  <td className="py-2">+0.15</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>multiple_payment_methods</code></td>
                  <td className="py-2 pr-4">&gt;5 distinct methods</td>
                  <td className="py-2">+0.10</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4"><code>unverified_account</code></td>
                  <td className="py-2 pr-4">Status ≠ verified</td>
                  <td className="py-2">+0.10</td>
                </tr>
              </tbody>
            </table>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const risk = await client.analytics.evaluateFraudRisk({
  orderId: "ord_4d2c...",
});

// {
//   order_id: "ord_4d2c...",
//   fraud_score: 0.65,
//   risk_level: "high",
//   confidence: 0.92,
//   risk_factors: [
//     {
//       factor: "high_order_velocity",
//       severity: 0.8,
//       description: "4 orders in the last hour",
//       recommendation: "Apply rate limiting and flag for manual review"
//     },
//     ...
//   ],
//   model_version: "v2.0_fraud_detection",
//   recommendations: ["Apply rate limiting and flag for manual review"],
//   investigation_needed: true,
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            Risk level mapping: <code>critical</code> ≥ 0.8,{" "}
            <code>high</code> ≥ 0.5, <code>medium</code> ≥ 0.2, otherwise{" "}
            <code>low</code>. The <code>investigation_needed</code> flag fires
            above 0.4. Results are UPSERTed into{" "}
            <code>ai_fraud_scores</code> keyed on{" "}
            <code>(tenant_id, order_id)</code> with a 5-minute cache TTL
            intended for the active order-processing window.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-churn" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Churn Prediction
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Company-level churn probability with per-factor breakdown. Blends
            inactivity, engagement decay, revenue decline, satisfaction, and
            cancellation rate into a clamped probability in{" "}
            <code>[0.05, 0.95]</code>.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/churn/risk
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const churn = await client.analytics.churnRisk({
  companyId: "cmp_8f3e...",
  timeWindowDays: 30,
});

// {
//   company_id: "cmp_8f3e...",
//   churn_probability: 0.68,
//   risk_level: "high",
//   risk_factors: [
//     {
//       factor: "inactivity",
//       impact: 0.4,
//       description: "No orders in 42 days",
//       action_items: [
//         "Send re-engagement campaign",
//         "Offer time-limited discount",
//         "Request feedback on service"
//       ]
//     }
//   ],
//   confidence: 0.88,
//   model_version: "v2.0_churn_prediction",
//   recommendations: [...],
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Aggregate mode
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            <code>POST /api/v1/crm/churn/predict</code> supports two modes.
            When <code>customer_id</code> is provided it returns a single
            prediction (same shape as above). When it's omitted, it returns a
            tenant-wide aggregate:
          </p>
          <DocsCodeBlock
            language="typescript"
            code={`const agg = await client.crm.predictChurn({ timeWindowDays: 30 });

// {
//   total_customers: 1840,
//   active_customers: 1520,
//   inactive_customers: 320,
//   overall_churn_risk: 0.174,
//   avg_days_since_order: 41.2,
//   risk_level: "medium",
//   generated_at: "2024-03-15T14:30:00Z"
// }`}
          />
        </section>

        {/* ============================================================ */}
        <section id="ai-recommendations" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Recommendations &amp; Cross-Sells
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Two related endpoints. The first returns product-to-product
            recommendations using a hybrid of vector similarity and
            collaborative filtering. The second returns cross-sells blended
            from three independent signals: product similarity, order
            co-occurrence, and category popularity.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/ai/recommendations
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/catalog/cross-sells
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`// Hybrid product-to-product recommendations
const recs = await client.analytics.getRecommendations({
  productId: "prd_8a91...",
  limit: 10,
  strategy: "hybrid",   // "hybrid" | "similarity" | "collaborative"
});

// Cross-sell blend (product 50% / order 30% / category 20%)
const crossSells = await client.catalog.getCrossSells({
  productId: "prd_8a91...",
  limit: 10,
  strategy: "hybrid",
});`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            The cross-sell blend weights are fixed: product-based{" "}
            <code>× 0.5</code>, order-based <code>× 0.3</code>, category-based{" "}
            <code>× 0.2</code>. The <code>reason</code> string attached to
            each recommendation is derived from which signals fired, so the
            UI can render "Frequently purchased together" vs. "Similar to
            this product" without additional lookups.
          </p>
          <p className="leading-7 text-muted-foreground mt-4">
            The hybrid recommendations endpoint backfills with popular
            products when vector search returns fewer than{" "}
            <code>limit</code> rows. Backfilled items are marked with{" "}
            <code>strategy: "popularity_fallback"</code> in their metadata.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-image" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Image Quality &amp; Auto-Tagging
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Two CV-backed endpoints sharing the{" "}
            <code>ai_image_scores</code> table and a 7-day Postgres
            cache-plus-24-hour-Redis cache pattern.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/image/score
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:read
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/catalog/image/tag
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:write
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`// Quality scoring
const quality = await client.analytics.scoreImageQuality({
  imageUrl: "https://cdn.example.com/prod/8891.jpg",
  imageType: "product",
});

// {
//   image_url: "https://cdn.example.com/prod/8891.jpg",
//   quality_score: 0.82,
//   issues: [],
//   recommendations: ["Image quality is acceptable"],
//   model_version: "cv-v2.0",
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }

// Auto-tagging + attribute extraction
const tags = await client.catalog.autoTagImage({
  imageUrl: "https://cdn.example.com/prod/8891.jpg",
  productId: "prd_8a91...",
  confidenceThreshold: 0.6,
  includeAttributes: true,
});

// {
//   image_url: "...",
//   predicted_category: "industrial",
//   confidence: 0.91,
//   attributes: {
//     material: "steel",
//     type: "shelving",
//     color: "grey",
//     style: "industrial",
//     condition: "new"
//   },
//   tags: ["industrial", "storage", "metal"],
//   model_version: "cv-tagger-v2",
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            When <code>product_id</code> is supplied to the auto-tagger, the
            tags and attributes are merged into the product's{" "}
            <code>metadata.auto_tags</code> JSONB field via{" "}
            <code>jsonb_set</code>. The merge is idempotent — re-tagging the
            same image overwrites the previous auto-tag block but never
            touches other metadata keys.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="ai-abandonment" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Cart Abandonment Engine
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Given an abandoned cart, this endpoint decides whether to act,
            which channel to use, when to send, and whether to attach a
            discount. It blends an ML evaluation (with a deterministic
            heuristic fallback) with inventory urgency, customer segment, and
            historical recovery probability.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/marketing/abandonment-action
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:write
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/marketing/abandonment-webhook
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                ai:write
              </span>
            </div>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Decision flow
          </h3>
          <ol className="list-decimal pl-6 space-y-2 text-muted-foreground mb-6">
            <li>Cache check on <code>(tenant_id, cart_id)</code>, 5-minute TTL.</li>
            <li>Fetch cart, customer, items, abandonment history, inventory, competitor pricing — all in one transaction.</li>
            <li>Run ML evaluation; on failure, fall back to a weighted heuristic scoring email/SMS/push.</li>
            <li>Determine preferred channel from customer communication preferences, then device type.</li>
            <li>Calculate priority and send delay from confidence, recovery probability, and urgency score.</li>
            <li>Attach a discount if the computed percentage clears <code>5%</code>.</li>
            <li>Log the decision to <code>ai_abandonment_actions</code> and queue the action in <code>abandonment_action_queue</code>.</li>
          </ol>

          <DocsCodeBlock
            language="typescript"
            code={`const action = await client.analytics.evaluateAbandonment({
  cartId: "crt_3f8e...",
  customerId: "cus_2c4d...",
  deviceType: "mobile",
  previousVisits: 3,
  utmSource: "google",
});

// {
//   action: "email",
//   action_details: {
//     delay_minutes: 5,
//     discount_code: "SAVE15X9K2",
//     discount_percentage: 15,
//     message_template: "...",
//     channel: "email",
//     priority: "high",
//     expires_at: "2024-03-16T14:30:00Z",
//     offer_details: {
//       offer_type: "percentage_discount",
//       description: "15% off your entire cart!",
//       terms: "Valid for 24 hours. Minimum purchase of $10 required.",
//       valid_until: "2024-03-16T14:30:00Z"
//     }
//   },
//   confidence: 0.82,
//   model_version: "v3.0",
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Discount guardrails
          </h3>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Rule</th>
                  <th className="text-left py-2 font-semibold">Adjustment</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Base</td>
                  <td className="py-2">5%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Cart &gt; $500</td>
                  <td className="py-2">+10%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Cart &gt; $200</td>
                  <td className="py-2">+5%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">VIP segment</td>
                  <td className="py-2">+5%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">New customer</td>
                  <td className="py-2">+3%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">&gt;3 prior abandons</td>
                  <td className="py-2">+5%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Urgency &gt; 0.7</td>
                  <td className="py-2">+2%</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Recovery prob &lt; 0.5</td>
                  <td className="py-2">+5%</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4">Hard cap</td>
                  <td className="py-2 font-semibold text-foreground">25%</td>
                </tr>
              </tbody>
            </table>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Webhook endpoint
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            <code>POST /api/v1/ai/marketing/abandonment-webhook</code> accepts
            cart lifecycle events from your storefront and keeps the local{" "}
            <code>carts</code> table in sync. Supported{" "}
            <code>event_type</code> values:
          </p>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground">
            <li><code>cart_abandoned</code> — sets <code>status='abandoned'</code> and stamps <code>abandoned_at</code></li>
            <li><code>cart_recovered</code> — sets <code>status='completed'</code> and stamps <code>recovered_at</code></li>
          </ul>
        </section>

        {/* ============================================================ */}
        <section id="ai-support" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Support Ticket Triage
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enhanced triage combining classification, sentiment analysis, and
            a satisfaction score. Sentiment can <em>escalate</em> priority —
            a very-negative low-priority ticket is upgraded to high, and a
            ticket with three or more urgent keywords is forced to critical.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/support/triage
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                support:write
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/ai/support/triage/analytics
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                support:read
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/support/category
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                support:write
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/ai/support/categories
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                support:read
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const triage = await client.analytics.triageTicket({
  ticketBody: "URGENT - our production line is down and we're losing money every minute",
  ticketId: "tkt_8a91...",
  customerId: "cus_2c4d...",
  source: "email",
  language: "en",
});

// {
//   ticket_id: "tkt_8a91...",
//   category: "Technical Support",
//   sub_category: "Production Outage",
//   priority: "critical",
//   assigned_team: "tier_2_engineering",
//   assigned_agent: "Jordan M.",
//   confidence: 0.89,
//   suggested_response: "We sincerely apologize for the issues...",
//   sla_deadline: "2024-03-15T16:30:00Z",
//   matched_keywords: ["urgent", "down", "broken"],
//   sentiment_analysis: {
//     sentiment_type: "VeryNegative",
//     sentiment_score: -0.87,
//     confidence: 0.94,
//     key_emotions: ["frustration", "urgency", "anger"],
//     urgent_keywords: ["URGENT", "down", "losing money"]
//   },
//   satisfaction_score: {
//     satisfaction_level: "VeryLow",
//     score: 24.3,
//     factors: { sentiment: 0.08, confidence: 0.27, urgency: 0.2, customer_history: 0.05 },
//     trend: "declining"
//   },
//   model_version: "v3.0_enhanced_triage",
//   generated_at: "2024-03-15T14:30:00Z",
//   processing_time_ms: 142
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Priority escalation matrix
          </h3>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Sentiment</th>
                  <th className="text-left py-2 pr-4 font-semibold">Base priority</th>
                  <th className="text-left py-2 font-semibold">Effective priority</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>VeryNegative</code></td>
                  <td className="py-2 pr-4"><code>low</code> or <code>medium</code></td>
                  <td className="py-2 font-semibold text-foreground"><code>high</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>Negative</code></td>
                  <td className="py-2 pr-4"><code>low</code></td>
                  <td className="py-2"><code>medium</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>VeryPositive</code></td>
                  <td className="py-2 pr-4"><code>high</code> (confidence &gt; 0.8)</td>
                  <td className="py-2"><code>medium</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">≥ 3 urgent keywords</td>
                  <td className="py-2 pr-4">any</td>
                  <td className="py-2 font-semibold text-foreground"><code>critical</code></td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">≥ 2 urgent keywords</td>
                  <td className="py-2 pr-4">not critical</td>
                  <td className="py-2"><code>high</code></td>
                </tr>
                <tr>
                  <td className="py-2 pr-4">confidence &lt; 0.5</td>
                  <td className="py-2 pr-4"><code>low</code></td>
                  <td className="py-2"><code>medium</code></td>
                </tr>
              </tbody>
            </table>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`// Triage analytics over a rolling window
const analytics = await client.analytics.getTriageAnalytics({
  period: "30_days",   // "7_days" | "30_days" | "90_days"
});

// {
//   period: "30_days",
//   total_tickets: 1842,
//   avg_sentiment_score: -0.12,
//   avg_satisfaction_score: 64.2,
//   category_distribution: { "Technical Support": 720, "Billing": 410, ... },
//   sentiment_distribution: { "Neutral": 980, "Negative": 612, ... },
//   satisfaction_distribution: { "High": 720, "Neutral": 640, ... },
//   priority_distribution: { "medium": 890, "high": 412, "critical": 88 },
//   avg_processing_time_ms: 150.0
// }`}
          />
        </section>

        {/* ============================================================ */}
        <section id="ai-generated-routes" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">AI & Machine Learning Routes</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The backend auto-generates dozens of specialized machine learning handlers in <code>generated_routes.rs</code>. These cover everything from autonomous agent deployment to visual defect detection.
          </p>
          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6 max-h-[400px] overflow-y-auto">
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/digital-twin/simulate</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_deploy</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/catalog/neural-render</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_render</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/catalog/auto-tag</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_tag</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/sales/rfp/parse</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_sales</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/procurement/bots/configure</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_bot</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/contracts/negotiate</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_legal</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-green-500 font-semibold mr-2">GET</span> /api/v3/pricing/dynamic</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_pricing</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/fraud/evaluate</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_fraud</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v3/iot/telemetry</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_iot</span></div>
            <div className="flex justify-between items-center border-b border-border pb-2"><span className="text-foreground"><span className="text-blue-500 font-semibold mr-2">POST</span> /api/v1/catalog/3d-asset/generate</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_gen</span></div>
            <div className="flex justify-between items-center pb-2"><span className="text-foreground"><span className="text-green-500 font-semibold mr-2">GET</span> /api/v1/catalog/3d-asset/&#123;job_id&#125;/status</span><span className="text-muted-foreground bg-background px-2 py-1 rounded text-[10px]">ai_gen</span></div>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            <strong>Example SDK Usage:</strong>
          </p>
          <DocsCodeBlock
            language="typescript"
            code={`// Deploy an autonomous swarm to negotiate supplier pricing
const swarm = await client.ai.deploySwarm({
  strategy: "aggressive_cost_reduction",
  targetSuppliers: ["supp_123", "supp_456"],
});

// Run a Digital Twin simulation on supply chain shock
const sim = await client.ai.digitalTwinRunSimulation({
  scenario: "suez_canal_blockage_30d",
});`}
          />
        </section>

        {/* ============================================================ */}
        <section id="crm-lead-scoring" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            CRM &amp; Lead Scoring
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Two distinct lead-scoring models are exposed. The{" "}
            <strong className="text-foreground">B2B scorer</strong> (
            <code>/api/v1/ai/sales/score-lead</code>) is clickstream-driven
            and designed for inbound sales prioritization. The{" "}
            <strong className="text-foreground">CRM scorer</strong> (
            <code>/api/v1/crm/lead/score</code>) is transaction-driven and
            designed for existing customer base expansion.
          </p>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            B2B clickstream scorer
          </h3>
          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Factor</th>
                  <th className="text-left py-2 pr-4 font-semibold">Weight</th>
                  <th className="text-left py-2 font-semibold">Signal source</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Page-view velocity</td>
                  <td className="py-2 pr-4">30%</td>
                  <td className="py-2">Redis clickstream Set cardinality</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Recency</td>
                  <td className="py-2 pr-4">20%</td>
                  <td className="py-2">Redis last-seen timestamp</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Company size fit</td>
                  <td className="py-2 pr-4">20%</td>
                  <td className="py-2">Request payload</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4">Industry vertical fit</td>
                  <td className="py-2 pr-4">15%</td>
                  <td className="py-2">Request payload vs. ICP</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4">Historical engagement</td>
                  <td className="py-2 pr-4">15%</td>
                  <td className="py-2">Postgres <code>crm_interactions</code></td>
                </tr>
              </tbody>
            </table>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const score = await client.crm.scoreLead({
  companyDomain: "acmecorp.com",
  recentPageViews: 34,
  companySize: "mid-market",
  industry: "manufacturing",
});

// {
//   lead_score: 78.4,
//   conversion_probability: 0.628,
//   recommendation: "schedule_demo",
//   scoring_factors: {
//     page_view_score: 75.6,
//     recency_score: 100.0,
//     company_size_score: 75.0,
//     industry_fit_score: 100.0,
//     historical_engagement_score: 60.0
//   },
//   scored_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4 mb-6">
            Recommendation bands: <code>immediate_outreach</code> ≥ 85,{" "}
            <code>schedule_demo</code> ≥ 65,{" "}
            <code>nurture_sequence</code> ≥ 45, otherwise{" "}
            <code>monitor_and_wait</code>. A nightly Tokio worker re-scores
            every distinct <code>(tenant_id, company_domain)</code> from{" "}
            <code>crm_interactions</code> at midnight UTC, so the sales
            dashboard is always fresh in the morning without any on-demand
            load.
          </p>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            CRM transaction scorer
          </h3>
          <DocsCodeBlock
            language="typescript"
            code={`const score = await client.crm.calculateLeadScore({
  userId: "usr_8a91...",
  recalculate: false,
});

// {
//   customer_id: "usr_8a91...",
//   score: 72,
//   probability: 0.684,
//   status: "warm",
//   components: {
//     order_volume: 18,
//     spending: 22,
//     recency: 15,
//     engagement: 8,
//     product_diversity: 4,
//     verification: 5,
//     loyalty: 3
//   },
//   metrics: {
//     total_orders: 6,
//     total_spent: 2240,
//     avg_order_value: 373.33,
//     orders_last_30d: 2,
//     unique_products: 8,
//     account_age_days: 412
//   },
//   recommendations: [
//     "Customer is healthy - maintain current engagement"
//   ],
//   generated_at: "2024-03-15T14:30:00Z",
//   cached: false
// }`}
          />
        </section>

        {/* ============================================================ */}
        <section id="crm-operations" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            CRM Operations
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Beyond scoring, the CRM surface exposes a set of operational
            endpoints for terms adjustment, wallet credits, sync orchestration,
            CSAT analysis, and contract alerts.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v3/crm/net-terms/adjust
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v3/crm/wallet/credit
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v3/crm/sync/trigger
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v3/crm/csat/analyze
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v3/crm/contract/alert
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/insights/cross-sell
              </span>
            </div>
          </div>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Net terms adjustment
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Evaluates a credit-risk score from payment history, account
            maturity, credit exposure ratio, risk rating, and terms delta.
            Auto-approves below a 25-point risk score, routes to manual review
            above 40, and requires escalation for any{" "}
            <code>terms_increase</code> beyond 30 days or a{" "}
            <code>high</code> risk rating.
          </p>
          <DocsCodeBlock
            language="typescript"
            code={`const adjustment = await client.crm.adjustNetTerms({
  customerId: "cus_2c4d...",
  currentTerms: 30,
  requestedTerms: 45,
  reason: "Long-standing customer requesting extended terms",
  justification: "12 months of on-time payments",
});

// {
//   id: "adj_8f3e...",
//   customer_id: "cus_2c4d...",
//   current_terms: 30,
//   requested_terms: 45,
//   status: "approved",
//   approval_status: "approved",
//   created_at: "2024-03-15T14:30:00Z",
//   estimated_review_time: "Instant"
// }`}
          />

          <h3 className="text-lg font-semibold mt-8 mb-3">
            Wallet credit
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Issues a wallet credit with a maximum of $100,000 per transaction.
            Amount is stored in cents. Emits a{" "}
            <code>notification.wallet_credited</code> outbox event so
            downstream notification workers can alert the customer without
            blocking this request.
          </p>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            CSAT analysis
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Computes a score distribution across five brackets (excellent ≥
            4.5, good ≥ 3.5, average ≥ 2.5, poor ≥ 1.5, terrible &lt; 1.5),
            optional monthly trends with a direction and percentage change,
            and a sentiment breakdown from the same score set.
          </p>

          <h3 className="text-lg font-semibold mt-8 mb-3">
            CRM sync trigger
          </h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Registers a sync job in <code>crm_sync_logs</code> and dispatches
            a background worker via <code>tokio::spawn</code>. Valid sync
            types: <code>customers</code>, <code>orders</code>,{" "}
            <code>inventory</code>, <code>products</code>,{" "}
            <code>full</code>, <code>incremental</code>. Batch size is clamped
            to <code>[10, 10000]</code>. Returns <code>202 Accepted</code>{" "}
            with a job id you can poll.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="procurement-rfq" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Procurement &amp; RFQ
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Two related subsystems. The{" "}
            <strong className="text-foreground">PO generator</strong> scans
            supplier inventory for reorder-needed SKUs and drafts a purchase
            order. The{" "}
            <strong className="text-foreground">RFQ engine</strong> runs a
            full lifecycle from draft through quote acceptance with an
            explicit state machine and an immutable audit log.
          </p>

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border mb-6">
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/ai/procurement/generate-pos
              </span>
              <span className="text-muted-foreground bg-background px-2 py-1 rounded text-xs">
                procurement:write
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`const po = await client.procurement.generatePOs({
  supplierId: "supp_123",
  urgency: "high",   // "low" | "normal" | "high" | "critical"
});

// {
//   po_id: "po_8f3e...",
//   status: "transmitting",
//   line_items: 14,
//   total_estimated_cost_cents: 2489200,
//   supplier_id: "supp_123",
//   urgency: "high",
//   created_at: "2024-03-15T14:30:00Z"
// }`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            When no SKUs are below their reorder point, the endpoint returns{" "}
            <code>200 OK</code> with a{" "}
            <code>{"{ message, supplier_id, line_items: 0 }"}</code> body
            instead of creating an empty PO. High and critical urgency POs are
            immediately promoted from <code>queued</code> to{" "}
            <code>transmitting</code> and published to the{" "}
            <code>procurement.po.needed</code> Redis stream for the EDI
            worker.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="rfq-lifecycle" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            RFQ Lifecycle
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The RFQ state machine enforces exactly which transitions are
            legal. Any attempt to move outside the allowed graph returns{" "}
            <code>400 bad_request</code> with a message identifying both the
            current and rejected target state.
          </p>

          <DocsCodeBlock
            language="text"
            code={`                    ┌─────────┐
                    │  draft  │
                    └────┬────┘
                         │ submit
                         ▼
                    ┌─────────┐
                    │submitted│
                    └──┬───┬──┘
              approve  │   │  reject
                       ▼   ▼
                 ┌────────┐  ┌────────┐
                 │approved│  │rejected│
                 └───┬────┘  └────────┘
                     │ create quote
                     ▼
                 ┌────────┐
                 │ quoted │
                 └───┬────┘
            accept   │
                     ▼
                 ┌──────────┐
                 │ accepted │
                 └──────────┘

  Any of draft / submitted / approved can be cancelled.
  Approved or quoted can expire.`}
          />

          <div className="grid grid-cols-1 gap-2 text-sm font-mono bg-muted p-4 rounded-md border border-border my-6">
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/commerce/rfqs
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-yellow-500 font-semibold mr-2">PATCH</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/submit
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/approve
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/reject
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/cancel
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/quotes
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/quotes/{"{quote_id}"}/submit
              </span>
            </div>
            <div className="flex justify-between items-center border-b border-border pb-2">
              <span className="text-foreground">
                <span className="text-blue-500 font-semibold mr-2">POST</span>
                /api/v1/commerce/rfqs/quotes/{"{quote_id}"}/accept
              </span>
            </div>
            <div className="flex justify-between items-center pb-2">
              <span className="text-foreground">
                <span className="text-green-500 font-semibold mr-2">GET</span>
                /api/v1/commerce/rfqs/{"{rfq_id}"}/audit-log
              </span>
            </div>
          </div>

          <DocsCodeBlock
            language="typescript"
            code={`// Create an RFQ
const rfq = await client.rfq.create({
  accountId: "acc_123",
  currency: "USD",
  lineItems: [
    {
      name: "Industrial Steel Shelving",
      sku: "SKU-8891-A",
      quantity: 40,
      unitPriceCents: 129900,
      taxRate: 8.5,
      discountPercentage: 5.0,
    },
  ],
  paymentTerms: "Net 30",
  deliveryTerms: "FOB Origin",
});

// Submit → Approve → Create quote → Accept
await client.rfq.submit(rfq.id, { reason: "Ready for review" });
await client.rfq.approve(rfq.id, { reason: "Approved for quoting" });
const quote = await client.rfq.createQuote(rfq.id, { /* ... */ });
await client.rfq.acceptQuote(quote.id);

// Full immutable audit trail
const log = await client.rfq.getAuditLog(rfq.id);`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            Every RFQ gets a tenant-scoped, monotonic RFQ number
            (<code>RFQ-YYYYMM-NNNNNN</code>) generated atomically via{" "}
            <code>INSERT ... ON CONFLICT DO UPDATE ... RETURNING</code>, which
            eliminates the count-then-insert race that plagues naive sequence
            implementations. Quote numbers use the same mechanism with the{" "}
            <code>QT-YYYYMM-NNNNNN</code> prefix.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="webhooks" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Webhooks &amp; Events
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Several subsystems publish domain events onto Redis Streams for
            downstream workers. These are not user-facing webhooks — they're
            internal integration points — but they're worth knowing about if
            you're building on top of the platform.
          </p>

          <div className="overflow-x-auto mb-6">
            <table className="w-full text-sm border-collapse">
              <thead>
                <tr className="border-b border-border">
                  <th className="text-left py-2 pr-4 font-semibold">Stream</th>
                  <th className="text-left py-2 pr-4 font-semibold">Publisher</th>
                  <th className="text-left py-2 font-semibold">Consumer</th>
                </tr>
              </thead>
              <tbody className="text-muted-foreground">
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>procurement.po.needed</code></td>
                  <td className="py-2 pr-4">PO generator</td>
                  <td className="py-2">EDI transmission worker</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>support.ticket_created</code></td>
                  <td className="py-2 pr-4">Triage webhook</td>
                  <td className="py-2">Analytics RabbitMQ bridge</td>
                </tr>
                <tr className="border-b border-border/50">
                  <td className="py-2 pr-4"><code>support.ticket_triaged</code></td>
                  <td className="py-2 pr-4">Triage service</td>
                  <td className="py-2">Notification dispatcher</td>
                </tr>
                <tr>
                  <td className="py-2 pr-4"><code>notification.wallet_credited</code></td>
                  <td className="py-2 pr-4">Wallet credit handler</td>
                  <td className="py-2">Notification worker via outbox</td>
                </tr>
              </tbody>
            </table>
          </div>

          <p className="leading-7 text-muted-foreground">
            Outbox events are written transactionally with the request that
            produced them, then relayed asynchronously. This means a
            successful HTTP response is a guarantee that the event will
            eventually be published — never a guarantee that it already has.
          </p>
        </section>

        {/* ============================================================ */}
        <section id="sdk-typescript" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            TypeScript SDK Quickstart
          </h2>
          <DocsCodeBlock
            language="typescript"
            code={`import { Fabric } from "@fabric-io";

const client = new Fabric({
  token: process.env.PLATFORM_TOKEN!,
  tenantId: process.env.PLATFORM_TENANT_ID!,
});

// Core analytics
const revenue = await client.analytics.query({
  metric: "revenue",
  window: "weekly",
  group_by: "product_id",
  limit: 25,
});

// Semantic search
const matches = await client.analytics.semanticSearch({
  query: "heavy duty shelving",
  limit: 20,
});

// Fraud check
const risk = await client.analytics.evaluateFraudRisk({
  orderId: "ord_4d2c...",
});

// Full RFQ lifecycle
const rfq = await client.rfq.create({ /* ... */ });
await client.rfq.submit(rfq.id);
await client.rfq.approve(rfq.id);`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            Every method is fully typed against the same schemas used to
            generate the OpenAPI spec. When a response shape changes on the
            server, the SDK is regenerated in the same release — you'll get a
            compile error, not a runtime surprise.
          </p>
        </section>

        {/* ============================================================ */}
        <section className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Related
          </h2>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground">
            <li><a href="#" className="underline">Commerce API — Orders, Carts, Products</a></li>
            <li><a href="#" className="underline">Inventory API — Stock, Reorder Points, Suppliers</a></li>
            <li><a href="#" className="underline">Auth API — Tokens, Tenants, Scopes</a></li>
            <li><a href="#" className="underline">Webhooks Reference — Stream Names, Payload Schemas</a></li>
          </ul>
        </section>
      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-[100px] pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}