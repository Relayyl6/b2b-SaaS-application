import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "create-order", title: "Create Order", level: 2 },
  { id: "get-order", title: "Get Order", level: 2 },
  { id: "update-status", title: "Update Status", level: 2 },
  { id: "delete-order", title: "Delete Order", level: 2 },
]

export default function OrdersApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Orders API</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Create and manage customer orders, orchestrate distributed sagas for inventory reservation and payment processing.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Orders API uses optimistic concurrency control and distributed sagas to guarantee consistency across services (inventory, payments, logistics).
          </p>
          <div className="bg-muted p-4 rounded-md mb-4">
            <h4 className="font-medium">Authentication</h4>
            <p className="text-sm">Requires <code>orders:write</code> or <code>orders:read</code> scopes.</p>
          </div>
        </section>

        <section id="create-order" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Create Order</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Creates a new order and triggers the distributed saga to reserve inventory and initiate fraud checks.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`POST /api/v1/orders`} />
          <DocsCodeBlock language="json" code={`{
  "user_id": "uuid",
  "supplier_id": "uuid",
  "product_id": "uuid",
  "qty": 2,
  "items": [
    { "name": "Item 1", "price": 50.00 }
  ]
}`} />
          <h3 className="text-lg font-medium mt-4 mb-2">SDK Example</h3>
          <DocsCodeBlock language="typescript" code={`const order = await client.orders.create({
  userId: 'USER_UUID',
  supplierId: 'SUPPLIER_UUID',
  productId: 'PRODUCT_UUID',
  qty: 2,
  items: [{ name: "Item 1" }]
});`} />
        </section>

        <section id="get-order" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Get Order</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Fetch order details by its ID.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`GET /api/v1/orders/{id}`} />
        </section>

        <section id="update-status" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Update Order Status</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Move the order through its lifecycle (Pending, Confirmed, Shipped, Delivered, Cancelled). Uses expected_version for optimistic concurrency.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`PUT /api/v1/orders/{id}/status`} />
          <DocsCodeBlock language="json" code={`{
  "new_status": "Shipped",
  "expected_version": 2
}`} />
        </section>

        <section id="delete-order" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Delete Order</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Soft deletes an order if it is in a cancellable state.
          </p>
          <h3 className="text-lg font-medium mb-2">HTTP Request</h3>
          <DocsCodeBlock language="bash" code={`DELETE /api/v1/orders/{id}/{user_id}`} />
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
