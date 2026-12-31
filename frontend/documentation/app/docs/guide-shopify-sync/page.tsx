import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "1. Overview", level: 2 },
  { id: "authentication", title: "2. Authentication", level: 2 },
  { id: "webhook-setup", title: "3. Webhook Setup", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Syncing Shopify Inventory</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Learn how to synchronize your Shopify Plus inventory natively using our high-performance Polars dataframes and WebSocket streams.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our CaaS platform provides native integration with Shopify, allowing sub-millisecond inventory sync. Unlike Shopify Plus which relies on brittle third-party apps, our Rust broker pushes inventory deltas via WebSockets directly to terminals.
          </p>
        </section>

        <section id="authentication" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Authentication</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            First, configure your Shopify credentials in the Tenant Management service. The system securely encrypts the access tokens.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/integrations/shopify \\
  -H "x-tenant-id: YOUR_TENANT_ID" \\
  -d '{"store_url": "myshopify.com", "access_token": "shpat_..."}'`}
          />
        </section>

        <section id="webhook-setup" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Webhook Setup</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Set up webhook subscriptions for inventory updates.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`import { Fabric } from 'fabric-io';

const client = new Fabric({ apiKey: 'sk_live_...', tenantId: '...' });
await client.webhooks.create({
  event: 'inventory.updated',
  target_url: 'https://api.caas-platform.com/v1/shopify/sync'
});`}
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
