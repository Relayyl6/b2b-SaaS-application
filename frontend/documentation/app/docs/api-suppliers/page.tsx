import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "suppliers", title: "Supplier Lifecycle Management", level: 2 },
  { id: "kyc", title: "Compliance & KYC", level: 2 },
  { id: "financials", title: "Financial Accounts & Rules", level: 2 },
  { id: "inventory", title: "Inventory Syncing", level: 2 },
]

export default function SuppliersApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-4">Suppliers API</h1>
        <p className="text-base sm:text-lg text-muted-foreground mb-8">
          Onboard marketplace vendors, manage KYC/KYB compliance, and orchestrate split payout rules.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Supplier API handles vendor management. It supports compliance integrations (KYC), custom webhook routing per vendor, geographic presence, and B2B payout configuration.
          </p>
          <div className="bg-muted p-4 rounded-md mb-4">
            <h4 className="font-medium">Authentication</h4>
            <p className="text-sm">Requires <code>suppliers:write</code> or <code>suppliers:read</code> scopes.</p>
          </div>
        </section>

        <section id="suppliers" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Supplier Lifecycle Management</h2>
          <DocsCodeBlock language="bash" code={`POST /v1/suppliers
GET /v1/suppliers/{id}
PATCH /v1/suppliers/{id}
DELETE /v1/suppliers/{id}`} />
        </section>

        <section id="kyc" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Compliance & KYC</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Initiate automated KYB/KYC verification flows and upload identity documents.
          </p>
          <DocsCodeBlock language="bash" code={`POST /v1/suppliers/{id}/kyc/initiate
POST /v1/suppliers/{id}/kyc/documents
GET /v1/suppliers/{id}/kyc/status
POST /v1/suppliers/kyc/webhooks`} />
        </section>

        <section id="financials" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Financials & Split Payouts</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Configure how a vendor gets paid, including setting up automated fee splits and reviewing balances.
          </p>
          <DocsCodeBlock language="bash" code={`POST /v1/suppliers/{id}/financial-accounts
POST /v1/suppliers/{id}/payout-rules
GET /v1/suppliers/{id}/balances
POST /v1/suppliers/{id}/payouts/simulate`} />
        </section>

        <section id="inventory" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Inventory Syncing & Logistics</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Allow third-party vendors to push stock updates or register webhooks for realtime event syncing.
          </p>
          <DocsCodeBlock language="bash" code={`POST /v1/suppliers/{id}/inventory/sync
PUT /v1/suppliers/{id}/inventory/webhooks
GET /v1/suppliers/{id}/inventory/health
POST /v1/suppliers/{id}/regions`} />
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
