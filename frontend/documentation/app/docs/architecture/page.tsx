import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Mermaid } from "@/components/mermaid"

const tocItems = [
  { id: "platform-vision", title: "Platform Vision", level: 2 },
  { id: "core-moats", title: "The Five Core Moats", level: 3 },
  { id: "technology-backbone", title: "Technology Backbone", level: 2 },
  { id: "infrastructure-sre", title: "Infrastructure & SRE", level: 2 },
  { id: "multi-cloud-karmada", title: "Multi-Cloud Federation (Karmada)", level: 3 },
  { id: "spot-arbitrage", title: "Spot Instance AI Arbitrage", level: 3 },
  { id: "crdt-sync", title: "Planet-Scale CRDT Sync", level: 3 },
  { id: "ai-automation", title: "AI & Automation", level: 2 },
  { id: "fintech-billing", title: "FinTech & Billing", level: 2 }
]

export default function ArchitectureDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Platform Architecture</h1>
        <p className="text-lg text-muted-foreground mb-10">
          A high-performance, event-driven microservices backend engineered for scale and enterprise reliability.
        </p>

        <section id="platform-vision" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Platform Vision</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            You are building <strong>Commerce-as-a-Service (CaaS)</strong> - the commerce infrastructure primitive that B2B companies build their products on top of. Think of it as <strong>Stripe for B2B Commerce Operations</strong>: an API-first, multi-tenant platform that handles every layer of the commerce stack so merchants can ship in days, not years.
          </p>
          
          <h3 id="core-moats" className="text-xl font-semibold mt-8 mb-4">The Five Core Moats</h3>
          <ul className="space-y-4 text-muted-foreground list-disc list-inside">
            <li><strong>API-First Configurability:</strong> Every tenant gets scoped, rotatable keys with live/test environments (similar to Stripe).</li>
            <li><strong>Critical Request Analysis:</strong> Every HTTP request is analyzed for latency, tenant, scope, and payload size, logged to TimescaleDB.</li>
            <li><strong>Extreme Data Extensibility:</strong> Every entity (Order, Product, User) carries a <code>metadata: JSONB</code> field for custom business logic.</li>
            <li><strong>Real-time Event Streaming:</strong> Tenants subscribe to <code>order.created</code>, <code>payment.failed</code>, etc., via webhooks with HMAC-SHA256 verification.</li>
            <li><strong>Hybrid Multi-Tenancy:</strong> Free/Pro tiers share a Postgres pool with Row-Level Security (RLS). Enterprise tiers use dedicated DB pools with zero data commingling.</li>
          </ul>
        </section>

        <section id="technology-backbone" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Technology Backbone</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform strictly enforces a modern, pure-Rust stack. High throughput, zero-cost abstractions, memory safety, and minimal execution overhead are fundamental.
          </p>

          <Mermaid chart={`flowchart TD
    subgraph Clients & Consumers ["Client & Consumer Layer"]
        Browser["Web Application / Admin Portal"]
        MobileApp["Mobile Apps (iOS / Android)"]
        APIKeyClient["Third-Party SaaS Integration (API Keys)"]
    end

    subgraph Boundary ["API Gateway & Reverse Proxy Boundary"]
        Nginx["Nginx Reverse Proxy & API Gateway (:8080)<br/>- Load Balancing<br/>- Rate Limiting<br/>- Request SSL Termination<br/>- Aggregated /docs/ Swagger UI Portal"]
    end

    Clients & Consumers -->|"HTTP/HTTPS REST"| Nginx

    subgraph CoreServices ["Core SaaS & Identity Microservices"]
        UserSvc["user-management (:3004)<br/>- Auth & JWT Issuance<br/>- Argon2 Password Hashing<br/>- RBAC (Admin, TenantAdmin, User)<br/>Database: PostgreSQL (users_db)"]
        TenantSvc["tenant-management (:3002)<br/>- SaaS Provisioning<br/>- API Key Generation (sk_..., pk_...)<br/>- Tier Limits (Free, Growth, Enterprise)<br/>Database: PostgreSQL (commerce_control)"]
        SupplierSvc["supplier-management (:3011)<br/>- B2B Vendor Onboarding<br/>- KYC Verification & Stripe Linkage<br/>Database: PostgreSQL (suppliers_db)"]
        CatalogSvc["product-catalog (:3003)<br/>- Product Lifecycle & SKU Variants<br/>- Cloudinary Signed Uploads<br/>Database: PostgreSQL (products_db)"]
    end

    subgraph FulfillmentEngine ["Order Processing & Logistics Engine"]
        OrderSvc["order-service (:3005)<br/>- Optimistic Concurrency (version)<br/>- State Machine Transitions<br/>Database: PostgreSQL (orders_db)"]
        InventorySvc["inventory-management (:3006)<br/>- Real-time Stock Reservation<br/>- Cache Invalidation & Low-Stock Alerts<br/>Database: PostgreSQL (inventory_db)"]
        PaymentSvc["payments (:3010)<br/>- Idempotent Payment Intents<br/>- Stripe Webhook Verification<br/>Database: PostgreSQL (payments_db)"]
        LogisticsSvc["logistics (:3008)<br/>- Shipment Orchestration<br/>- Carrier & Tracking Code Gen<br/>Database: PostgreSQL (logistics_db)"]
    end

    subgraph Operations ["Operations & Data Intelligence"]
        NotifySvc["notifications (:3009)<br/>- Durable Outbox Delivery<br/>- Push/Email/SMS Channels & DLQ<br/>Database: PostgreSQL (notifications_db)"]
        AnalyticsSvc["analytics (:3007)<br/>- Dynamic Query Engine<br/>- TimescaleDB Hypertables<br/>Database: TimescaleDB (analytics_db)"]
    end

    Nginx -->|"/api/v1/auth, /users"| UserSvc
    Nginx -->|"/v1/tenants"| TenantSvc
    Nginx -->|"/suppliers"| SupplierSvc
    Nginx -->|"/products"| CatalogSvc
    Nginx -->|"/api/v1/orders"| OrderSvc
    Nginx -->|"/inventory"| InventorySvc
    Nginx -->|"/payments"| PaymentSvc
    Nginx -->|"/shipments"| LogisticsSvc
    Nginx -->|"/notifications"| NotifySvc
    Nginx -->|"/analytics"| AnalyticsSvc`} />
        </section>

        <section id="infrastructure-sre" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Infrastructure & SRE</h2>
          <p className="leading-7 text-muted-foreground mb-6">
            The operational backbone is designed for 99.999% uptime with P99 latency under 50ms globally.
          </p>

          <h3 id="multi-cloud-karmada" className="text-xl font-semibold mb-4">Multi-Cloud Kubernetes Federation (Karmada)</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Eliminates cloud-vendor lock-in by federating clusters across AWS, GCP, and Azure. Handles cluster failure domains and seamlessly redistributes stateful/stateless workloads without human intervention.
          </p>
          <DocsCodeBlock language="typescript" code={`// TypeScript SDK
const result = await client.infrastructure.federateWorkload({ 
  clouds: ["aws", "gcp"],
  workloadId: "api-gateway"
});`} />

          <h3 id="spot-arbitrage" className="text-xl font-semibold mt-8 mb-4">Spot Instance AI Arbitrage for Compute</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Reduces cloud compute costs by 80% through ML-driven spot instance purchasing. Predicts spot reclamation events 2 minutes before they happen and preemptively drains nodes using Linfa/ndarray in Rust.
          </p>
          <DocsCodeBlock language="json" code={`// POST /api/v1/compute/spot-arbitrage
{
  "max_bid_price": 0.05,
  "instance_family": "c6g"
}`} />

          <h3 id="crdt-sync" className="text-xl font-semibold mt-8 mb-4">Planet-Scale CRDT Distributed Database Layer</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            Addresses cross-region write latency and network partitions. Uses Conflict-Free Replicated Data Types (via Automerge in Rust) to ensure 100% write availability even during transatlantic link failures.
          </p>
          <DocsCodeBlock language="bash" code={`POST /api/v1/db/crdt-sync`} />
        </section>

        <section id="ai-automation" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">AI & Automation</h2>
          <ul className="space-y-4 text-muted-foreground list-disc list-inside">
            <li><strong>Intelligent Semantic Search:</strong> pgvector + ONNX embeddings</li>
            <li><strong>Dynamic Pricing Engine:</strong> Reinforcement Learning via ONNX</li>
            <li><strong>Autonomous Procurement Agents:</strong> Actix Actor Framework</li>
            <li><strong>Document AI:</strong> Invoice & PO Parsing via Vision Transformers</li>
            <li><strong>Computer Vision Defect Detection:</strong> For inbound warehouse goods</li>
          </ul>
        </section>

        <section id="fintech-billing" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">FinTech & Billing</h2>
          <ul className="space-y-4 text-muted-foreground list-disc list-inside">
            <li><strong>Immutable Double-Entry Ledger Core:</strong> CQRS/ES pattern</li>
            <li><strong>High-Frequency Metered Billing:</strong> TimescaleDB hypertables</li>
            <li><strong>Multi-Currency Support:</strong> Real-Time FX Rates</li>
            <li><strong>Multi-Party Revenue Split Engine:</strong> Escrow Hold/Release and KYC</li>
            <li><strong>Automated VAT/GST Tax Engine:</strong> Per-jurisdiction compliance</li>
          </ul>
        </section>

      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-[100px] pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
