"use client"

import React, { useState } from "react"
import { TableOfContents } from "@/components/table-of-contents"
import { DocsCodeBlock } from "@/components/docs-code-block"
import { 
  Search, 
  Workflow, 
  Package, 
  CreditCard, 
  Layers, 
  Truck, 
  Building2, 
  Users, 
  Cpu, 
  TrendingUp, 
  Database, 
  Server, 
  ShieldCheck, 
  CheckCircle2,
  Sparkles,
  ChevronDown,
  Filter
} from "lucide-react"
import { cn } from "@/lib/utils"

interface EventItem {
  name: string
  description: string
  payloadSnippet?: string
  criticality?: "Standard" | "Critical" | "Audit"
}

interface EventDomain {
  id: string
  title: string
  icon: React.ComponentType<{ className?: string }>
  badge: string
  events: EventItem[]
}

const EVENT_DOMAINS: EventDomain[] = [
  {
    id: "commerce-sagas",
    title: "B2B Commerce & Distributed Sagas",
    icon: Workflow,
    badge: "Port 3005",
    events: [
      {
        name: "order.created",
        description: "Fired when a buyer or procurement system submits an order and initializes checkout state.",
        payloadSnippet: `{\n  "order_id": "c1f7a4b2-0001-4000-8000-000000000001",\n  "account_id": "a902b3c1-0002-4000-8000-000000000002",\n  "total_amount": 145000,\n  "currency": "USD",\n  "items_count": 8\n}`,
        criticality: "Standard"
      },
      {
        name: "order.saga.started",
        description: "Fired when the 2-Phase Commit distributed checkout saga begins across Inventory, Payments, and Logistics.",
        criticality: "Critical"
      },
      {
        name: "order.saga.step_completed",
        description: "Fired when an individual microservice participant commits its local transaction (e.g. stock reservation).",
        criticality: "Standard"
      },
      {
        name: "order.saga.failed",
        description: "Fired when any participant in the checkout saga fails (e.g. payment decline, unfulfillable stock hold).",
        criticality: "Critical"
      },
      {
        name: "order.saga.compensated",
        description: "Fired when automated compensating rollback transactions successfully restore consistent invariants across all services.",
        criticality: "Critical"
      },
      {
        name: "order.confirmed",
        description: "Fired when all saga steps achieve two-phase consensus and the order transitions to confirmed state.",
        criticality: "Standard"
      },
      {
        name: "order.cancelled",
        description: "Fired when an order is cancelled by the customer, account manager, or automated risk sweepers.",
        criticality: "Standard"
      },
      {
        name: "order.fulfilled",
        description: "Fired when all line items have been picked, packed, and handed over to logistics carriers.",
        criticality: "Standard"
      },
      {
        name: "order.split_shipment",
        description: "Fired when line items in a cross-seller marketplace cart are split into independent fulfillment consignments.",
        criticality: "Standard"
      },
      {
        name: "b2b.po.submitted",
        description: "Fired when an enterprise customer issues a Purchase Order requiring internal hierarchy approval.",
        criticality: "Standard"
      },
      {
        name: "b2b.po.tier_approved",
        description: "Fired when a designated corporate manager or CFO signs off on an approval tier threshold.",
        criticality: "Standard"
      },
      {
        name: "b2b.po.rejected",
        description: "Fired when an internal approval authority rejects a submitted purchase order.",
        criticality: "Standard"
      },
      {
        name: "b2b.rfq.created",
        description: "Fired when a buyer creates a Request for Quote (RFQ) specifying volume tier requirements.",
        criticality: "Standard"
      },
      {
        name: "b2b.rfq.quote_received",
        description: "Fired when a supplier submits customized discount pricing and terms for an open RFQ.",
        criticality: "Standard"
      },
      {
        name: "b2b.blanket_order.calloff_created",
        description: "Fired when a scheduled drawdown or call-off release is executed against a long-term blanket purchase agreement.",
        criticality: "Standard"
      }
    ]
  },
  {
    id: "inventory-ledgers",
    title: "Inventory & Double-Entry Stock Ledgers",
    icon: Package,
    badge: "Port 3006",
    events: [
      {
        name: "inventory.reserved",
        description: "Fired when stock is temporarily allocated to an in-flight checkout with an active 15-minute TTL hold.",
        criticality: "Standard"
      },
      {
        name: "inventory.reservation_released",
        description: "Fired when an expired or aborted checkout returns reserved units back to available unallocated stock.",
        criticality: "Standard"
      },
      {
        name: "inventory.reservation_expired",
        description: "Fired by background TTL sweepers when hold timer elapses without completed payment confirmation.",
        criticality: "Standard"
      },
      {
        name: "inventory.low_stock",
        description: "Fired when available stock drops at or below a tenant's reorder point, triggering replenishment alerts.",
        criticality: "Critical"
      },
      {
        name: "inventory.out_of_stock",
        description: "Fired when available stock reaches zero, triggering catalog unpublish or backorder policies.",
        criticality: "Critical"
      },
      {
        name: "inventory.restocked",
        description: "Fired when goods receipts, purchase order arrivals, or supplier replenishments credit the double-entry inventory ledger.",
        criticality: "Standard"
      },
      {
        name: "inventory.reconciled",
        description: "Fired upon completion of warehouse cycle counts, logging adjustment variances into TimescaleDB.",
        criticality: "Audit"
      },
      {
        name: "inventory.lot_expired",
        description: "Fired when a tracked manufacturing batch/lot approaches or crosses its shelf-life expiration threshold.",
        criticality: "Critical"
      },
      {
        name: "inventory.quarantined",
        description: "Fired when quality assurance locks an SKU batch due to transit damage, recalls, or inspection holds.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "payments-escrow",
    title: "FinTech, Escrow & Payment Ledgers",
    icon: CreditCard,
    badge: "Port 3010",
    events: [
      {
        name: "payment.intent.created",
        description: "Fired when a payment intent is initialized with Stripe, SEPA, ACH, or escrow balance holds.",
        criticality: "Standard"
      },
      {
        name: "payment.succeeded",
        description: "Fired upon successful transaction capture and credit to the tenant's double-entry accounting ledger.",
        criticality: "Critical"
      },
      {
        name: "payment.failed",
        description: "Fired when transaction authorization is declined due to NSF, fraud rules, or processor errors.",
        criticality: "Critical"
      },
      {
        name: "payment.cancelled",
        description: "Fired when an uncaptured pre-authorization or payment intent is voided by system or user.",
        criticality: "Standard"
      },
      {
        name: "payment.refunded",
        description: "Fired when partial or full monetary refunds are processed back to the original funding source.",
        criticality: "Critical"
      },
      {
        name: "payment.disputed",
        description: "Fired when an issuing bank registers a formal chargeback or inquiry against a charge.",
        criticality: "Critical"
      },
      {
        name: "payment.escrow_held",
        description: "Fired when funds are locked into marketplace escrow pending buyer delivery inspection.",
        criticality: "Standard"
      },
      {
        name: "payment.escrow_released",
        description: "Fired when buyer signs off on milestone receipt or statutory inspection window elapses.",
        criticality: "Critical"
      },
      {
        name: "payment.payout_scheduled",
        description: "Fired when automated batch disbursement runs calculate vendor net revenue splits.",
        criticality: "Standard"
      },
      {
        name: "payment.payout_paid",
        description: "Fired upon successful external bank wire transfer (Stripe Connect / SEPA transfer) to a vendor account.",
        criticality: "Critical"
      },
      {
        name: "payment.tax_calculated",
        description: "Fired when jurisdiction tax calculations apply VAT/sales tax or validate wholesale resale exemption certificates.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "product-catalog",
    title: "Product Catalog & Matrix Trees",
    icon: Layers,
    badge: "Port 3003",
    events: [
      {
        name: "product.created",
        description: "Fired when a new base product or master catalog entry is created.",
        criticality: "Standard"
      },
      {
        name: "product.updated",
        description: "Fired when titles, descriptions, categories, or custom metadata JSONB fields are modified.",
        criticality: "Standard"
      },
      {
        name: "product.deleted",
        description: "Fired when a product entity is soft-deleted or permanently archived.",
        criticality: "Standard"
      },
      {
        name: "product.variant_matrix_created",
        description: "Fired when multi-dimensional variant combinations (size, finish, voltage) generate SKU sub-trees.",
        criticality: "Standard"
      },
      {
        name: "product.price_updated",
        description: "Fired when wholesale base cost, MSRP, or volume price break bands are recalculated.",
        criticality: "Standard"
      },
      {
        name: "product.assets_optimized",
        description: "Fired when Cloudinary finishes multi-res image processing or 3D AR GLTF asset optimization.",
        criticality: "Standard"
      }
    ]
  },
  {
    id: "logistics-fulfillment",
    title: "Logistics, Carriers & Tracking",
    icon: Truck,
    badge: "Port 3008",
    events: [
      {
        name: "shipment.created",
        description: "Fired when fulfillment routes an order to a warehouse hub and generates shipping manifests.",
        criticality: "Standard"
      },
      {
        name: "shipment.label_printed",
        description: "Fired when carrier rate-shopping selects the optimal carrier (FedEx/UPS/DHL) and prints barcode labels.",
        criticality: "Standard"
      },
      {
        name: "shipment.in_transit",
        description: "Fired upon carrier acceptance scan indicating the package has departed the dispatch facility.",
        criticality: "Standard"
      },
      {
        name: "shipment.out_for_delivery",
        description: "Fired when the local courier vehicle departs the regional sorting depot for final delivery.",
        criticality: "Standard"
      },
      {
        name: "shipment.delivered",
        description: "Fired upon verified electronic proof of delivery (ePOD) or recipient signature capture.",
        criticality: "Critical"
      },
      {
        name: "shipment.failed_delivery",
        description: "Fired when a delivery exception occurs (gate locked, business closed, incorrect address).",
        criticality: "Critical"
      },
      {
        name: "shipment.returned",
        description: "Fired when an undeliverable package or customer RMA return is checked into the return processing dock.",
        criticality: "Standard"
      },
      {
        name: "shipment.customs_hold",
        description: "Fired when cross-border shipments encounter tariff or export clearance inspection holds.",
        criticality: "Critical"
      }
    ]
  },
  {
    id: "supplier-management",
    title: "Supplier Onboarding & KYB Compliance",
    icon: Building2,
    badge: "Port 3011",
    events: [
      {
        name: "supplier.created",
        description: "Fired when a prospective vendor or dropshipper registers an account in the marketplace.",
        criticality: "Standard"
      },
      {
        name: "supplier.kyc_submitted",
        description: "Fired when corporate verification documents, tax forms, or beneficial ownership proofs are uploaded.",
        criticality: "Audit"
      },
      {
        name: "supplier.kyc_approved",
        description: "Fired when compliance officers or automated AML algorithms approve the vendor's KYB credentials.",
        criticality: "Audit"
      },
      {
        name: "supplier.kyc_rejected",
        description: "Fired when KYC/AML verification checks fail due to sanction matches or invalid registration data.",
        criticality: "Critical"
      },
      {
        name: "supplier.payout_account_linked",
        description: "Fired when vendor successfully completes Stripe Connect / ACH bank account routing linkage.",
        criticality: "Standard"
      },
      {
        name: "supplier.suspended",
        description: "Fired when vendor account privileges are locked due to SLA infractions, high return rates, or chargebacks.",
        criticality: "Critical"
      },
      {
        name: "supplier.contract_signed",
        description: "Fired when digital Master Service Agreements (MSAs) or SLA terms are formally executed.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "crm-net-terms",
    title: "CRM, Accounts & B2B Net Terms",
    icon: Users,
    badge: "Port 3004",
    events: [
      {
        name: "crm.account.onboarded",
        description: "Fired when an enterprise corporate buyer account completes commercial credit evaluation.",
        criticality: "Standard"
      },
      {
        name: "crm.net_terms.adjusted",
        description: "Fired when finance updates an account's trade credit ceiling (e.g. Net 30/60/90 limit adjustment).",
        criticality: "Audit"
      },
      {
        name: "crm.credit_line.exceeded",
        description: "Fired when an invoice-on-account attempt exceeds the approved credit ceiling, triggering risk hold.",
        criticality: "Critical"
      },
      {
        name: "crm.wallet.credited",
        description: "Fired when rebates, goodwill compensation, or prepaid balances are credited to a buyer's digital wallet.",
        criticality: "Standard"
      },
      {
        name: "crm.churn.alert_raised",
        description: "Fired when predictive algorithms detect sudden drop-offs in order cadence, signaling churn risk.",
        criticality: "Critical"
      }
    ]
  },
  {
    id: "tenant-identity",
    title: "Tenant Management & Identity",
    icon: ShieldCheck,
    badge: "Port 3002",
    events: [
      {
        name: "tenant.created",
        description: "Fired when a new SaaS organization signs up for the CaaS platform.",
        criticality: "Standard"
      },
      {
        name: "tenant.provisioned",
        description: "Fired when database schemas, TimescaleDB partitions, and Redis keyspaces are initialized.",
        criticality: "Standard"
      },
      {
        name: "tenant.plan_upgraded",
        description: "Fired when an organization upgrades their service tier (Free → Growth → Enterprise).",
        criticality: "Standard"
      },
      {
        name: "tenant.quota_exceeded",
        description: "Fired when request volume, database storage, or concurrent worker limits breach tier quotas.",
        criticality: "Critical"
      },
      {
        name: "tenant.suspended",
        description: "Fired when account suspension takes effect for payment default or terms violations.",
        criticality: "Critical"
      },
      {
        name: "user.created",
        description: "Fired when a new user account is successfully provisioned.",
        criticality: "Standard"
      },
      {
        name: "user.role_changed",
        description: "Fired when user RBAC permissions are updated (Admin, TenantAdmin, User).",
        criticality: "Audit"
      },
      {
        name: "user.mfa_enabled",
        description: "Fired when a user successfully registers TOTP or FIDO2 multi-factor authentication.",
        criticality: "Audit"
      },
      {
        name: "user.session_revoked",
        description: "Fired when security forces token invalidation across the Redis distributed token blocklist.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "ai-pricing",
    title: "AI, ONNX Pricing & Machine Learning",
    icon: Cpu,
    badge: "Port 3007",
    events: [
      {
        name: "ai.pricing.recalculated",
        description: "Fired when ONNX dynamic pricing models update real-time catalog prices based on competitor feeds and demand elasticity.",
        criticality: "Standard"
      },
      {
        name: "ai.pricing.margin_floor_hit",
        description: "Fired when dynamic discount calculation reaches the tenant's contractual minimum margin floor.",
        criticality: "Critical"
      },
      {
        name: "ai.fraud.anomaly_detected",
        description: "Fired when ML feature scoring detects velocity surges, sanctioned geo-IPs, or anomalous cards.",
        criticality: "Critical"
      },
      {
        name: "ai.lead_score.updated",
        description: "Fired when XGBoost propensity models update account conversion scores based on touchpoint telemetry.",
        criticality: "Standard"
      },
      {
        name: "ai.ticket_triage.classified",
        description: "Fired when NLP support triage classifies incoming support tickets into urgency and skill queues.",
        criticality: "Standard"
      },
      {
        name: "ai.procurement.order_suggested",
        description: "Fired when autonomous procurement agents detect depletion velocity and generate replenishment purchase orders.",
        criticality: "Standard"
      }
    ]
  },
  {
    id: "growth-marketing",
    title: "Growth, Promotions & Attribution",
    icon: TrendingUp,
    badge: "Port 3007",
    events: [
      {
        name: "growth.campaign_launched",
        description: "Fired when an automated marketing or promotional campaign starts broadcasting.",
        criticality: "Standard"
      },
      {
        name: "growth.cart_pricing_evaluated",
        description: "Fired when tiered volume discount rules, promo codes, or loyalty incentives apply to an active cart.",
        criticality: "Standard"
      },
      {
        name: "growth.abm_intent.threshold_hit",
        description: "Fired when targeted account intent telemetry reaches high-priority sales engagement status.",
        criticality: "Critical"
      },
      {
        name: "growth.attribution_touchpoint_logged",
        description: "Fired when multi-touch attribution captures an ad click, email link, or affiliate referral.",
        criticality: "Standard"
      }
    ]
  },
  {
    id: "data-engineering",
    title: "Data Engineering, CDC & Analytics",
    icon: Database,
    badge: "Port 3007",
    events: [
      {
        name: "cdc.postgres.debezium_synced",
        description: "Fired when Debezium captures WAL change data events and fans out to RabbitMQ/Kafka streaming queues.",
        criticality: "Standard"
      },
      {
        name: "cdc.clickhouse.table_compacted",
        description: "Fired when high-throughput OLAP ClickHouse background compaction merges are completed.",
        criticality: "Standard"
      },
      {
        name: "cdc.schema_drift.detected",
        description: "Fired when custom JSONB metadata payloads introduce unexpected field schemas.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "infrastructure-sre",
    title: "Infrastructure, SRE & Resilience",
    icon: Server,
    badge: "Port 8080",
    events: [
      {
        name: "infra.failover.triggered",
        description: "Fired when active-active health checks detect primary region impairment and failover traffic.",
        criticality: "Critical"
      },
      {
        name: "infra.circuit_breaker.opened",
        description: "Fired when downstream third-party API error rates breach error budget thresholds.",
        criticality: "Critical"
      },
      {
        name: "infra.rate_limit.threshold_exceeded",
        description: "Fired when an IP or tenant breaches sliding-window rate limiters at the API Gateway.",
        criticality: "Critical"
      },
      {
        name: "infra.ebpf.egress_blocked",
        description: "Fired when Linux kernel eBPF probes block unauthorized network socket communication.",
        criticality: "Audit"
      },
      {
        name: "infra.chaos_experiment.started",
        description: "Fired when automated resilience testing injects synthetic latency or partition faults.",
        criticality: "Audit"
      }
    ]
  },
  {
    id: "security-compliance",
    title: "Security, Governance & Audit Logging",
    icon: ShieldCheck,
    badge: "Port 3004",
    events: [
      {
        name: "security.key_rotated",
        description: "Fired when tenant API secret keys (sk_live_...) or KMS master encryption keys are rotated.",
        criticality: "Audit"
      },
      {
        name: "security.audit_log.merkle_anchored",
        description: "Fired when an audit block is sealed into an immutable Merkle tree cryptographic ledger.",
        criticality: "Audit"
      },
      {
        name: "security.gdpr.erasure_completed",
        description: "Fired when distributed Right-to-be-Forgotten sagas finish anonymizing customer PII data.",
        criticality: "Audit"
      },
      {
        name: "security.token_leak.detected",
        description: "Fired when security scanners detect exposed API keys in public code repositories.",
        criticality: "Critical"
      },
      {
        name: "security.ip_allowlist.blocked",
        description: "Fired when an API request is rejected for originating from an unauthorized IP subnet.",
        criticality: "Critical"
      }
    ]
  }
]

export default function WebhookEventsDocs() {
  const [searchQuery, setSearchQuery] = useState("")
  const [selectedDomain, setSelectedDomain] = useState<string>("all")

  // Generate Table of Contents
  const tocItems = EVENT_DOMAINS.map((domain) => ({
    id: domain.id,
    title: domain.title,
    level: 2,
  }))

  // Filter domains and events based on search query and domain filter
  const filteredDomains = EVENT_DOMAINS.map((domain) => {
    if (selectedDomain !== "all" && domain.id !== selectedDomain) {
      return null
    }

    const matchingEvents = domain.events.filter((evt) => {
      if (!searchQuery.trim()) return true
      const q = searchQuery.toLowerCase()
      return (
        evt.name.toLowerCase().includes(q) ||
        evt.description.toLowerCase().includes(q) ||
        domain.title.toLowerCase().includes(q)
      )
    })

    if (matchingEvents.length === 0) return null

    return {
      ...domain,
      events: matchingEvents,
    }
  }).filter(Boolean) as EventDomain[]

  const totalEventCount = EVENT_DOMAINS.reduce((acc, d) => acc + d.events.length, 0)

  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-4 sm:px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        
        {/* Header */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/20">
              Event Streaming
            </span>
            <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
              Transactional Outbox
            </span>
            <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
              {totalEventCount} Registered Events
            </span>
          </div>

          <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-3 text-foreground">
            Complete Event Catalog &amp; Webhooks
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Real-time domain events emitted by the CaaS microservice architecture. All events are delivered via durable Redis Streams, guaranteed by the Transactional Outbox pattern, and signed with HMAC-SHA256 headers.
          </p>
        </div>

        {/* Search & Domain Filter Toolbar */}
        <div className="mb-8 space-y-4">
          <div className="relative">
            <Search className="absolute left-3.5 top-3 h-4 w-4 text-zinc-400" />
            <input
              type="text"
              placeholder="Search 70+ events (e.g. order.saga, inventory.low_stock, payment.escrow)..."
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              className="w-full rounded-xl border border-zinc-800 bg-[#12151a] pl-10 pr-4 py-2.5 text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none focus:border-blue-500 focus:ring-1 focus:ring-blue-500 transition-all"
            />
          </div>

          {/* Filter Pills */}
          <div className="flex items-center gap-1.5 overflow-x-auto pb-2 scrollbar-thin">
            <button
              onClick={() => setSelectedDomain("all")}
              className={cn(
                "px-3 py-1 rounded-full text-xs font-medium shrink-0 transition-colors",
                selectedDomain === "all"
                  ? "bg-blue-600 text-white font-semibold"
                  : "bg-zinc-900 border border-zinc-800 text-zinc-400 hover:text-zinc-200"
              )}
            >
              All Domains ({totalEventCount})
            </button>
            {EVENT_DOMAINS.map((d) => (
              <button
                key={d.id}
                onClick={() => setSelectedDomain(d.id)}
                className={cn(
                  "px-3 py-1 rounded-full text-xs font-medium shrink-0 transition-colors",
                  selectedDomain === d.id
                    ? "bg-blue-600 text-white font-semibold"
                    : "bg-zinc-900 border border-zinc-800 text-zinc-400 hover:text-zinc-200"
                )}
              >
                {d.title.split(" & ")[0]} ({d.events.length})
              </button>
            ))}
          </div>
        </div>

        {/* Standard Webhook Envelope Schema Card */}
        <div className="mb-10 p-5 rounded-2xl border border-zinc-800 bg-[#101317] shadow-xl">
          <div className="flex items-center justify-between mb-3">
            <div className="flex items-center gap-2 text-xs font-bold uppercase tracking-wider text-zinc-300">
              <Sparkles className="h-4 w-4 text-blue-400" />
              <span>Standard Webhook Payload Envelope</span>
            </div>
            <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-zinc-800 border border-zinc-700 text-zinc-400">
              HMAC-SHA256 Signed
            </span>
          </div>
          <p className="text-xs text-muted-foreground mb-4 leading-relaxed">
            Every webhook POST request delivered to your registered endpoints adheres to this strict JSON schema. Use the <code>x-caas-signature</code> header to verify payload authenticity.
          </p>
          <DocsCodeBlock
            language="json"
            filename="Standard Event Envelope"
            code={`{
  "event_id": "evt_9f8b2c1a4e5d6f78",
  "event_type": "order.saga.step_completed",
  "tenant_id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
  "timestamp": 1795679500,
  "attempt": 1,
  "data": {
    "order_id": "c1f7a4b2-0001-4000-8000-000000000001",
    "step": "inventory_reservation",
    "status": "committed",
    "ttl_expires_at": 1795680400
  }
}`}
          />
        </div>

        {/* Domain Sections */}
        {filteredDomains.length === 0 ? (
          <div className="py-16 text-center text-zinc-500 text-sm rounded-xl border border-dashed border-zinc-800">
            No events found matching &quot;{searchQuery}&quot;
          </div>
        ) : (
          <div className="space-y-12">
            {filteredDomains.map((domain) => {
              const IconComp = domain.icon
              return (
                <section key={domain.id} id={domain.id} className="scroll-mt-24">
                  <div className="flex items-center justify-between border-b border-zinc-800 pb-3 mb-4">
                    <div className="flex items-center gap-2.5">
                      <div className="p-1.5 rounded-lg bg-zinc-900 border border-zinc-800 text-blue-400">
                        <IconComp className="h-4 w-4" />
                      </div>
                      <h2 className="text-lg sm:text-xl font-bold tracking-tight text-foreground">
                        {domain.title}
                      </h2>
                    </div>
                    <span className="text-[10px] font-mono px-2 py-0.5 rounded bg-muted text-muted-foreground">
                      {domain.badge} • {domain.events.length} events
                    </span>
                  </div>

                  <div className="overflow-x-auto rounded-xl border border-zinc-800 bg-[#12151a]/60 shadow-lg">
                    <table className="w-full text-left text-sm border-collapse">
                      <thead className="bg-[#101317] border-b border-zinc-800 text-[11px] font-semibold text-zinc-400 uppercase tracking-wider">
                        <tr>
                          <th className="px-4 py-3 w-[36%]">Event Name</th>
                          <th className="px-4 py-3">Description &amp; Behavior</th>
                          <th className="px-4 py-3 w-[15%] text-right">Classification</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-zinc-800/80 font-sans">
                        {domain.events.map((evt) => (
                          <tr key={evt.name} className="hover:bg-zinc-800/30 transition-colors">
                            <td className="px-4 py-3 align-top">
                              <span className="font-mono text-xs font-semibold text-blue-400 block break-all">
                                {evt.name}
                              </span>
                            </td>
                            <td className="px-4 py-3 align-top text-xs text-zinc-300 leading-relaxed">
                              {evt.description}
                              {evt.payloadSnippet && (
                                <details className="mt-2 text-[11px]">
                                  <summary className="cursor-pointer text-zinc-500 hover:text-zinc-300 font-mono select-none">
                                    View sample payload
                                  </summary>
                                  <div className="mt-1.5">
                                    <DocsCodeBlock
                                      language="json"
                                      filename="Payload Preview"
                                      collapsible={false}
                                      code={evt.payloadSnippet}
                                    />
                                  </div>
                                </details>
                              )}
                            </td>
                            <td className="px-4 py-3 align-top text-right">
                              <span className={cn(
                                "inline-block text-[10px] font-mono px-2 py-0.5 rounded-full font-medium border",
                                evt.criticality === "Critical" 
                                  ? "bg-rose-950/60 text-rose-400 border-rose-800/60"
                                  : evt.criticality === "Audit"
                                  ? "bg-amber-950/60 text-amber-400 border-amber-800/60"
                                  : "bg-zinc-800/80 text-zinc-400 border-zinc-700/60"
                              )}>
                                {evt.criticality || "Standard"}
                              </span>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </section>
              )
            })}
          </div>
        )}

      </div>

      {/* Table of Contents */}
      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-20 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
