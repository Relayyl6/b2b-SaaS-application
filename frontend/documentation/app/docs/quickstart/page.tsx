import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { DocsAccordion } from "@/components/docs-accordion"

const tocItems = [
  { id: "prerequisites", title: "Prerequisites & Credentials", level: 2 },
  { id: "step-1", title: "1. Create a Tenant", level: 2 },
  { id: "step-2", title: "2. Generate API Keys", level: 2 },
  { id: "step-3", title: "3. Install the SDK", level: 2 },
  { id: "step-4", title: "4. Make Your First Request", level: 2 },
]

export default function QuickstartDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-4 sm:px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-4 text-foreground">
          Quickstart Guide
        </h1>
        <p className="text-base sm:text-lg text-muted-foreground mb-10 leading-relaxed">
          Get up and running with the CaaS Platform in less than 5 minutes. Mint scoped API credentials, initialize the client, and execute your first distributed transaction.
        </p>

        {/* Prerequisites Accordions matching Expo Docs Screenshot 4 */}
        <section id="prerequisites" className="mb-12 scroll-mt-24">
          <h2 className="text-xl sm:text-2xl font-semibold tracking-tight border-b pb-2 mb-4 text-foreground">
            Prerequisites &amp; Environment Setup
          </h2>
          <p className="text-sm text-muted-foreground mb-4">
            Before executing live transactions, ensure your organization meets developer account requirements:
          </p>

          <DocsAccordion
            items={[
              {
                title: "PostgreSQL 16 with pgvector & TimescaleDB is required for persistence.",
                content: (
                  <div className="space-y-2 text-xs">
                    <p>Ensure your Lakebase or self-hosted PostgreSQL cluster has the extensions installed:</p>
                    <code className="block p-2 rounded bg-zinc-900 border border-zinc-800 font-mono text-zinc-300">
                      CREATE EXTENSION IF NOT EXISTS &quot;uuid-ossp&quot;; CREATE EXTENSION IF NOT EXISTS vector;
                    </code>
                  </div>
                ),
              },
              {
                title: "Stripe Connect Merchant Account is required for split marketplace payouts.",
                content: (
                  <div className="space-y-2 text-xs">
                    <p>Link your Stripe platform keys in the Tenant Management portal to enable automated 2-party escrow holds and transfers.</p>
                  </div>
                ),
              },
            ]}
          />

          <div className="mt-6">
            <h3 className="text-base font-semibold text-foreground mb-2">Tenant API Credentials</h3>
            <p className="text-xs text-muted-foreground mb-3 leading-relaxed">
              Whether you are generating keys via the Developer Dashboard or the CLI, the credentials service handles HMAC-SHA256 key hashing:
            </p>
            <ul className="space-y-2 text-xs text-muted-foreground list-disc pl-5">
              <li>
                If you have not yet generated a key, use the tenant service by clicking{" "}
                <span className="font-mono px-1.5 py-0.5 rounded bg-zinc-800 border border-zinc-700 text-zinc-200">Generate new key</span>{" "}
                in the developer console.
              </li>
              <li>
                For test environments, prefix keys with{" "}
                <span className="font-mono px-1.5 py-0.5 rounded bg-zinc-800 border border-zinc-700 text-zinc-200">sk_test_</span>{" "}
                to isolate data without incurring payment charges.
              </li>
            </ul>
          </div>
        </section>

        {/* Step 1 */}
        <section id="step-1" className="mb-12 scroll-mt-24">
          <h2 className="text-xl sm:text-2xl font-semibold tracking-tight border-b pb-2 mb-4 text-foreground">
            1. Create a Tenant
          </h2>
          <p className="text-sm text-muted-foreground mb-4">
            Everything in the platform is isolated via Row-Level Security (RLS) to a Tenant. Create your organization workspace:
          </p>
          <DocsCodeBlock 
            language="bash"
            filename="Terminal"
            code={`curl -X POST https://api.caas.io/v1/tenants \\
  -H "Content-Type: application/json" \\
  -d '{"name": "Industrial Supplies Corp", "plan": "growth"}'`}
          />
        </section>

        {/* Step 2 */}
        <section id="step-2" className="mb-12 scroll-mt-24">
          <h2 className="text-xl sm:text-2xl font-semibold tracking-tight border-b pb-2 mb-4 text-foreground">
            2. Generate Scoped API Keys
          </h2>
          <p className="text-sm text-muted-foreground mb-4">
            Mint an authenticated secret key with scoped permissions to talk to the API gateway.
          </p>
          <DocsCodeBlock 
            language="bash"
            filename="Terminal"
            code={`curl -X POST https://api.caas.io/v1/tenants/YOUR_TENANT_ID/keys \\
  -H "Content-Type: application/json" \\
  -d '{"name": "Production Key", "scopes": ["orders:read", "orders:write", "catalog:*"]}'`}
          />
        </section>

        {/* Step 3 */}
        <section id="step-3" className="mb-12 scroll-mt-24">
          <h2 className="text-xl sm:text-2xl font-semibold tracking-tight border-b pb-2 mb-4 text-foreground">
            3. Install the Client SDK
          </h2>
          <p className="text-sm text-muted-foreground mb-4">
            Install the official client for your runtime platform:
          </p>
          <DocsCodeBlock 
            tabs={[
              { label: "Node.js / npm", lang: "bash", code: "npm install fabric-io" },
              { label: "pnpm", lang: "bash", code: "pnpm add fabric-io" },
              { label: "Python (pip)", lang: "bash", code: "pip install caas-sdk" },
              { label: "Rust (Cargo)", lang: "bash", code: "cargo add caas-sdk" },
            ]}
          />
        </section>

        {/* Step 4 */}
        <section id="step-4" className="mb-12 scroll-mt-24">
          <h2 className="text-xl sm:text-2xl font-semibold tracking-tight border-b pb-2 mb-4 text-foreground">
            4. Make Your First Request
          </h2>
          <p className="text-sm text-muted-foreground mb-4">
            Initialize the SDK client with your secret key and execute an authenticated product creation:
          </p>
          <DocsCodeBlock 
            language="typescript"
            filename="quickstart.ts"
            code={`import { Fabric } from 'fabric-io';

const client = new Fabric({
  apiKey: 'sk_live_YOUR_API_KEY',
  tenantId: '3fa85f64-5717-4562-b3fc-2c963f66afa6',
  environment: 'production'
});

async function run() {
  const product = await client.catalog.createProduct({
    title: 'High-Torque Industrial Drill',
    sku: 'HT-DRILL-9000',
    base_price: 349.99,
    currency: 'USD',
    inventory_count: 50
  });
  
  console.log('Created product in tenant pool:', product.id);
}

run().catch(console.error);`}
          />
        </section>
      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-20 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
