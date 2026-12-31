import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "vendor-creation", title: "1. Vendor Creation", level: 2 },
  { id: "kyc-verification", title: "2. KYC Verification", level: 2 },
  { id: "inventory-sync", title: "3. Inventory Sync", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Dropshipper Onboarding</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Learn how to onboard B2B vendors and dropshippers with automated KYC and Stripe Linkage.
        </p>

        <section id="vendor-creation" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Vendor Creation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Create a new supplier in the Supplier Management service.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`await client.suppliers.create({
  name: 'Acme Logistics',
  type: 'dropshipper',
  contact_email: 'ops@acmelogistics.com'
});`}
          />
        </section>

        <section id="kyc-verification" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. KYC Verification</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Initiate automated KYC verification using Stripe Identity.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/suppliers/SUPPLIER_ID/kyc \\
  -H "x-tenant-id: YOUR_TENANT_ID"`}
          />
        </section>

        <section id="inventory-sync" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Inventory Sync</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Dropshippers can sync their inventory via our native Polars dataframes integration for messy CSV/Excel files.
          </p>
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
