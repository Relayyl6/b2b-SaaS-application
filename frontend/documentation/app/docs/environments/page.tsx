import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "base-urls", title: "Base URLs", level: 2 },
  { id: "live-vs-test", title: "Live vs Test Environments", level: 2 },
  { id: "routing", title: "API Gateway Routing", level: 2 },
]

export default function EnvironmentsDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Environments & Base URLs</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Understand how the CaaS API is structured, base paths, and environment segregation.
        </p>

        <section id="base-urls" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Base URLs</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All API requests must be made over HTTPS. The production endpoints are routed through our global eBPF-based load balancer.
          </p>
          <DocsCodeBlock 
            language="text"
            code={`Production: https://api.caas-platform.com
Sandbox:    https://api.sandbox.caas-platform.com`}
          />
        </section>

        <section id="live-vs-test" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Live vs Test Environments</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every tenant is equipped with logically isolated <strong>Live</strong> and <strong>Test</strong> environments. Objects created in Test mode do not affect Live data and cannot be transferred.
          </p>
          <ul className="list-disc pl-6 space-y-3 text-muted-foreground mb-6">
            <li><strong>Live Keys:</strong> Prefix <code>sk_live_...</code> and <code>pk_live_...</code></li>
            <li><strong>Test Keys:</strong> Prefix <code>sk_test_...</code> and <code>pk_test_...</code></li>
          </ul>
          <p className="leading-7 text-muted-foreground mb-4">
            Your API key automatically determines the mode. If you use a test key, the API simulates payments, inventory stock reservations, and webhooks without triggering real-world actions.
          </p>
        </section>

        <section id="routing" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">API Gateway Routing</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our Nginx API Gateway routes requests to specific microservices based on the path. Example routes:
          </p>
          <ul className="list-disc pl-6 space-y-3 text-muted-foreground mb-6">
            <li><code>/v1/tenants</code> ➔ Tenant Management</li>
            <li><code>/api/v1/auth</code> ➔ User Management</li>
            <li><code>/products</code> ➔ Product Catalog</li>
            <li><code>/api/v1/orders</code> ➔ Order Service</li>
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
