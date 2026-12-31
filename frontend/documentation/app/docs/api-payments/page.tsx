import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "intents", title: "Payment Intents", level: 2 },
  { id: "actions", title: "Payment Actions", level: 2 },
  { id: "webhooks", title: "Webhooks", level: 2 },
]

export default function PaymentsApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Payments API</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Process payments, manage Stripe intents, handle refunds and split transfers.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Payments API bridges your commerce platform with Stripe (and other gateways). It handles ledgers, idempotent payment state machines, and billing for tenants.
          </p>
          <div className="bg-muted p-4 rounded-md mb-4">
            <h4 className="font-medium">Authentication</h4>
            <p className="text-sm">Requires <code>payments:write</code> or <code>payments:read</code> scopes.</p>
          </div>
        </section>

        <section id="intents" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Payment Intents</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Create and retrieve payment intents for processing checkout flows.
          </p>
          <h3 className="text-lg font-medium mb-2">Create Intent</h3>
          <DocsCodeBlock language="bash" code={`POST /intents`} />
          <DocsCodeBlock language="json" code={`{
  "amount": 15000,
  "currency": "usd",
  "order_id": "uuid",
  "customer_id": "uuid"
}`} />
          <h3 className="text-lg font-medium mt-4 mb-2">Get Intent</h3>
          <DocsCodeBlock language="bash" code={`GET /intents/{id}`} />
        </section>

        <section id="actions" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Payment Actions</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage the lifecycle of a payment, including manual captures, refunds, and multi-party transfers (marketplaces).
          </p>
          <h3 className="text-lg font-medium mb-2">Mark Succeeded / Failed</h3>
          <DocsCodeBlock language="bash" code={`POST /{id}/succeed
POST /{id}/fail`} />
          
          <h3 className="text-lg font-medium mt-4 mb-2">Refund</h3>
          <DocsCodeBlock language="bash" code={`POST /{id}/refund`} />

          <h3 className="text-lg font-medium mt-4 mb-2">Transfer to Supplier (Split)</h3>
          <DocsCodeBlock language="bash" code={`POST /{id}/transfer`} />
        </section>

        <section id="webhooks" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Webhooks</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Endpoints for listening to external payment gateway (Stripe) updates.
          </p>
          <DocsCodeBlock language="bash" code={`POST /webhook
POST /webhooks/billing`} />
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
