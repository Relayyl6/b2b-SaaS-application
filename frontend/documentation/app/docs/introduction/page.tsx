import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "platform-vision", title: "The Platform Vision", level: 2 },
  { id: "core-moats", title: "The Five Core Moats", level: 2 },
  { id: "next-steps", title: "Next Steps", level: 2 },
]

export default function IntroductionDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Introduction to CaaS</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Welcome to the Commerce-as-a-Service (CaaS) platform—the commerce infrastructure primitive that B2B companies build their products on top of.
        </p>

        <section id="platform-vision" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">The Platform Vision</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Think of this platform as <strong>Stripe for B2B Commerce Operations</strong>. It is an API-first, multi-tenant platform handling every layer of the commerce stack. Rather than spending years building complex B2B workflows, merchants can deploy and scale operations in days.
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            It is modeled after industry-leading APIs like Stripe, Supabase, and Cloudflare.
          </p>
        </section>

        <section id="core-moats" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">The Five Core Moats</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our architecture is defined by five distinct capabilities that differentiate it from traditional commerce APIs:
          </p>
          <ul className="list-disc pl-6 space-y-3 text-muted-foreground mb-6">
            <li><strong>API-First Configurability:</strong> Scoped, rotatable keys with live/test environments for every tenant.</li>
            <li><strong>Critical Request Analysis:</strong> Every HTTP request is analyzed (latency, tenant, scope, size) and logged to TimescaleDB.</li>
            <li><strong>Extreme Data Extensibility:</strong> Every entity carries a <code>metadata: JSONB</code> field for custom tenant data.</li>
            <li><strong>Real-Time Event Streaming:</strong> Tenants subscribe to domain events (e.g., <code>order.created</code>, <code>payment.failed</code>) via webhooks with HMAC-SHA256 verification.</li>
            <li><strong>Hybrid Multi-Tenancy:</strong> Free and Growth tiers use a shared PostgreSQL pool with Row-Level Security (RLS), while Enterprise users receive dedicated database pools for zero data commingling.</li>
          </ul>
        </section>

        <section id="next-steps" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Next Steps</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Explore the architecture or dive right into integrating the API.
          </p>
          <ul className="list-disc pl-6 space-y-3 text-muted-foreground mb-6">
            <li><a href="/docs/architecture" className="text-primary hover:underline">Platform Architecture</a></li>
            <li><a href="/docs/quickstart" className="text-primary hover:underline">Quickstart Guide</a></li>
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
