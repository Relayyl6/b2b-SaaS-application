import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "create-inventory", title: "Create Inventory", level: 2 },
  { id: "get-inventory", title: "Get Inventory", level: 2 },
  { id: "update-stock", title: "Update Stock", level: 2 },
]

export default function InventoryApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Inventory API</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Manage stock levels, warehouses, and real-time stock reservations.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Inventory API controls the available stock for products. It handles real-time stock deductions, reservations (when items are added to a cart), and low-stock alerts.
          </p>
          <div className="bg-muted p-4 rounded-md mb-4">
            <h4 className="font-medium">Authentication</h4>
            <p className="text-sm">Requires a Bearer token or API Key with <code>inventory:write</code> or <code>inventory:read</code> scope.</p>
          </div>
        </section>

        <section id="create-inventory" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Create Inventory Record</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Initialize an inventory tracker for a new product.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`POST /inventory`} />
          <DocsCodeBlock language="json" code={`{
  "supplier_id": "uuid",
  "product_id": "uuid",
  "available": 100,
  "reserved": 0,
  "warehouse_id": "uuid"
}`} />
        </section>

        <section id="get-inventory" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Get Inventory</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Retrieve inventory levels for a specific product or a whole supplier.
          </p>
          <h3 className="text-lg font-medium mb-2">Single Product</h3>
          <DocsCodeBlock language="bash" code={`GET /inventory/{supplier_id}/{product_id}`} />
          <h3 className="text-lg font-medium mt-4 mb-2">All Products by Supplier</h3>
          <DocsCodeBlock language="bash" code={`GET /inventory/{supplier_id}`} />
        </section>

        <section id="update-stock" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Update Stock</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Manually update stock levels (e.g. after a physical warehouse count). Note that orders automatically adjust inventory via events.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`POST /inventory/{supplier_id}/update`} />
          <DocsCodeBlock language="json" code={`{
  "product_id": "uuid",
  "quantity_change": 50,
  "reason": "restock"
}`} />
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
