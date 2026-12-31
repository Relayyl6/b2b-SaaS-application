import Link from "next/link"
import { DocsCodeBlock } from "@/components/docs-code-block"
import { 
  Zap, 
  ArrowRight, 
  ShieldCheck, 
  Cpu, 
  ChevronRight, 
  Workflow, 
  Terminal,
  Server,
  Layers,
  Database,
  Globe2
} from "lucide-react"

export default function DocsPage() {
  return (
    <div className="flex-1 min-h-screen bg-background">
      <div className="max-w-6xl mx-auto py-8 sm:py-12 px-4 sm:px-6 md:px-8">
        
        {/* Hero Section matching Expo Docs Screenshot 1 */}
        <div className="mb-10 sm:mb-12">
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-3 text-foreground">
            Build &amp; scale commerce that runs anywhere
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground max-w-3xl leading-relaxed">
            API-first, multi-tenant infrastructure primitives powering 800+ B2B commerce capabilities natively with Rust, PostgreSQL, and distributed sagas.
          </p>
        </div>

        {/* 4 Feature Cards Grid matching Expo Docs Screenshot 1 */}
        <div className="grid gap-6 md:grid-cols-2 mb-12">
          
          {/* Card 1: Quick Start with Terminal */}
          <div className="rounded-2xl border border-zinc-800 bg-[#101317] p-6 shadow-xl flex flex-col justify-between">
            <div>
              <div className="flex items-center gap-2 mb-3 text-amber-400 font-semibold text-sm">
                <Zap className="h-4 w-4 fill-amber-400" />
                <span>Quick Start</span>
              </div>
              <DocsCodeBlock
                language="bash"
                filename="Terminal"
                code={`npm install fabric-io
# or using yarn / pnpm
pnpm add fabric-io`}
              />
            </div>
            <p className="text-xs sm:text-sm text-muted-foreground mt-3">
              Then continue{" "}
              <Link href="/docs/quickstart" className="text-blue-400 hover:underline font-medium">
                setting up your tenant environment
              </Link>.
            </p>
          </div>

          {/* Card 2: Universal Commerce Architecture with UI Illustration */}
          <div className="rounded-2xl border border-zinc-800 bg-gradient-to-br from-[#101317] to-blue-950/20 p-6 shadow-xl flex flex-col justify-between">
            <div>
              <h3 className="text-xl font-bold tracking-tight mb-2 text-foreground">
                Distributed Sagas &amp; B2B Workflows
              </h3>
              <p className="text-xs sm:text-sm text-muted-foreground mb-5 leading-relaxed">
                Orchestrate multi-step checkout sagas with automated compensating rollbacks, multi-tier PO approval nudges, and RFQ conversions.
              </p>

              {/* Styled Mock Illustration matching Expo 3-phone graphic */}
              <div className="rounded-xl border border-zinc-700/60 bg-zinc-900/80 p-4 mb-5 font-mono text-xs shadow-inner">
                <div className="flex items-center justify-between pb-2 border-b border-zinc-800 text-zinc-400">
                  <span className="flex items-center gap-2">
                    <Workflow className="h-3.5 w-3.5 text-blue-400" />
                    <span>Checkout Saga 2PC State Machine</span>
                  </span>
                  <span className="text-[10px] px-2 py-0.5 rounded-full bg-emerald-950/80 text-emerald-400 font-bold border border-emerald-800">
                    2PC COMMITTED
                  </span>
                </div>
                <div className="grid grid-cols-3 gap-2 mt-3 text-[11px] text-center">
                  <div className="p-2.5 rounded-lg bg-zinc-800/80 border border-zinc-700/70 text-zinc-200">
                    <div className="font-bold text-sky-400">1. Reserve</div>
                    <div className="text-[10px] text-zinc-400 mt-0.5">Inventory Svc</div>
                  </div>
                  <div className="p-2.5 rounded-lg bg-zinc-800/80 border border-zinc-700/70 text-zinc-200">
                    <div className="font-bold text-purple-400">2. Escrow</div>
                    <div className="text-[10px] text-zinc-400 mt-0.5">Payments Svc</div>
                  </div>
                  <div className="p-2.5 rounded-lg bg-zinc-800/80 border border-zinc-700/70 text-zinc-200">
                    <div className="font-bold text-emerald-400">3. Fulfill</div>
                    <div className="text-[10px] text-zinc-400 mt-0.5">Order Svc</div>
                  </div>
                </div>
              </div>
            </div>

            <div>
              <Link 
                href="/docs/api-commerce" 
                className="inline-flex items-center gap-2 px-4 py-2 rounded-full text-xs font-semibold bg-blue-600 text-white hover:bg-blue-500 transition-colors shadow-md"
              >
                Start tutorial <ArrowRight className="h-3.5 w-3.5" />
              </Link>
            </div>
          </div>

          {/* Card 3: Autonomous AI & Machine Learning */}
          <div className="rounded-2xl border border-zinc-800 bg-[#101317] p-6 shadow-xl flex flex-col justify-between">
            <div>
              <div className="flex items-center gap-3 mb-3">
                <div className="p-2 rounded-xl bg-purple-500/10 text-purple-400 border border-purple-500/20">
                  <Cpu className="h-5 w-5" />
                </div>
                <div>
                  <h3 className="text-base sm:text-lg font-bold text-foreground">ONNX Dynamic Pricing &amp; AI Agents</h3>
                  <p className="text-xs text-muted-foreground">Sub-millisecond inference for margin protection and procurement</p>
                </div>
              </div>
              <p className="text-xs sm:text-sm text-muted-foreground mb-4 leading-relaxed">
                Deploy ONNX neural models directly on incoming catalog quotes, monitor fraud feature stores in TimescaleDB, and run autonomous procurement agents.
              </p>
            </div>
            <div>
              <Link 
                href="/docs/api-ai" 
                className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full text-xs font-semibold border border-zinc-700 bg-zinc-800 hover:bg-zinc-700 text-zinc-200 transition-colors"
              >
                Explore AI Primitives <ChevronRight className="h-3.5 w-3.5" />
              </Link>
            </div>
          </div>

          {/* Card 4: SRE & Zero-Trust Infrastructure */}
          <div className="rounded-2xl border border-zinc-800 bg-gradient-to-br from-[#101317] to-emerald-950/20 p-6 shadow-xl flex flex-col justify-between">
            <div>
              <div className="flex items-center gap-3 mb-3">
                <div className="p-2 rounded-xl bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
                  <ShieldCheck className="h-5 w-5" />
                </div>
                <div>
                  <h3 className="text-base sm:text-lg font-bold text-foreground">eBPF Security &amp; KMS Encryption</h3>
                  <p className="text-xs text-muted-foreground">Post-Quantum column envelope cryptography &amp; kernel filtering</p>
                </div>
              </div>
              <p className="text-xs sm:text-sm text-muted-foreground mb-4 leading-relaxed">
                Enforce zero-trust egress policies in the Linux kernel via eBPF, tokenize sensitive IBANs in ephemeral vaults, and manage multi-region active-active clusters.
              </p>
            </div>
            <div>
              <Link 
                href="/docs/api-infrastructure" 
                className="inline-flex items-center gap-1.5 px-4 py-2 rounded-full text-xs font-semibold bg-emerald-600/90 text-white hover:bg-emerald-500 transition-colors shadow-md"
              >
                View SRE Topology <ArrowRight className="h-3.5 w-3.5" />
              </Link>
            </div>
          </div>
        </div>

        {/* Deploy from CLI Section matching Expo Docs Screenshot 1 */}
        <div className="mb-12">
          <div className="mb-4">
            <h2 className="text-xl sm:text-2xl font-bold tracking-tight text-foreground">Deploy from CLI</h2>
            <p className="text-xs sm:text-sm text-muted-foreground mt-1">
              Trigger checkout sagas, inspect stock ledgers, and manage tenants directly using command-line cURL or the SDK.
            </p>
          </div>
          <DocsCodeBlock
            language="bash"
            filename="Terminal"
            code={`curl -X POST https://api.caas.io/v1/commerce/checkout/sagas \\
  -H "Authorization: Bearer sk_live_YOUR_API_KEY" \\
  -H "x-tenant-id: 3fa85f64-5717-4562-b3fc-2c963f66afa6" \\
  -H "Content-Type: application/json" \\
  -d '{"order_id": "11111111-1111-1111-1111-111111111111", "account_id": "22222222-2222-2222-2222-222222222222", "amount": 125000}'`}
          />
        </div>

        {/* Explore by Architecture Domain Section */}
        <div className="mb-12">
          <h2 className="text-xl sm:text-2xl font-bold tracking-tight mb-6 text-foreground">
            Explore by Architecture Domain
          </h2>
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {[
              { title: "B2B Commerce Workflows", desc: "Sagas, RFQ cycles, and multi-tier PO approvals", href: "/docs/api-commerce", port: "Port 3005" },
              { title: "AI & Machine Learning", desc: "ONNX dynamic pricing, vector search, and digital twins", href: "/docs/api-ai", port: "Port 3007" },
              { title: "Growth & Retention", desc: "Attribution models, drip campaigns, and loyalty tiers", href: "/docs/api-growth", port: "Port 3007" },
              { title: "Data Engineering & CDC", desc: "Debezium CDC, ClickHouse sync, and Polars queries", href: "/docs/api-data-engineering", port: "Port 3007" },
              { title: "Security & Compliance", desc: "KMS envelope encryption, vault tokens, and residency", href: "/docs/api-security", port: "Port 3002" },
              { title: "Catalog & Variant Matrices", desc: "Multi-dimensional variant matrices and stock ledgers", href: "/docs/api-catalog", port: "Port 3003" },
            ].map((svc) => (
              <Link 
                key={svc.title}
                href={svc.href}
                className="group flex flex-col justify-between p-4 rounded-xl border border-border bg-card hover:border-blue-500/50 hover:bg-accent/40 transition-all shadow-sm"
              >
                <div>
                  <div className="flex items-center justify-between mb-1.5">
                    <span className="font-semibold text-sm text-foreground group-hover:text-blue-400 transition-colors">
                      {svc.title}
                    </span>
                    <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-muted text-muted-foreground">
                      {svc.port}
                    </span>
                  </div>
                  <p className="text-xs text-muted-foreground leading-relaxed">
                    {svc.desc}
                  </p>
                </div>
                <div className="flex items-center gap-1 text-xs text-blue-400 font-medium mt-3">
                  <span>View API Specs</span>
                  <ChevronRight className="h-3.5 w-3.5 group-hover:translate-x-0.5 transition-transform" />
                </div>
              </Link>
            ))}
          </div>
        </div>

      </div>
    </div>
  )
}
