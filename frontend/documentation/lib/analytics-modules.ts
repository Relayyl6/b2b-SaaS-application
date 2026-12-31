// Single source of truth for breaking the 661 Analytics routes (14 catalog domains)
// into 10 modular sidebar dropdown pages + Overview + Global 661-Handler Explorer.

import { invokeAnalyticsRoute, type AnalyticsAuthConfig, type AnalyticsCatalogEntry } from "@/lib/analytics-api"
import catalogData from "@/lib/analytics-catalog.json"

const ALL_CATALOG = catalogData as AnalyticsCatalogEntry[]

export interface RouteClassification {
  total: number
  safeJsonGets: AnalyticsCatalogEntry[]
  binaryGets: AnalyticsCatalogEntry[]
  paramGets: AnalyticsCatalogEntry[]
  mutating: AnalyticsCatalogEntry[]
}

/** Partitions routes into safe JSON GETs (Promise.all-executable), binary downloads, {id} GETs, and mutating routes. */
export function getRouteClassification(domains?: string[]): RouteClassification {
  const subset =
    domains && domains.length > 0 ? ALL_CATALOG.filter((e) => domains.includes(e.domain)) : ALL_CATALOG
  const safeJsonGets: AnalyticsCatalogEntry[] = []
  const binaryGets: AnalyticsCatalogEntry[] = []
  const paramGets: AnalyticsCatalogEntry[] = []
  const mutating: AnalyticsCatalogEntry[] = []

  for (const e of subset) {
    if (e.method !== "GET") {
      mutating.push(e)
    } else if (e.path.includes("{")) {
      paramGets.push(e)
    } else if (e.path.endsWith(".parquet")) {
      binaryGets.push(e)
    } else {
      safeJsonGets.push(e)
    }
  }
  return { total: subset.length, safeJsonGets, binaryGets, paramGets, mutating }
}

export interface SweepRouteOutcome {
  key: string
  method: string
  path: string
  ok: boolean
  status: number
  latencyMs: number
  error: string | null
}

export interface SweepSummary {
  total: number
  completed: number
  ok: number
  authBlocked: number
  failed: number
  avgLatencyMs: number
  outcomes: Record<string, SweepRouteOutcome>
}

/**
 * Executes safe parameter-free JSON GET endpoints asynchronously via `Promise.all`
 * in controlled parallel waves so free-tier DB connection pools are never saturated.
 */
export async function runPromiseAllSweep(
  entries: AnalyticsCatalogEntry[],
  auth: AnalyticsAuthConfig,
  opts?: { chunkSize?: number; onProgress?: (summary: SweepSummary) => void }
): Promise<SweepSummary> {
  const chunkSize = Math.max(1, opts?.chunkSize ?? 12)
  const outcomes: Record<string, SweepRouteOutcome> = {}
  let completed = 0
  let ok = 0
  let authBlocked = 0
  let failed = 0
  let latencySum = 0

  const buildSummary = (): SweepSummary => ({
    total: entries.length,
    completed,
    ok,
    authBlocked,
    failed,
    avgLatencyMs: completed > 0 ? Math.round(latencySum / completed) : 0,
    outcomes: { ...outcomes },
  })

  for (let i = 0; i < entries.length; i += chunkSize) {
    const chunk = entries.slice(i, i + chunkSize)
    const batchResults = await Promise.all(
      chunk.map(async (entry) => {
        const res = await invokeAnalyticsRoute({
          method: entry.method,
          path: entry.path,
          auth,
        })
        const key = `${entry.method}:${entry.path}`
        return {
          key,
          method: entry.method,
          path: entry.path,
          ok: res.ok,
          status: res.status,
          latencyMs: res.latencyMs,
          error: res.error,
        } satisfies SweepRouteOutcome
      })
    )

    for (const r of batchResults) {
      outcomes[r.key] = r
      completed += 1
      latencySum += r.latencyMs
      if (r.ok) ok += 1
      else if (r.status === 401 || r.status === 403) authBlocked += 1
      else failed += 1
    }
    opts?.onProgress?.(buildSummary())
  }

  return buildSummary()
}

export interface ModuleKpiDef {
  id: string
  label: string
  path: string
  query?: Record<string, string | number>
  hint: string
}

export interface AnalyticsModuleConfig {
  slug: string
  href: string
  navTitle: string
  title: string
  description: string
  domains: string[]
  docUrl: string
  badgeCount: number
  accent: string
  crudResourceIds: string[]
  kpis: ModuleKpiDef[]
  highlights?: string[]
}

export const ANALYTICS_MODULES: AnalyticsModuleConfig[] = [
  {
    slug: "bi",
    href: "/analytics/bi",
    navTitle: "Core BI & Reports",
    title: "Core BI, Dashboards & Reports",
    description:
      "Custom BI dashboards, OLAP cubes, RFM/CLV cohorts, anomaly detection, reports, recommendations, and service health probes.",
    domains: ["analytics", "reports", "recommendations", "core"],
    docUrl: "/docs/api-analytics",
    badgeCount: 111,
    accent: "indigo",
    crudResourceIds: ["dashboards"],
    kpis: [
      { id: "dashboards", label: "Dashboards", path: "/api/v1/analytics/dashboards", hint: "analytics/dashboards" },
      { id: "cubes", label: "OLAP Cubes", path: "/api/v1/analytics/cubes", hint: "analytics/cubes" },
      { id: "reports", label: "Saved Reports", path: "/api/v1/analytics/reports", hint: "analytics/reports" },
      { id: "rfm", label: "RFM Clusters", path: "/api/v1/analytics/rfm-clusters", hint: "analytics/rfm-clusters" },
      { id: "trending", label: "Trending Recs", path: "/recommendations/trending", hint: "recommendations/trending" },
    ],
    highlights: ["Dashboards & Subscriptions", "OLAP Cubes & Views", "RFM, LTV & Retention", "Reports & Recommendations"],
  },
  {
    slug: "crm",
    href: "/analytics/crm",
    navTitle: "CRM",
    title: "B2B CRM & Account Intelligence",
    description:
      "Dedicated tenant-isolated CRM workspace covering Accounts, Hierarchies, Leads & AI Scoring, Net Terms, Wallets, Contracts, ABM, Churn, CSAT, and Sales Rep actions.",
    domains: ["crm"],
    docUrl: "/docs/api-crm",
    badgeCount: 78,
    accent: "emerald",
    crudResourceIds: ["crm_accounts", "crm_leads"],
    kpis: [
      { id: "accounts", label: "Accounts", path: "/api/v1/crm/accounts", hint: "crm/accounts" },
      { id: "leads", label: "Leads", path: "/api/v1/crm/leads", hint: "crm/leads" },
      { id: "net_terms", label: "Net Terms", path: "/api/v1/crm/net-terms", hint: "crm/net-terms" },
      { id: "wallets", label: "Wallets", path: "/api/v1/crm/wallets", hint: "crm/wallets" },
      { id: "contracts", label: "Contract Alerts", path: "/api/v1/crm/contracts/alerts", hint: "crm/contracts/alerts" },
      { id: "churn", label: "Churn Signals", path: "/api/v1/crm/churn/predictions", hint: "crm/churn/predictions" },
    ],
    highlights: ["Account Hierarchies & Spend", "AI Lead Scoring", "Net Terms & Wallet Credits", "ABM, Churn & CSAT"],
  },
  {
    slug: "growth",
    href: "/analytics/growth",
    navTitle: "Growth & Campaigns",
    title: "Growth, Loyalty & Campaigns",
    description:
      "Multi-channel B2B campaigns, abandoned-cart recovery, loyalty tiers, promotions, subscriptions, referrals, affiliates, forms, and surveys.",
    domains: ["growth"],
    docUrl: "/docs/api-growth",
    badgeCount: 88,
    accent: "amber",
    crudResourceIds: ["growth_campaigns"],
    kpis: [
      { id: "campaigns", label: "Campaigns", path: "/api/v1/growth/campaigns", hint: "growth/campaigns" },
      { id: "loyalty", label: "Loyalty Tiers", path: "/api/v1/growth/loyalty/tiers", hint: "growth/loyalty/tiers" },
      { id: "promotions", label: "Promotions", path: "/api/v1/growth/promotions", hint: "growth/promotions" },
      { id: "referrals", label: "Referrals", path: "/api/v1/growth/referrals", hint: "growth/referrals" },
      { id: "affiliates", label: "Affiliates", path: "/api/v1/growth/affiliates", hint: "growth/affiliates" },
    ],
    highlights: ["Multi-Channel Campaigns", "Loyalty & Referrals", "Promotions & Pricing", "Forms, Surveys & Reviews"],
  },
  {
    slug: "ai",
    href: "/analytics/ai",
    navTitle: "AI & Automation",
    title: "AI Pricing, ML & Automation",
    description:
      "Deterministic dynamic pricing rules, demand/inventory forecasts, support ticket triage, procurement automation, digital-twin simulations, and semantic search.",
    domains: ["ai"],
    docUrl: "/docs/api-ai",
    badgeCount: 82,
    accent: "violet",
    crudResourceIds: ["pricing_rules"],
    kpis: [
      { id: "pricing_rules", label: "Pricing Rules", path: "/api/v1/ai/pricing/rules", hint: "ai/pricing/rules" },
      { id: "volume_rules", label: "Volume Rules", path: "/api/v1/ai/pricing/volume-rules", hint: "ai/pricing/volume-rules" },
      { id: "demand", label: "Demand Forecasts", path: "/api/v1/ai/demand-forecasts", hint: "ai/demand-forecasts" },
      { id: "churn", label: "Churn Models", path: "/api/v1/ai/churn-assessments", hint: "ai/churn-assessments" },
      { id: "twins", label: "Digital Twins", path: "/api/v1/ai/digital-twin/simulations", hint: "ai/digital-twin/simulations" },
    ],
    highlights: ["Dynamic Pricing Engine", "Demand & Stock Forecasts", "Support Triage & RAG", "Autonomous Procurement"],
  },
  {
    slug: "data",
    href: "/analytics/data",
    navTitle: "Data & ETL",
    title: "Data Engineering, ETL & Lineage",
    description:
      "SSRF-guarded ETL pipelines, event schema registry, customer segments, data-lake Parquet exports, lineage rules, cleansing, and federation.",
    domains: ["data"],
    docUrl: "/docs/api-data-engineering",
    badgeCount: 72,
    accent: "sky",
    crudResourceIds: ["data_etl"],
    kpis: [
      { id: "pipelines", label: "ETL Pipelines", path: "/api/v1/data/etl/pipelines", hint: "data/etl/pipelines" },
      { id: "schemas", label: "Schemas", path: "/api/v1/data/schemas", hint: "data/schemas" },
      { id: "segments", label: "Segments", path: "/api/v1/data/segments", hint: "data/segments" },
      { id: "exports", label: "Lake Exports", path: "/api/v1/data/datalake/exports", hint: "data/datalake/exports" },
      { id: "lineage", label: "Lineage Edges", path: "/api/v1/data/lineage", hint: "data/lineage" },
    ],
    highlights: ["ETL Pipelines & Runs", "Schema & Event Registry", "Data Quality & Lineage", "Data Lake & Exports"],
  },
  {
    slug: "commerce",
    href: "/analytics/commerce",
    navTitle: "Commerce & RFQs",
    title: "B2B Commerce, RFQs & Quotes",
    description:
      "End-to-end RFQ approval workflow with separation of duties, quotes, B2B orders, blanket orders, tax rules, sagas, and inventory forecasts.",
    domains: ["commerce"],
    docUrl: "/docs/api-commerce",
    badgeCount: 68,
    accent: "indigo",
    crudResourceIds: ["rfqs", "commerce_orders"],
    kpis: [
      { id: "rfqs", label: "Open RFQs", path: "/api/v1/commerce/rfqs", query: { limit: 50 }, hint: "commerce/rfqs" },
      { id: "quotes", label: "Quotes", path: "/api/v1/commerce/quotes", hint: "commerce/quotes" },
      { id: "orders", label: "B2B Orders", path: "/api/v1/commerce/orders", hint: "commerce/orders" },
      { id: "txns", label: "Transactions", path: "/api/v1/commerce/transactions", hint: "commerce/transactions" },
      { id: "tax", label: "Tax Rules", path: "/api/v1/commerce/tax/rules", hint: "commerce/tax/rules" },
    ],
    highlights: ["RFQ Separation of Duties", "Quote Negotiation", "B2B & Blanket Orders", "Tax, Sagas & Finance"],
  },
  {
    slug: "infrastructure",
    href: "/analytics/infrastructure",
    navTitle: "Infrastructure",
    title: "Infrastructure, Warehouses & CDC",
    description:
      "Compute functions, PostGIS warehouses, database shards, tenant quotas, transactional outbox monitors, CDC pipelines, edge sync, and replication.",
    domains: ["infrastructure"],
    docUrl: "/docs/api-infrastructure",
    badgeCount: 56,
    accent: "slate",
    crudResourceIds: ["infra_warehouses"],
    kpis: [
      { id: "warehouses", label: "Warehouses", path: "/api/v1/infrastructure/warehouses", hint: "infrastructure/warehouses" },
      { id: "functions", label: "Compute Fn", path: "/api/v1/infrastructure/compute/functions", hint: "infrastructure/compute/functions" },
      { id: "shards", label: "DB Shards", path: "/api/v1/infrastructure/shards", hint: "infrastructure/shards" },
      { id: "outbox", label: "Outbox Jobs", path: "/api/v1/infrastructure/outbox/jobs", hint: "infrastructure/outbox/jobs" },
      { id: "cdc", label: "CDC Configs", path: "/api/v1/infrastructure/cdc/configs", hint: "infrastructure/cdc/configs" },
    ],
    highlights: ["Warehouses & Geo Nodes", "Compute Functions", "CDC, Outbox & Replication", "Quotas & Shards"],
  },
  {
    slug: "catalog",
    href: "/analytics/catalog",
    navTitle: "Catalog & 3D",
    title: "Catalog Intelligence & 3D Assets",
    description:
      "SSRF-protected 3D CAD assets, neural renders, automated tag rules, search configs, cross-sell rules, personalized indices, and partitioning.",
    domains: ["catalog"],
    docUrl: "/docs/api-catalog",
    badgeCount: 55,
    accent: "rose",
    crudResourceIds: ["catalog_3d"],
    kpis: [
      { id: "assets", label: "3D Assets", path: "/api/v1/catalog/3d-assets", hint: "catalog/3d-assets" },
      { id: "renders", label: "Neural Renders", path: "/api/v1/catalog/neural-renders", hint: "catalog/neural-renders" },
      { id: "tags", label: "Tag Rules", path: "/api/v1/catalog/tag-rules", hint: "catalog/tag-rules" },
      { id: "cross", label: "Cross-Sells", path: "/api/v1/catalog/cross-sell-rules", hint: "catalog/cross-sell-rules" },
      { id: "search", label: "Search Configs", path: "/api/v1/catalog/search-configs", hint: "catalog/search-configs" },
    ],
    highlights: ["3D CAD Pipeline", "Neural Renders", "Cross-Sell & Tag Rules", "Search & Personalized Indices"],
  },
  {
    slug: "security",
    href: "/analytics/security",
    navTitle: "Security & Compliance",
    title: "Security, Vault & Compliance",
    description:
      "GDPR retention policies, PII masking jobs, KMS encryption configs, vault tokenization, identity/CDP profiles, and data residency rules.",
    domains: ["security"],
    docUrl: "/docs/api-security",
    badgeCount: 36,
    accent: "amber",
    crudResourceIds: ["security_retention"],
    kpis: [
      { id: "retention", label: "Retention Policies", path: "/api/v1/security/compliance/retention", hint: "compliance/retention" },
      { id: "masking", label: "Masking Jobs", path: "/api/v1/security/compliance/mask/jobs", hint: "compliance/mask/jobs" },
      { id: "enc", label: "Encryption Cfgs", path: "/api/v1/security/encryption/configs", hint: "encryption/configs" },
      { id: "vault", label: "Vault Tokens", path: "/api/v1/security/vault/tokens", hint: "vault/tokens" },
      { id: "residency", label: "Residency Policies", path: "/api/v1/security/residency/policies", hint: "residency/policies" },
    ],
    highlights: ["GDPR Retention & Masking", "Vault Tokenization", "Encryption & KMS", "Residency & Identity"],
  },
  {
    slug: "events",
    href: "/analytics/events",
    navTitle: "Events & Webhooks",
    title: "Central Event Store & Webhooks",
    description:
      "Append-only tenant-isolated analytics.events stream synced to stream:central_events alongside HMAC-SHA256 outbound webhooks and ingestion hooks.",
    domains: ["events_store", "webhooks"],
    docUrl: "/docs/webhooks",
    badgeCount: 15,
    accent: "sky",
    crudResourceIds: ["events_store", "webhooks"],
    kpis: [
      { id: "events", label: "Central Events", path: "/api/v1/events/store", query: { limit: 25 }, hint: "events/store" },
      { id: "webhooks", label: "Webhooks", path: "/api/v1/webhooks", hint: "webhooks" },
    ],
    highlights: ["Central Event Store API", "stream:central_events Sync", "HMAC-SHA256 Webhooks", "SendGrid & Triage Hooks"],
  },
]

export const DOMAIN_TO_MODULE_HREF: Record<string, string> = ANALYTICS_MODULES.reduce(
  (acc, mod) => {
    mod.domains.forEach((d) => {
      acc[d] = mod.href
    })
    return acc
  },
  {} as Record<string, string>
)

export function getAnalyticsModule(slug: string): AnalyticsModuleConfig | undefined {
  return ANALYTICS_MODULES.find((m) => m.slug === slug)
}

const SUB_RESOURCE_ALIASES: Record<string, string> = {
  lead: "leads",
  contract: "contracts",
  wallet: "wallets",
  "3d-asset": "3d-assets",
  warehouse: "warehouses",
  event: "events",
  quote: "quotes",
  rfq: "rfqs",
  order: "orders",
  account: "accounts",
  campaign: "campaigns",
  pipeline: "etl",
  schema: "schemas",
  recommendation: "recommendations",
  report: "reports",
  dashboard: "dashboards",
  "cross-sell-rules": "cross-sells",
}

export function extractSubResource(entry: AnalyticsCatalogEntry): string {
  if (entry.domain === "core") return "probes"
  if (entry.domain === "reports") return "reports"
  if (entry.domain === "recommendations") return "recommendations"
  if (entry.domain === "events_store") return "event-store"
  if (entry.domain === "webhooks") return "webhooks"

  const stripped = entry.path.replace(/^\/api\/v[13]\/[^/]+\/?/, "")
  const segs = stripped.split("/").filter((s) => s && !s.startsWith("{"))
  const raw = segs[0] || "general"
  return SUB_RESOURCE_ALIASES[raw] || raw
}

export function formatSubResourceLabel(key: string): string {
  return key
    .split("-")
    .map((p) => {
      const lower = p.toLowerCase()
      if (["abm", "ai", "bi", "cdc", "cdp", "clv", "crm", "csat", "db", "etl", "iot", "ml", "rfm", "rfq", "rfqs", "3d"].includes(lower)) {
        return lower.toUpperCase()
      }
      return p.charAt(0).toUpperCase() + p.slice(1)
    })
    .join(" ")
}

export function extractListCount(res: { ok: boolean; data: unknown }): number {
  if (!res.ok || !res.data) return 0
  const d = res.data as Record<string, unknown>
  if (typeof d.total === "number") return d.total
  if (typeof d.count === "number") return d.count
  for (const k of ["items", "data", "events", "rows", "quotas", "results"]) {
    if (Array.isArray(d[k])) return (d[k] as unknown[]).length
  }
  return Array.isArray(res.data) ? res.data.length : 0
}

export function decodeJwtIdentity(token: string): { tenantId: string; role: string } | null {
  const t = token.trim().replace(/^Bearer\s+/i, "")
  if (!t) return null
  const parts = t.split(".")
  if (parts.length !== 3) return { tenantId: "API key (scoped server-side)", role: "key" }
  try {
    const payload = JSON.parse(atob(parts[1].replace(/-/g, "+").replace(/_/g, "/")))
    return {
      tenantId: String(payload.tenant_id ?? payload.tid ?? "unknown"),
      role: String(payload.role ?? "unknown"),
    }
  } catch {
    return { tenantId: "opaque token", role: "unknown" }
  }
}
