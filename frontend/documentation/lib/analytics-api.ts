// Unified live API client for the CaaS Analytics Microservice (661 routes, 14 domains).
// Routes through Next.js rewrites (/api -> api-gateway:8080/api/v1 -> analytics:3007)
// or direct analytics service URL (configurable in UI).

export interface AnalyticsCatalogEntry {
  domain: string
  method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
  path: string
  handler: string
  permission: string
  crud: "list" | "read" | "create" | "update" | "delete" | "action"
  params: string[]
  docUrl: string
  sampleBody: Record<string, unknown> | null
}

export interface ApiCallResult<T = unknown> {
  ok: boolean
  status: number
  latencyMs: number
  requestId: string | null
  url: string
  data: T | null
  error: string | null
}

export interface AnalyticsAuthConfig {
  mode: "proxy" | "direct"
  directBaseUrl: string
  token: string
}

const STORAGE_KEY = "caas_analytics_auth_config"

export function loadAuthConfig(): AnalyticsAuthConfig {
  if (typeof window === "undefined") {
    return { mode: "proxy", directBaseUrl: "http://localhost:3007", token: "" }
  }
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      const parsed = JSON.parse(raw)
      return {
        mode: parsed.mode === "direct" ? "direct" : "proxy",
        directBaseUrl: parsed.directBaseUrl || "http://localhost:3007",
        token: parsed.token || localStorage.getItem("tenant_token") || "",
      }
    }
    return {
      mode: "proxy",
      directBaseUrl: "http://localhost:3007",
      token: localStorage.getItem("tenant_token") || "",
    }
  } catch {
    return { mode: "proxy", directBaseUrl: "http://localhost:3007", token: "" }
  }
}

export function saveAuthConfig(cfg: AnalyticsAuthConfig): void {
  if (typeof window === "undefined") return
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(cfg))
    if (cfg.token) localStorage.setItem("tenant_token", cfg.token)
    else localStorage.removeItem("tenant_token")
  } catch {
    // ignore quota errors
  }
}

export function resolveRequestUrl(
  routePath: string,
  cfg: AnalyticsAuthConfig,
  query?: Record<string, string | number | undefined | null>
): string {
  const clean = routePath.startsWith("/") ? routePath : `/${routePath}`
  let base: string
  if (cfg.mode === "direct") {
    base = `${cfg.directBaseUrl.replace(/\/$/, "")}${clean}`
  } else {
    if (clean.startsWith("/api/v1/")) {
      base = `/api/${clean.slice("/api/v1/".length)}`
    } else if (clean.startsWith("/api/v3/")) {
      base = `${cfg.directBaseUrl.replace(/\/$/, "")}${clean}`
    } else if (clean === "/") {
      base = "/api/analytics-root"
    } else if (clean.startsWith("/reports")) {
      base = `/api${clean}`
    } else if (clean.startsWith("/recommendations")) {
      base = `/api${clean}`
    } else if (clean === "/healthz" || clean === "/readyz") {
      base = `/api${clean}`
    } else {
      base = `/api${clean}`
    }
  }

  if (query) {
    const qs = new URLSearchParams()
    Object.entries(query).forEach(([k, v]) => {
      if (v !== undefined && v !== null && String(v) !== "") qs.set(k, String(v))
    })
    const str = qs.toString()
    if (str) base += (base.includes("?") ? "&" : "?") + str
  }
  return base
}

export async function invokeAnalyticsRoute<T = unknown>(options: {
  method: string
  path: string
  body?: unknown
  query?: Record<string, string | number | undefined | null>
  auth: AnalyticsAuthConfig
}): Promise<ApiCallResult<T>> {
  const url = resolveRequestUrl(options.path, options.auth, options.query)
  const headers: Record<string, string> = { Accept: "application/json" }
  if (options.auth.token.trim()) {
    const t = options.auth.token.trim()
    headers["Authorization"] = t.startsWith("Bearer ") ? t : `Bearer ${t}`
  }
  const init: RequestInit = { method: options.method.toUpperCase(), headers }
  if (options.body !== undefined && options.body !== null && !["GET", "HEAD", "DELETE"].includes(init.method!)) {
    headers["Content-Type"] = "application/json"
    init.body = typeof options.body === "string" ? options.body : JSON.stringify(options.body)
  }

  const started = performance.now()
  try {
    const res = await fetch(url, init)
    const latencyMs = Math.round(performance.now() - started)
    const requestId = res.headers.get("x-request-id")
    const text = await res.text()
    let data: unknown = null
    try {
      data = text ? JSON.parse(text) : null
    } catch {
      data = text || null
    }
    if (!res.ok) {
      const errMsg =
        typeof data === "object" && data !== null && "message" in data
          ? String((data as { message: unknown }).message)
          : `${res.status} ${res.statusText}`
      return { ok: false, status: res.status, latencyMs, requestId, url, data: data as T, error: errMsg }
    }
    return { ok: true, status: res.status, latencyMs, requestId, url, data: data as T, error: null }
  } catch (err) {
    return {
      ok: false,
      status: 0,
      latencyMs: Math.round(performance.now() - started),
      requestId: null,
      url,
      data: null,
      error: err instanceof Error ? err.message : "Network error contacting analytics backend",
    }
  }
}

export interface CrudResourceDef {
  id: string
  domain: string
  label: string
  description: string
  listPath: string
  createPath: string
  getPath?: string
  updatePath?: string
  deletePath?: string
  docUrl: string
  fields: { name: string; label: string; type: "text" | "number" | "select" | "json"; placeholder?: string; required?: boolean; options?: string[]; defaultValue?: string }[]
}

export const CURATED_CRUD_RESOURCES: CrudResourceDef[] = [
  {
    id: "dashboards",
    domain: "analytics",
    label: "Dashboards",
    description: "Tenant-scoped BI dashboards & scheduled subscriptions",
    listPath: "/api/v1/analytics/dashboards",
    createPath: "/api/v1/analytics/dashboards",
    getPath: "/api/v1/analytics/dashboards/{id}",
    updatePath: "/api/v1/analytics/dashboards/{id}",
    deletePath: "/api/v1/analytics/dashboards/{id}",
    docUrl: "/docs/api-analytics",
    fields: [
      { name: "name", label: "Dashboard Name", type: "text", placeholder: "Executive Revenue Board", required: true },
      { name: "description", label: "Description", type: "text", placeholder: "Optional summary" },
      { name: "layout", label: "Layout Widgets (JSON array)", type: "json", defaultValue: "[]" },
    ],
  },
  {
    id: "events_store",
    domain: "events_store",
    label: "Central Event Store",
    description: "Append-only analytics.events synced to stream:central_events",
    listPath: "/api/v1/events/store",
    createPath: "/api/v1/events/store/publish",
    getPath: "/api/v1/events/store/{id}",
    docUrl: "/docs/api-analytics#webhooks",
    fields: [
      { name: "event_type", label: "Event Type", type: "text", placeholder: "order.created", required: true },
      { name: "source_service", label: "Source Service", type: "text", defaultValue: "dashboard" },
      { name: "data", label: "Payload (JSON)", type: "json", defaultValue: '{"amount": 250.00, "currency": "USD"}' },
    ],
  },
  {
    id: "pricing_rules",
    domain: "ai",
    label: "AI Dynamic Pricing Rules",
    description: "Deterministic non-compounding pricing rules & margins",
    listPath: "/api/v1/ai/pricing/rules",
    createPath: "/api/v1/ai/pricing/rules",
    getPath: "/api/v1/ai/pricing/rules/{id}",
    updatePath: "/api/v1/ai/pricing/rules/{id}",
    deletePath: "/api/v1/ai/pricing/rules/{id}",
    docUrl: "/docs/api-ai",
    fields: [
      { name: "rule_name", label: "Rule Name", type: "text", placeholder: "Enterprise Volume Floor", required: true },
      { name: "category", label: "Category (optional)", type: "text", placeholder: "fasteners" },
      { name: "min_margin_pct", label: "Min Margin %", type: "number", defaultValue: "15" },
      { name: "max_discount_pct", label: "Max Discount %", type: "number", defaultValue: "30" },
    ],
  },
  {
    id: "rfqs",
    domain: "commerce",
    label: "RFQs (Request for Quotation)",
    description: "Approval state machine with separation of duties",
    listPath: "/api/v1/commerce/rfqs",
    createPath: "/api/v1/commerce/rfqs",
    getPath: "/api/v1/commerce/rfqs/{id}",
    updatePath: "/api/v1/commerce/rfqs/{id}",
    docUrl: "/docs/api-commerce",
    fields: [
      { name: "title", label: "RFQ Title", type: "text", placeholder: "Q4 Industrial Fasteners", required: true },
      { name: "currency", label: "Currency (ISO)", type: "text", defaultValue: "USD" },
      { name: "line_items", label: "Line Items (JSON)", type: "json", defaultValue: '[{"name":"M10 Bolts","description":"Titanium","quantity":100,"unit_price_cents":250}]' },
    ],
  },
  {
    id: "commerce_orders",
    domain: "commerce",
    label: "Commerce Orders",
    description: "B2B orders with lifecycle audit trace",
    listPath: "/api/v1/commerce/orders",
    createPath: "/api/v1/commerce/orders",
    getPath: "/api/v1/commerce/orders/{id}",
    updatePath: "/api/v1/commerce/orders/{id}",
    docUrl: "/docs/api-commerce",
    fields: [
      { name: "buyer_id", label: "Buyer ID", type: "text", defaultValue: "buyer_1", required: true },
      { name: "line_items", label: "Line Items (JSON)", type: "json", defaultValue: '[{"sku":"SKU-1","name":"Bolt","quantity":10,"unit_price":"5.00","line_total":"50.00"}]' },
    ],
  },
  {
    id: "crm_accounts",
    domain: "crm",
    label: "CRM Accounts",
    description: "Tenant-scoped B2B account hierarchies",
    listPath: "/api/v1/crm/accounts",
    createPath: "/api/v1/crm/accounts",
    getPath: "/api/v1/crm/accounts/{id}",
    updatePath: "/api/v1/crm/accounts/{id}",
    deletePath: "/api/v1/crm/accounts/{id}",
    docUrl: "/docs/api-crm",
    fields: [
      { name: "name", label: "Account Name", type: "text", placeholder: "Acme Industrial", required: true },
      { name: "domain", label: "Domain", type: "text", placeholder: "acme-b2b.com" },
    ],
  },
  {
    id: "crm_leads",
    domain: "crm",
    label: "CRM Leads",
    description: "Lead pipeline & predictive AI lead scoring",
    listPath: "/api/v1/crm/leads",
    createPath: "/api/v1/crm/leads",
    getPath: "/api/v1/crm/leads/{id}",
    updatePath: "/api/v1/crm/leads/{id}",
    deletePath: "/api/v1/crm/leads/{id}",
    docUrl: "/docs/api-crm",
    fields: [
      { name: "email", label: "Contact Email", type: "text", placeholder: "vp@acme-b2b.com", required: true },
      { name: "company", label: "Company", type: "text", placeholder: "Acme Corp" },
    ],
  },
  {
    id: "catalog_3d",
    domain: "catalog",
    label: "Catalog 3D Assets",
    description: "SSRF-protected 3D CAD assets & neural renders",
    listPath: "/api/v1/catalog/3d-assets",
    createPath: "/api/v1/catalog/3d-assets",
    getPath: "/api/v1/catalog/3d-assets/{id}",
    updatePath: "/api/v1/catalog/3d-assets/{id}",
    deletePath: "/api/v1/catalog/3d-assets/{id}",
    docUrl: "/docs/api-catalog",
    fields: [
      { name: "name", label: "Asset Name", type: "text", placeholder: "Valve CAD", required: true },
      { name: "source_url", label: "HTTPS Source URL", type: "text", placeholder: "https://cdn.example.com/valve.step", required: true },
      { name: "target_formats", label: "Target Formats (JSON array)", type: "json", defaultValue: '["gltf","usdz"]' },
      { name: "lod_levels", label: "LOD Levels (JSON array)", type: "json", defaultValue: "[1,2,3]" },
    ],
  },
  {
    id: "growth_campaigns",
    domain: "growth",
    label: "Growth Campaigns",
    description: "Multi-channel B2B campaigns & launch workflow",
    listPath: "/api/v1/growth/campaigns",
    createPath: "/api/v1/growth/campaigns",
    getPath: "/api/v1/growth/campaigns/{id}",
    updatePath: "/api/v1/growth/campaigns/{id}",
    deletePath: "/api/v1/growth/campaigns/{id}",
    docUrl: "/docs/api-growth",
    fields: [
      { name: "name", label: "Campaign Name", type: "text", placeholder: "Q4 B2B Promo", required: true },
      { name: "type", label: "Channel Type", type: "select", options: ["email", "sms", "abm", "referral"], defaultValue: "email" },
      { name: "budget", label: "Budget (USD)", type: "number", defaultValue: "5000" },
    ],
  },
  {
    id: "data_etl",
    domain: "data",
    label: "Data ETL Pipelines",
    description: "SSRF-validated ETL ingestion & sync pipelines",
    listPath: "/api/v1/data/etl/pipelines",
    createPath: "/api/v1/data/etl/pipelines",
    getPath: "/api/v1/data/etl/pipelines/{id}",
    updatePath: "/api/v1/data/etl/pipelines/{id}",
    deletePath: "/api/v1/data/etl/pipelines/{id}",
    docUrl: "/docs/api-data-engineering",
    fields: [
      { name: "name", label: "Pipeline Name", type: "text", placeholder: "OrdersToClickHouse", required: true },
      { name: "source", label: "Source", type: "text", defaultValue: "postgres.orders", required: true },
      { name: "destination", label: "Destination", type: "text", defaultValue: "clickhouse.orders", required: true },
    ],
  },
  {
    id: "infra_warehouses",
    domain: "infrastructure",
    label: "Warehouses & Regions",
    description: "Compute/storage warehouses powering geo supply maps",
    listPath: "/api/v1/infrastructure/warehouses",
    createPath: "/api/v1/infrastructure/warehouses",
    getPath: "/api/v1/infrastructure/warehouses/{id}",
    updatePath: "/api/v1/infrastructure/warehouses/{id}",
    deletePath: "/api/v1/infrastructure/warehouses/{id}",
    docUrl: "/docs/api-infrastructure",
    fields: [
      { name: "name", label: "Warehouse Name", type: "text", placeholder: "wh-eu-west-1", required: true },
      { name: "region", label: "Region", type: "text", defaultValue: "us-east-2" },
    ],
  },
  {
    id: "security_retention",
    domain: "security",
    label: "Security Retention Policies",
    description: "GDPR retention, masking & residency compliance",
    listPath: "/api/v1/security/compliance/retention",
    createPath: "/api/v1/security/compliance/retention",
    getPath: "/api/v1/security/compliance/retention/{id}",
    deletePath: "/api/v1/security/compliance/retention/{id}",
    docUrl: "/docs/api-security",
    fields: [
      { name: "policy_name", label: "Policy Name", type: "text", placeholder: "GDPR-90d", required: true },
      { name: "target_table", label: "Target Table", type: "text", defaultValue: "analytics.events", required: true },
      { name: "retention_days", label: "Retention Days", type: "number", defaultValue: "90" },
    ],
  },
  {
    id: "webhooks",
    domain: "webhooks",
    label: "Webhooks (HMAC-SHA256)",
    description: "SSRF-guarded outbound event subscriptions & DLQ",
    listPath: "/api/v1/webhooks",
    createPath: "/api/v1/webhooks",
    getPath: "/api/v1/webhooks/{id}",
    updatePath: "/api/v1/webhooks/{id}",
    deletePath: "/api/v1/webhooks/{id}",
    docUrl: "/docs/webhooks",
    fields: [
      { name: "url", label: "HTTPS Endpoint URL", type: "text", placeholder: "https://hooks.example.com/events", required: true },
      { name: "events", label: "Events (JSON array)", type: "json", defaultValue: '["order.created","rfq.approved"]' },
    ],
  },
]
