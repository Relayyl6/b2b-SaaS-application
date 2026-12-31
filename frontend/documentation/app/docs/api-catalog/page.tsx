import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "protocol-matrix", title: "Catalog & Inventory Protocol Matrix", level: 2 },
  { id: "variant-matrices", title: "Multi-Dimensional Variant Matrices", level: 2 },
  { id: "lot-batch-tracking", title: "Lot & Batch Regulatory Tracking", level: 2 },
  { id: "shelf-life", title: "Expiration & Shelf-Life Management", level: 2 },
  { id: "real-time-reservation", title: "Real-Time Stock Reservations", level: 2 },
  { id: "inventory-ledgers", title: "Event-Sourced Inventory Ledgers", level: 2 },
  { id: "safety-thresholds", title: "Safety Stock & Replenishment Triggers", level: 2 },
  { id: "sdk-usage", title: "TypeScript SDK Catalog Client", level: 2 },
]

export default function CatalogApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-4">
          Catalog &amp; Inventory API
        </h1>
        <p className="text-base sm:text-lg text-muted-foreground mb-8">
          The high-throughput engine for B2B procurement and supply chain networks. Handles multi-dimensional variant matrices, 
          event-sourced financial stock ledgers, regulatory lot/batch traceability, and Redis Lua-scripted atomic reservations.
        </p>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Designed for the extreme scale of heavy manufacturing catalogs, 3PL logistics, and strict regulatory compliance. 
            All endpoints enforce multi-tenant Row-Level Security in PostgreSQL, while flash reservations operate on in-memory Redis cluster clusters.
          </p>
          <div className="rounded-md border border-border bg-muted/50 p-4 text-sm text-muted-foreground">
            <strong className="text-foreground">Base Scopes:</strong> <code>/api/v1/catalog</code> &amp; <code>/api/v1/inventory</code><br />
            <strong className="text-foreground">Authentication:</strong> Bearer Token / API Key (<code>sk_live_...</code>)<br />
            <strong className="text-foreground">Data Storage:</strong> PostgreSQL 16 with GIN-indexed <code>JSONB</code> matrices and append-only immutable ledgers
          </div>
        </section>

        {/* Protocol Matrix Table */}
        <section id="protocol-matrix" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Catalog &amp; Inventory Protocol Matrix</h2>
          <div className="overflow-x-auto border rounded-lg mb-6">
            <table className="w-full text-sm text-left">
              <thead className="bg-muted text-muted-foreground text-xs uppercase font-mono border-b">
                <tr>
                  <th className="py-2.5 px-4">Entity</th>
                  <th className="py-2.5 px-4">Base Endpoint</th>
                  <th className="py-2.5 px-4">Supported Methods</th>
                  <th className="py-2.5 px-4">Permission</th>
                </tr>
              </thead>
              <tbody className="divide-y text-muted-foreground font-mono text-xs">
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Variant Matrices</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/catalog/variant-matrices</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">catalog:write, catalog:read</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Lot &amp; Batch Tracking</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/lots</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">inventory:write, inventory:read</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Shelf-Life &amp; Expiration</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/shelf-life</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">inventory:write, inventory:read</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Stock Reservations</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/reservations</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, DELETE</td>
                  <td className="py-2 px-4">inventory:write, inventory:read</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Inventory Ledgers</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/ledgers</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;</td>
                  <td className="py-2 px-4">inventory:read, inventory:admin</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Safety Stock Thresholds</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/thresholds</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">inventory:write, inventory:read</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Automated Replenishments</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/inventory/replenishments</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;</td>
                  <td className="py-2 px-4">inventory:write, inventory:read</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* Variant Matrices */}
        <section id="variant-matrices" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Multi-Dimensional Variant Matrices</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Avoids relational Cartesian explosion by storing complex manufacturing axes directly in indexed JSONB structures:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# 1. Provision Variant Matrix (POST)
curl -X POST https://api.caas-platform.com/v1/catalog/variant-matrices \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "base_product_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
    "dimensions": ["PressureRating", "ThreadDiameter", "MaterialAlloy"],
    "variants": [
      {
        "sku": "VALVE-10K-DN50-INC718",
        "attributes": {
          "PressureRating": "10000PSI",
          "ThreadDiameter": "DN50",
          "MaterialAlloy": "Inconel 718"
        },
        "price_cents": 145000
      }
    ]
  }'

# 2. Query Matrices by Product (GET)
curl -X GET "https://api.caas-platform.com/v1/catalog/variant-matrices?base_product_id=8a3a3036-7c05-4f36-9b59-99a38fbe6c46" \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"`}
          />
        </section>

        {/* Lot and Batch Tracking */}
        <section id="lot-batch-tracking" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Lot &amp; Batch Regulatory Tracking</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Track manufacturing heat codes, mill test certificates (MTC), and quality inspector signatures:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Ingest Manufacturing Lot (POST)
curl -X POST https://api.caas-platform.com/v1/inventory/lots \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "lot_number": "HEAT-88192-A",
    "sku": "VALVE-10K-DN50-INC718",
    "initial_quantity": 250,
    "manufactured_date": "2026-09-15T08:00:00Z",
    "certification_url": "https://storage.caas-platform.com/certs/mtc_88192a.pdf"
  }'`}
          />
        </section>

        {/* Shelf Life */}
        <section id="shelf-life" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Expiration &amp; Shelf-Life Management</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enforce First-Expired-First-Out (FEFO) logistics and receive quarantine alerts before shelf-life thresholds breach:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Configure Expiration Watchdog (POST)
curl -X POST https://api.caas-platform.com/v1/inventory/shelf-life \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "sku": "RESIN-EPOXY-CAT9",
    "total_shelf_life_days": 180,
    "quarantine_prior_days": 30
  }'`}
          />
        </section>

        {/* Real-Time Reservation */}
        <section id="real-time-reservation" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Real-Time Stock Reservations</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Lock stock for checkout sessions using Redis atomic Lua decrements to ensure zero overselling at 10,000+ TPS:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Reserve Stock with TTL (POST)
curl -X POST https://api.caas-platform.com/v1/inventory/reservations \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "order_id": "ord_pending_8812",
    "sku": "BEARING-CR-45",
    "quantity": 100,
    "ttl_seconds": 900
  }'

# Release / Void Reservation (DELETE /{id})
curl -X DELETE https://api.caas-platform.com/v1/inventory/reservations/res_8812 \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"`}
          />
        </section>

        {/* Inventory Ledgers */}
        <section id="inventory-ledgers" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Event-Sourced Inventory Ledgers</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Audit every physical inventory delta with immutable double-entry ledger rows:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Ingest Immutable Inventory Delta (POST)
curl -X POST https://api.caas-platform.com/v1/inventory/ledgers \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "sku": "BEARING-CR-45",
    "delta": -15,
    "reason_code": "ORDER_DISPATCH",
    "reference_id": "ord_99812"
  }'`}
          />
        </section>

        {/* Safety Thresholds */}
        <section id="safety-thresholds" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Safety Stock &amp; Replenishment Triggers</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Automatically generate draft Purchase Orders to pre-configured primary suppliers when inventory drops below safety buffers:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Configure Safety Stock Threshold (POST)
curl -X POST https://api.caas-platform.com/v1/inventory/thresholds \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "sku": "BEARING-CR-45",
    "warehouse_id": "wh_frankfurt_01",
    "minimum_threshold": 500,
    "target_replenish_quantity": 2500,
    "preferred_supplier_id": "sup_skf_industrial"
  }'`}
          />
        </section>

        {/* TypeScript SDK Usage */}
        <section id="sdk-usage" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">TypeScript SDK Catalog Client</h2>
          <DocsCodeBlock
            language="typescript"
            code={`import { Fabric } from 'fabric-io';

const client = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// 1. Provision Multi-Dimensional Variant Matrix
const matrix = await client.catalog.createVariantMatrix({
  base_product_id: '8a3a3036-7c05-4f36-9b59-99a38fbe6c46',
  dimensions: ['Color', 'Size', 'Material'],
  variants: [
    { sku: 'TSH-BLK-L-COT', attributes: { Color: 'Black', Size: 'Large' } }
  ]
});

// 2. Reserve Stock Atomically with TTL
const res = await client.catalog.reserveInventory({
  sku: 'BEARING-CR-45',
  quantity: 50,
  ttl_seconds: 900
});
console.log('Stock Reserved:', res.reservation_id);`}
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
