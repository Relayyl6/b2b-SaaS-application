import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { GitBranch, Shield, RefreshCw, CheckCircle2, ArrowRight, Layers, Workflow, Sparkles } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "saga-architecture", title: "Distributed Saga State Machine Diagram", level: 2 },
  { id: "checkout-sagas", title: "Distributed Checkout Sagas", level: 2 },
  { id: "po-approvals", title: "Multi-Tier PO Approvals & Escalation Nudges", level: 2 },
  { id: "rfq-negotiation", title: "RFQ Negotiations & Quote Conversion", level: 2 },
  { id: "blanket-orders", title: "Blanket Orders & Scheduled Releases", level: 2 },
  { id: "split-invoicing", title: "Split Invoicing & Cost Center Billing", level: 2 },
  { id: "order-traceability", title: "End-to-End Order Telemetry & Trace", level: 2 },
]

export default function CommerceApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Lead */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-blue-500/10 text-blue-400 border border-blue-500/20 flex items-center gap-1.5">
              <Workflow className="h-3 w-3" />
              <span>Core Commerce Domain</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            B2B Commerce Workflows API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Distributed Saga checkout orchestration, multi-tier purchase order approvals, dynamic RFQ negotiations, 
            blanket purchase order drawdowns, split invoicing, and real-time distributed order telemetry.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enterprise B2B purchases cross organizational boundaries, credit facilities, and multiple microservices. 
            Because these operations cannot rely on blocking database transactions, the CaaS platform orchestrates every purchase through 
            the <strong>Distributed Saga Pattern</strong> with forward actions and backward compensating transactions.
          </p>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-6">
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-blue-400 font-bold text-lg mb-1">0% Commingling</div>
              <div className="text-xs text-muted-foreground">PostgreSQL Row-Level Security isolates all tenant cart and ledger data</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-purple-400 font-bold text-lg mb-1">Sub-10ms 2PC</div>
              <div className="text-xs text-muted-foreground">Redis Streams log events with automated Lua-scripted compensations</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-emerald-400 font-bold text-lg mb-1">Deterministic</div>
              <div className="text-xs text-muted-foreground">Idempotent request keys prevent double-charging and duplicate releases</div>
            </div>
          </div>
        </section>

        {/* Expo-Style Diagram: Distributed Saga State Machine (Matching Expo Screenshot 7) */}
        <section id="saga-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Distributed Saga State Machine Diagram
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            The sequence below illustrates the asynchronous state progression across the three core transactional services:
          </p>

          {/* Handcrafted Visual Sequence Diagram matching Expo Docs Screenshot 7 */}
          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              {/* Participant Column Headers */}
              <div className="grid grid-cols-3 gap-4 mb-6 pb-4 border-b border-zinc-800/80 text-center text-xs font-mono">
                <div className="p-2.5 rounded-lg border border-blue-500/30 bg-blue-950/20 text-blue-300 font-bold">
                  Client / Gateway
                </div>
                <div className="p-2.5 rounded-lg border border-purple-500/30 bg-purple-950/20 text-purple-300 font-bold">
                  Order &amp; Saga Orchestrator
                </div>
                <div className="p-2.5 rounded-lg border border-emerald-500/30 bg-emerald-950/20 text-emerald-300 font-bold">
                  Payments &amp; Inventory
                </div>
              </div>

              {/* Sequence Steps */}
              <div className="space-y-4 font-mono text-[11px]">
                
                {/* Step 1 */}
                <div className="flex items-center gap-3">
                  <span className="w-24 shrink-0 text-zinc-500 font-semibold">1. POST /sagas</span>
                  <div className="flex-1 flex items-center">
                    <span className="w-1/3 text-right pr-2 text-zinc-300">initiateCheckoutSaga</span>
                    <div className="h-0.5 flex-1 bg-gradient-to-r from-blue-500 to-purple-500 relative">
                      <span className="absolute right-0 -top-1 border-solid border-l-blue-400 border-l-8 border-y-transparent border-y-4 border-r-0" />
                    </div>
                    <span className="w-1/3 pl-2 text-purple-300">Generate saga_id</span>
                  </div>
                </div>

                {/* Step 2 */}
                <div className="flex items-center gap-3">
                  <span className="w-24 shrink-0 text-zinc-500 font-semibold">2. Stock Lock</span>
                  <div className="flex-1 flex items-center">
                    <span className="w-1/3" />
                    <span className="w-1/3 text-right pr-2 text-purple-300">Redis HINCRBY</span>
                    <div className="h-0.5 flex-1 bg-gradient-to-r from-purple-500 to-emerald-500 relative">
                      <span className="absolute right-0 -top-1 border-solid border-l-emerald-400 border-l-8 border-y-transparent border-y-4 border-r-0" />
                    </div>
                    <span className="w-1/3 pl-2 text-emerald-300">Lock SKU Qty</span>
                  </div>
                </div>

                {/* Step 3 */}
                <div className="flex items-center gap-3">
                  <span className="w-24 shrink-0 text-zinc-500 font-semibold">3. Escrow / Net</span>
                  <div className="flex-1 flex items-center">
                    <span className="w-1/3" />
                    <span className="w-1/3 text-right pr-2 text-purple-300">Check Credit Limit</span>
                    <div className="h-0.5 flex-1 bg-gradient-to-r from-purple-500 to-emerald-500 relative">
                      <span className="absolute right-0 -top-1 border-solid border-l-emerald-400 border-l-8 border-y-transparent border-y-4 border-r-0" />
                    </div>
                    <span className="w-1/3 pl-2 text-emerald-300">Authorize Net Terms</span>
                  </div>
                </div>

                {/* Step 4 */}
                <div className="flex items-center gap-3">
                  <span className="w-24 shrink-0 text-emerald-400 font-bold">4. Final 200 OK</span>
                  <div className="flex-1 flex items-center">
                    <span className="w-1/3 text-left pl-2 text-emerald-400 font-bold">&larr; Return order_id</span>
                    <div className="h-0.5 flex-1 bg-gradient-to-l from-purple-500 to-blue-500 relative">
                      <span className="absolute left-0 -top-1 border-solid border-r-blue-400 border-r-8 border-y-transparent border-y-4 border-l-0" />
                    </div>
                    <span className="w-1/3" />
                  </div>
                </div>

              </div>
            </div>
            <div className="mt-4 pt-3 border-t border-zinc-800/80 text-[11px] text-zinc-500">
              * On payment rejection or timeout, orchestrator fires compensating events: <code>inventory.unreserve</code> and <code>order.canceled</code> automatically.
            </div>
          </div>
        </section>

        {/* 1. Distributed Checkout Sagas */}
        <section id="checkout-sagas" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Distributed Checkout Sagas
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Initiate a distributed transaction coordinating stock reservation in <code>inventory-service</code>, 
            credit underwriting in <code>payments</code>, and order row creation in <code>order-service</code>.
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// Initiate Distributed Checkout Saga
const saga = await fabric.commerce.initiateCheckoutSaga({
  buyer_account_id: 'acc_nordic_machinery_ab',
  items: [
    { sku: 'BEARING-CR-45', quantity: 1000, unit_price: 42.50 },
    { sku: 'SEAL-VITON-12', quantity: 2500, unit_price: 3.80 }
  ],
  payment_method: 'net_terms',
  credit_terms_days: 60,
  shipping_address_id: 'addr_gothenburg_01',
  idempotency_key: 'saga_req_998124_v1'
});

console.log('Saga Orchestration ID:', saga.saga_id);
console.log('Transaction Status:', saga.status); // 'COMPLETED'`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/commerce/sagas/checkout \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Idempotency-Key: saga_req_998124_v1" \\
  -H "Content-Type: application/json" \\
  -d '{
    "buyer_account_id": "acc_nordic_machinery_ab",
    "items": [
      { "sku": "BEARING-CR-45", "quantity": 1000, "unit_price": 42.50 },
      { "sku": "SEAL-VITON-12", "quantity": 2500, "unit_price": 3.80 }
    ],
    "payment_method": "net_terms",
    "credit_terms_days": 60,
    "shipping_address_id": "addr_gothenburg_01"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "saga_id": "saga_01j982a9918",
  "order_id": "ord_nordic_881924",
  "status": "COMPLETED",
  "total_amount_cents": 5200000,
  "currency": "EUR",
  "steps_executed": [
    { "step": "RESERVE_INVENTORY", "status": "COMMITTED", "latency_ms": 4.2 },
    { "step": "AUTHORIZE_NET_TERMS", "status": "COMMITTED", "latency_ms": 8.1 },
    { "step": "PERSIST_ORDER_RECORD", "status": "COMMITTED", "latency_ms": 3.5 }
  ],
  "created_at": "2026-11-25T14:30:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. Multi-Tier PO Approvals */}
        <section id="po-approvals" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Multi-Tier PO Approvals &amp; Escalation Nudges
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Route high-value purchase orders through corporate signing limits (e.g. Manager &gt; Director &gt; CFO) 
            with automated Slack and email escalation alerts:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Send Escalation Nudge to CFO
await fabric.commerce.sendApprovalNudge({
  order_id: 'ord_nordic_881924',
  approval_tier: 'CFO',
  approver_email: 'cfo@nordicmachinery.se',
  channel: 'slack_and_email',
  urgency: 'high'
});

// Approver executes decision
const decision = await fabric.commerce.executeApproval({
  approval_id: 'appr_cfo_99182',
  decision: 'approved',
  notes: 'Approved under FY26 Q4 Industrial Plant Expansion Capex budget'
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/commerce/orders/approval-nudges \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "order_id": "ord_nordic_881924",
    "approval_tier": "CFO",
    "approver_email": "cfo@nordicmachinery.se",
    "channel": "slack_and_email",
    "urgency": "high"
  }'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "nudge_id": "ndg_01j984128",
  "order_id": "ord_nordic_881924",
  "status": "DISPATCHED",
  "delivered_channels": ["slack", "email"],
  "approver": "cfo@nordicmachinery.se",
  "expires_at": "2026-11-27T14:30:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 3. RFQ Negotiations */}
        <section id="rfq-negotiation" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              RFQ Negotiations &amp; Quote Conversion
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage custom enterprise quote requests, supplier counter-bids, and atomic conversion into binding purchase orders:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Convert Finalized Quote to Binding PO
const po = await fabric.commerce.convertRfqToOrder({
  rfq_id: 'rfq_titanium_50k',
  accepted_bid_id: 'bid_supplier_fra_01',
  deposit_percentage: 20.0
});

console.log('Purchase Order Generated:', po.purchase_order_id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/commerce/rfqs/convert \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "rfq_id": "rfq_titanium_50k",
    "accepted_bid_id": "bid_supplier_fra_01",
    "deposit_percentage": 20.0
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "purchase_order_id": "po_tit_50k_991",
  "rfq_id": "rfq_titanium_50k",
  "supplier_id": "sup_frankfurt_machining",
  "total_units": 50000,
  "locked_unit_price": 182.50,
  "deposit_required_cents": 182500000,
  "payment_terms": "net_60"
}`
              }
            ]}
          />
        </section>

        {/* 4. Blanket Orders */}
        <section id="blanket-orders" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Blanket Orders &amp; Scheduled Releases
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Underwrite annual supply volume agreements with scheduled monthly release drawdowns and real-time remaining commitment balances:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Drawdown Scheduled Delivery Release from Blanket Order
const release = await fabric.commerce.createBlanketRelease({
  blanket_order_id: 'bpo_nordic_2026',
  release_amount: 150000.00,
  destination_warehouse: 'wh_malmo_02',
  requested_dispatch_date: '2026-12-01T08:00:00Z'
});

console.log('Remaining Commitment:', release.remaining_commitment_cents);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/commerce/blanket-orders/releases \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "blanket_order_id": "bpo_nordic_2026",
    "release_amount": 150000.00,
    "destination_warehouse": "wh_malmo_02"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "release_id": "rel_01j985012",
  "blanket_order_id": "bpo_nordic_2026",
  "drawdown_amount_cents": 15000000,
  "remaining_commitment_cents": 235000000,
  "destination_warehouse": "wh_malmo_02",
  "status": "APPROVED_FOR_DISPATCH"
}`
              }
            ]}
          />
        </section>

        {/* 5. Split Invoicing */}
        <section id="split-invoicing" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-sky-500/10 text-sky-400 font-mono text-xs font-bold border border-sky-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Split Invoicing &amp; Cost Center Billing
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Split high-value orders across multiple corporate cost centers, subsidiaries, or legal entities with independent payment schedules:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Generate Split Invoices for Multi-Subsidiary PO
const split = await fabric.commerce.createSplitInvoice({
  order_id: 'ord_nordic_881924',
  splits: [
    { entity_id: 'ent_sweden_parent', pct: 70.0, term_days: 30 },
    { entity_id: 'ent_norway_subsidiary', pct: 30.0, term_days: 60 }
  ]
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/commerce/invoices/split \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "order_id": "ord_nordic_881924",
    "splits": [
      { "entity_id": "ent_sweden_parent", "pct": 70.0, "term_days": 30 },
      { "entity_id": "ent_norway_subsidiary", "pct": 30.0, "term_days": 60 }
    ]
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "invoice_group_id": "inv_grp_8819",
  "order_id": "ord_nordic_881924",
  "generated_invoices": [
    { "invoice_id": "inv_swe_01", "entity": "ent_sweden_parent", "amount_cents": 3640000, "term_days": 30 },
    { "invoice_id": "inv_nor_02", "entity": "ent_norway_subsidiary", "amount_cents": 1560000, "term_days": 60 }
  ]
}`
              }
            ]}
          />
        </section>

        {/* 6. Order Telemetry & Traceability */}
        <section id="order-traceability" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-rose-500/10 text-rose-400 font-mono text-xs font-bold border border-rose-500/30">
              6
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              End-to-End Order Telemetry &amp; Trace
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Distributed span correlation tracking an order from shopping cart checkout through warehouse picking, freight dispatch, and delivery confirmation:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Fetch Distributed Order Trace Telemetry
const trace = await fabric.commerce.getOrderTrace('ord_nordic_881924');

console.log('Trace Root Span:', trace.trace_id);
console.log('Milestone Spans:', trace.spans.length);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X GET https://api.caas-platform.com/v1/commerce/orders/ord_nordic_881924/trace \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "order_id": "ord_nordic_881924",
  "trace_id": "<TRACE_ID_HEX>",
  "spans": [
    { "service": "api-gateway", "name": "POST /v1/commerce/sagas/checkout", "duration_ms": 1.2 },
    { "service": "order-service", "name": "orchestrate_saga", "duration_ms": 15.4 },
    { "service": "inventory-management", "name": "redis_atomic_reservation", "duration_ms": 3.1 },
    { "service": "payments", "name": "verify_net_terms_ledger", "duration_ms": 6.8 },
    { "service": "logistics", "name": "generate_wms_pick_ticket", "duration_ms": 4.5 }
  ],
  "current_state": "DISPATCH_COMMITTED"
}`
              }
            ]}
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
