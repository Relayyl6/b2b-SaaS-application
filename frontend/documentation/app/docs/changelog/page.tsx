import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "v1-4-0", title: "v1.4.0 — SDK Completeness & SRE", level: 2 },
  { id: "v1-3-0", title: "v1.3.0 — AI & Dynamic Pricing", level: 2 },
  { id: "v1-2-0", title: "v1.2.0 — Zero-ETL & Lakehouse", level: 2 },
  { id: "v1-0-0", title: "v1.0.0 — Initial Platform Release", level: 2 },
]

export default function ChangelogPage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            Platform Releases
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            Changelog
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Platform Changelog</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Release history, breaking changes, schema migrations, and feature rollouts for the CaaS platform and client SDKs.
        </p>

        {/* v1.4.0 */}
        <section id="v1-4-0" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-3 border-b pb-3 mb-6">
            <h2 className="text-2xl font-bold tracking-tight">v1.4.0</h2>
            <span className="px-2 py-0.5 text-xs font-mono rounded bg-blue-500/10 text-blue-400 border border-blue-500/20">
              Current Release
            </span>
            <span className="text-sm text-muted-foreground">November 2026</span>
          </div>

          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li><strong>Complete 14-Namespace SDK Coverage:</strong> Exhaustive TypeScript (<code>fabric-io</code>) and Python (<code>caas-platform</code>) client classes covering all 150+ platform methods.</li>
            <li><strong>Distributed Saga Checkouts:</strong> Two-phase commit saga orchestration across payments, stock reservations, and tax computation with compensating rollbacks.</li>
            <li><strong>Multi-Tier PO Approvals:</strong> Programmatic approval nudges and escalation routing for orders exceeding corporate spend thresholds.</li>
            <li><strong>Sovereign Data Residency:</strong> Geographic restriction policies enforcing GDPR and regional storage compliance at the database level.</li>
          </ul>
        </section>

        {/* v1.3.0 */}
        <section id="v1-3-0" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-3 border-b pb-3 mb-6">
            <h2 className="text-2xl font-bold tracking-tight">v1.3.0</h2>
            <span className="text-sm text-muted-foreground">October 2026</span>
          </div>

          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li><strong>ONNX Dynamic Pricing Engine:</strong> Real-time pricing elasticity recommendations with margin guardrails and competitor scraping feeds.</li>
            <li><strong>Bayesian Demand Forecasting:</strong> SKU-level stockout predictions and automated replenishment triggers.</li>
            <li><strong>Digital Twin Supply Chain Simulation:</strong> Disruption modeling for maritime delays, port bottlenecks, and freight surcharges.</li>
          </ul>
        </section>

        {/* v1.2.0 */}
        <section id="v1-2-0" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-3 border-b pb-3 mb-6">
            <h2 className="text-2xl font-bold tracking-tight">v1.2.0</h2>
            <span className="text-sm text-muted-foreground">September 2026</span>
          </div>

          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li><strong>Zero-ETL CDC to ClickHouse:</strong> Debezium stream replication syncing operational PostgreSQL tables to columnar analytical storage in &lt;150ms.</li>
            <li><strong>Arrow Flight &amp; Snappy Parquet:</strong> High-throughput streaming exports for large-scale data lakehouse pipelines.</li>
          </ul>
        </section>

        {/* v1.0.0 */}
        <section id="v1-0-0" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-3 border-b pb-3 mb-6">
            <h2 className="text-2xl font-bold tracking-tight">v1.0.0</h2>
            <span className="text-sm text-muted-foreground">August 2026</span>
          </div>

          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li>Initial public release of the CaaS microservice architecture.</li>
            <li>PostgreSQL 16 multi-tenant Row-Level Security isolation.</li>
            <li>HMAC-SHA256 durable webhook delivery pipeline.</li>
          </ul>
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
