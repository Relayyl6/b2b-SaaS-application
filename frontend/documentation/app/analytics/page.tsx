"use client"

import { useCallback, useEffect, useMemo, useState } from "react"
import Link from "next/link"
import { useRouter } from "next/navigation"
import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import {
  TrendingUp, DollarSign, Users, Package, Activity, Download, Calendar,
  Truck, Bell, CreditCard, ShoppingCart, Eye, Terminal,
  Database, BookOpen, MapPin, ShieldCheck, AlertCircle, Layers, ArrowUpRight,
} from "lucide-react"
import { cn } from "@/lib/utils"
import {
  AreaChart, Area, XAxis, YAxis, CartesianGrid, Tooltip, ResponsiveContainer,
  BarChart, Bar, LineChart, Line, PieChart, Pie, Cell,
} from "recharts"
import catalogData from "@/lib/analytics-catalog.json"
import {
  type AnalyticsAuthConfig,
  type AnalyticsCatalogEntry,
  invokeAnalyticsRoute,
  loadAuthConfig,
  saveAuthConfig,
} from "@/lib/analytics-api"
import { ANALYTICS_MODULES, DOMAIN_TO_MODULE_HREF, extractListCount } from "@/lib/analytics-modules"
import { AnalyticsAuthHeader } from "@/components/analytics/analytics-auth-header"
import { SupplyNetworkMap } from "@/components/analytics/supply-network-map"
import { HandlerWorkbench } from "@/components/analytics/handler-workbench"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import { PlatformTallyBar } from "@/components/analytics/module-shell"

const ALL_ROUTES = catalogData as AnalyticsCatalogEntry[]
const COLORS = ["#4f46e5", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6", "#0ea5e9"]

type TabKey = "overview" | "crud" | "workbench" | "docs"

interface Point { label: string; value: number; fail?: number }

function normalizeSeries(payload: unknown): Point[] {
  if (!payload) return []
  const arr = Array.isArray(payload)
    ? payload
    : typeof payload === "object"
      ? ((payload as Record<string, unknown>).data || (payload as Record<string, unknown>).rows || (payload as Record<string, unknown>).items || [])
      : []
  if (!Array.isArray(arr)) return []
  return arr.slice(0, 30).map((item, idx) => {
    if (typeof item !== "object" || item === null) return { label: `#${idx + 1}`, value: Number(item) || 0 }
    const o = item as Record<string, unknown>
    const label = String(o.bucket ?? o.day ?? o.date ?? o.group ?? o.country ?? o.supplier_id ?? o.status ?? o.name ?? `#${idx + 1}`)
    const value = Number(o.value ?? o.count ?? o.total ?? o.revenue ?? o.sum ?? 0) || 0
    const fail = o.failed !== undefined ? Number(o.failed) || 0 : undefined
    return { label, value, fail }
  })
}

export default function AnalyticsPage() {
  const router = useRouter()
  const { isOpen } = useSidebar()
  const [tab, setTab] = useState<TabKey>("overview")
  const [windowRange, setWindowRange] = useState<"daily" | "weekly" | "monthly">("daily")
  const [auth, setAuth] = useState<AnalyticsAuthConfig>({ mode: "proxy", directBaseUrl: "http://localhost:3007", token: "" })
  const [loading, setLoading] = useState(false)
  const [lastSync, setLastSync] = useState<string | null>(null)
  const [health, setHealth] = useState<{ ok: boolean; label: string }>({ ok: false, label: "Not checked" })
  const [apiNotice, setApiNotice] = useState<string | null>(null)

  const [revenueSeries, setRevenueSeries] = useState<Point[]>([])
  const [supplierSeries, setSupplierSeries] = useState<Point[]>([])
  const [ordersSeries, setOrdersSeries] = useState<Point[]>([])
  const [viewsSeries, setViewsSeries] = useState<Point[]>([])
  const [inventorySeries, setInventorySeries] = useState<Point[]>([])
  const [signupsSeries, setSignupsSeries] = useState<Point[]>([])
  const [countrySeries, setCountrySeries] = useState<Point[]>([])
  const [deliverySeries, setDeliverySeries] = useState<Point[]>([])
  const [paymentsSeries, setPaymentsSeries] = useState<Point[]>([])
  const [notificationsSeries, setNotificationsSeries] = useState<Point[]>([])
  const [warehouses, setWarehouses] = useState<{ name: string; latitude?: number | null; longitude?: number | null; region?: string }[]>([])
  const [recentEventsCount, setRecentEventsCount] = useState<number>(0)
  const [recentEvents, setRecentEvents] = useState<{ event_id?: string; event_type?: string; source_service?: string; occurred_at?: string }[]>([])
  const [domainCounts, setDomainCounts] = useState<Record<string, number>>({})
  const [workbenchDomain, setWorkbenchDomain] = useState<string>("all")

  const clearTenantState = useCallback(() => {
    setRevenueSeries([])
    setSupplierSeries([])
    setOrdersSeries([])
    setViewsSeries([])
    setInventorySeries([])
    setSignupsSeries([])
    setCountrySeries([])
    setDeliverySeries([])
    setPaymentsSeries([])
    setNotificationsSeries([])
    setWarehouses([])
    setRecentEventsCount(0)
    setRecentEvents([])
    setDomainCounts({})
    setLastSync(null)
  }, [])

  useEffect(() => {
    setAuth(loadAuthConfig())
  }, [])

  const domainBreakdown = useMemo(() => {
    const map: Record<string, { domain: string; total: number; get: number; post: number; patch: number; del: number; docUrl: string }> = {}
    ALL_ROUTES.forEach((r) => {
      if (!map[r.domain]) map[r.domain] = { domain: r.domain, total: 0, get: 0, post: 0, patch: 0, del: 0, docUrl: r.docUrl }
      map[r.domain].total += 1
      if (r.method === "GET") map[r.domain].get += 1
      else if (r.method === "POST") map[r.domain].post += 1
      else if (r.method === "PATCH" || r.method === "PUT") map[r.domain].patch += 1
      else if (r.method === "DELETE") map[r.domain].del += 1
    })
    return Object.values(map).sort((a, b) => b.total - a.total)
  }, [])

  const loadAll = useCallback(async (cfg: AnalyticsAuthConfig) => {
    // Always wipe previous tenant's in-memory UI state before fetching (prevents cross-tenant flash)
    clearTenantState()
    setLoading(true)
    setApiNotice(null)

    const ready = await invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg })
    setHealth(
      ready.ok
        ? { ok: true, label: `READY (${ready.latencyMs}ms)` }
        : { ok: false, label: ready.status ? `HTTP ${ready.status}` : "Backend offline" }
    )

    if (!cfg.token.trim()) {
      setApiNotice("Enter a valid JWT or scoped API key (sk_live_... / pk_live_...) in Connection Settings to query tenant-isolated analytics, maps, and CRUD records.")
      setLoading(false)
      return
    }

    const q = (metric: string, groupBy?: string) => ({ metric, window: windowRange, limit: 20, ...(groupBy ? { group_by: groupBy } : {}) })
    const extractCount = extractListCount

    const [rev, sup, ord, vw, inv, sig, ctry, del, pay, not, wh, ev, rfq, pr, acc, ld, cmp, etl, whk] = await Promise.all([
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("revenue"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("revenue", "supplier_id"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("orders"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("product_views"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("inventory"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("signups"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("signups", "country"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("delivery"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("payments"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/", query: q("notifications"), auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/infrastructure/warehouses", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/events/store", query: { limit: 10 }, auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/commerce/rfqs", query: { limit: 10 }, auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/ai/pricing/rules", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/crm/accounts", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/crm/leads", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/growth/campaigns", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/data/etl/pipelines", auth: cfg }),
      invokeAnalyticsRoute({ method: "GET", path: "/api/v1/webhooks", auth: cfg }),
    ])

    setRevenueSeries(normalizeSeries(rev.data))
    setSupplierSeries(normalizeSeries(sup.data))
    setOrdersSeries(normalizeSeries(ord.data))
    setViewsSeries(normalizeSeries(vw.data))
    setInventorySeries(normalizeSeries(inv.data))
    setSignupsSeries(normalizeSeries(sig.data))
    setCountrySeries(normalizeSeries(ctry.data))
    setDeliverySeries(normalizeSeries(del.data))
    setPaymentsSeries(normalizeSeries(pay.data))
    setNotificationsSeries(normalizeSeries(not.data))

    const whItems = (wh.data as { items?: unknown[] } | null)?.items
    if (Array.isArray(whItems)) {
      setWarehouses(whItems as { name: string; latitude?: number | null; longitude?: number | null; region?: string }[])
    }
    const evObj = ev.data as { count?: number; events?: { event_id?: string; event_type?: string; source_service?: string; occurred_at?: string }[] } | null
    setRecentEventsCount(evObj?.count ?? (Array.isArray(evObj?.events) ? evObj.events.length : 0))
    setRecentEvents(Array.isArray(evObj?.events) ? evObj.events.slice(0, 10) : [])
    setDomainCounts({
      rfqs: extractCount(rfq),
      pricing_rules: extractCount(pr),
      accounts: extractCount(acc),
      leads: extractCount(ld),
      campaigns: extractCount(cmp),
      etl_pipelines: extractCount(etl),
      webhooks: extractCount(whk),
      warehouses: extractCount(wh),
    })

    if (!rev.ok) {
      setApiNotice(`Core analytics query returned HTTP ${rev.status || "ERR"}: ${rev.error}`)
    }
    setLastSync(new Date().toLocaleTimeString())
    setLoading(false)
  }, [windowRange, clearTenantState])

  useEffect(() => {
    const cfg = loadAuthConfig()
    if (cfg.token) void loadAll(cfg)
    else void invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg }).then((r) =>
      setHealth(r.ok ? { ok: true, label: `READY (${r.latencyMs}ms)` } : { ok: false, label: r.status ? `HTTP ${r.status}` : "Backend offline" })
    )
  }, [loadAll])

  async function handleExportReport() {
    const res = await invokeAnalyticsRoute({
      method: "POST",
      path: "/reports",
      body: { name: `Executive Analytics (${windowRange})`, report_type: "financial", configuration: { window: windowRange } },
      auth,
    })
    setApiNotice(res.ok ? `Exported report via POST /reports (HTTP ${res.status})` : `Export failed (HTTP ${res.status || "ERR"}): ${res.error}`)
  }

  function persistAuth() {
    clearTenantState()
    saveAuthConfig(auth)
    void loadAll(auth)
  }

  function signOutTenant() {
    const cleared: AnalyticsAuthConfig = { ...auth, token: "" }
    setAuth(cleared)
    saveAuthConfig(cleared)
    clearTenantState()
    setApiNotice("Signed out and cleared all in-memory tenant data.")
  }

  const sumOf = (s: Point[]) => s.reduce((acc, p) => acc + p.value, 0)
  const methodTotals = useMemo(() => {
    const m: Record<string, number> = { GET: 0, POST: 0, PATCH: 0, PUT: 0, DELETE: 0 }
    ALL_ROUTES.forEach((r) => { m[r.method] = (m[r.method] || 0) + 1 })
    return Object.entries(m).map(([name, value]) => ({ name, value }))
  }, [])

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <AnalyticsAuthHeader
          title="Analytics Command Center"
          subtitle={`${ALL_ROUTES.length} live routes · ${ANALYTICS_MODULES.length} modular pages · FORCE RLS tenant-isolated`}
          health={health}
          auth={auth}
          onAuthChange={setAuth}
          onSaveConnect={persistAuth}
          onSignOut={signOutTenant}
          onSync={() => void loadAll(auth)}
          loading={loading}
          extraActions={
            <>
              <select
                value={windowRange}
                onChange={(e) => setWindowRange(e.target.value as "daily" | "weekly" | "monthly")}
                className="h-8 rounded-md border bg-background px-2 text-xs"
              >
                <option value="daily">Daily</option>
                <option value="weekly">Weekly</option>
                <option value="monthly">Monthly</option>
              </select>
              <Button variant="outline" size="sm" className="gap-1.5" onClick={handleExportReport}>
                <Download className="h-3.5 w-3.5" /> Export
              </Button>
            </>
          }
        >
          {/* Primary Navigation Tabs */}
          <div className="flex items-center gap-1 px-6 border-t bg-background">
            {([
              ["overview", "Charts, Maps & KPIs", Activity],
              ["crud", "Domain CRUD Manager", Database],
              ["workbench", `All ${ALL_ROUTES.length} Handlers`, Terminal],
              ["docs", "Docs & Coverage Parity", BookOpen],
            ] as const).map(([key, label, Icon]) => (
              <button
                key={key}
                onClick={() => setTab(key)}
                className={cn(
                  "inline-flex items-center gap-1.5 px-3 py-2.5 text-xs font-medium border-b-2 transition-colors",
                  tab === key
                    ? "border-indigo-600 text-indigo-600 dark:text-indigo-400"
                    : "border-transparent text-muted-foreground hover:text-foreground"
                )}
              >
                <Icon className="h-3.5 w-3.5" /> {label}
              </button>
            ))}
            {lastSync && <span className="ml-auto text-[11px] font-mono text-muted-foreground">Synced {lastSync}</span>}
          </div>
        </AnalyticsAuthHeader>

        <main className="p-6 space-y-6 bg-zinc-50/50 dark:bg-zinc-950/50 min-h-[calc(100vh-110px)]">
          {apiNotice && (
            <div className="flex items-center gap-2 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-800 dark:text-amber-200">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span>{apiNotice}</span>
            </div>
          )}

          {tab === "overview" && (
            <>
              {/* Live KPI Row */}
              <div className="grid gap-4 md:grid-cols-3 lg:grid-cols-6">
                {[
                  { title: "Revenue Sum", value: `$${sumOf(revenueSeries).toLocaleString()}`, sub: `metric=revenue (${windowRange})`, icon: DollarSign },
                  { title: "Orders", value: sumOf(ordersSeries).toLocaleString(), sub: "metric=orders", icon: ShoppingCart },
                  { title: "Product Views", value: sumOf(viewsSeries).toLocaleString(), sub: "metric=product_views", icon: Eye },
                  { title: "Signups", value: sumOf(signupsSeries).toLocaleString(), sub: "metric=signups", icon: Users },
                  { title: "Central Events", value: recentEventsCount.toLocaleString(), sub: "/api/v1/events/store", icon: Layers },
                  { title: "Wired Handlers", value: ALL_ROUTES.length.toString(), sub: `${domainBreakdown.length} domains`, icon: ShieldCheck },
                ].map((kpi) => (
                  <Card key={kpi.title} className="shadow-sm">
                    <CardHeader className="pb-1 flex flex-row items-center justify-between">
                      <CardTitle className="text-xs font-medium text-muted-foreground">{kpi.title}</CardTitle>
                      <kpi.icon className="h-3.5 w-3.5 text-muted-foreground" />
                    </CardHeader>
                    <CardContent>
                      <div className="text-2xl font-bold tabular-nums">{kpi.value}</div>
                      <p className="text-[11px] text-muted-foreground font-mono mt-1 leading-tight">{kpi.sub}</p>
                    </CardContent>
                  </Card>
                ))}
              </div>

              {/* Map + Domain Coverage */}
              <div className="grid gap-6 lg:grid-cols-12">
                <Card className="lg:col-span-7 shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div>
                      <CardTitle className="text-base">Global Demand &amp; Warehouse Map</CardTitle>
                      <CardDescription>metric=signups&amp;group_by=country + /api/v1/infrastructure/warehouses (PostGIS lat/lon)</CardDescription>
                    </div>
                    <MapPin className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent>
                    <SupplyNetworkMap
                      countryRows={countrySeries.map((c) => ({ name: c.label, value: c.value }))}
                      warehouses={warehouses}
                      onSelectRegion={(code) => {
                        setWorkbenchDomain("infrastructure")
                        setTab("workbench")
                        setApiNotice(`Filtered workbench to region node: ${code}`)
                      }}
                    />
                  </CardContent>
                </Card>

                <Card className="lg:col-span-5 shadow-sm">
                  <CardHeader className="pb-2">
                    <CardTitle className="text-base">Handler Distribution (661 Routes)</CardTitle>
                    <CardDescription>Click any bar to open all routes for that domain</CardDescription>
                  </CardHeader>
                  <CardContent>
                    <div className="h-[270px]">
                      <ResponsiveContainer width="100%" height="100%">
                        <BarChart data={domainBreakdown} layout="vertical" margin={{ left: 10, right: 16 }}>
                          <CartesianGrid strokeDasharray="3 3" horizontal={false} />
                          <XAxis type="number" tick={{ fontSize: 11 }} />
                          <YAxis dataKey="domain" type="category" width={105} tick={{ fontSize: 11 }} interval={0} />
                          <Tooltip />
                          <Bar
                            dataKey="total"
                            fill="#4f46e5"
                            radius={[0, 4, 4, 0]}
                            className="cursor-pointer"
                            onClick={(d) => {
                              const dom = (d as unknown as { payload?: { domain?: string } })?.payload?.domain
                              if (dom) {
                                const target = DOMAIN_TO_MODULE_HREF[String(dom)]
                                if (target) router.push(target)
                                else {
                                  setWorkbenchDomain(String(dom))
                                  setTab("workbench")
                                }
                              }
                            }}
                          />
                        </BarChart>
                      </ResponsiveContainer>
                    </div>
                  </CardContent>
                </Card>
              </div>

              {/* Core Time-Series Charts */}
              <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3">
                <Card className="lg:col-span-2 shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div>
                      <CardTitle className="text-base">Revenue Over Time</CardTitle>
                      <CardDescription>GET /?metric=revenue&amp;window={windowRange}</CardDescription>
                    </div>
                    <TrendingUp className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[240px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <AreaChart data={revenueSeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 11 }} />
                        <YAxis tick={{ fontSize: 11 }} />
                        <Tooltip />
                        <Area type="monotone" dataKey="value" stroke="#4f46e5" fill="#4f46e5" fillOpacity={0.18} />
                      </AreaChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2">
                    <CardTitle className="text-base">HTTP Method Mix</CardTitle>
                    <CardDescription>Across all {ALL_ROUTES.length} routes</CardDescription>
                  </CardHeader>
                  <CardContent className="h-[240px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <PieChart>
                        <Pie data={methodTotals} dataKey="value" nameKey="name" innerRadius={50} outerRadius={80} paddingAngle={3}>
                          {methodTotals.map((_, i) => (
                            <Cell key={i} fill={COLORS[i % COLORS.length]} />
                          ))}
                        </Pie>
                        <Tooltip />
                      </PieChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Top Suppliers</CardTitle><CardDescription>group_by=supplier_id</CardDescription></div>
                    <Calendar className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <BarChart data={supplierSeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 10 }} />
                        <Tooltip />
                        <Bar dataKey="value" fill="#6366f1" radius={[4, 4, 0, 0]} />
                      </BarChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Orders Volume</CardTitle><CardDescription>metric=orders</CardDescription></div>
                    <ShoppingCart className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <BarChart data={ordersSeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 10 }} />
                        <Tooltip />
                        <Bar dataKey="value" fill="#10b981" radius={[4, 4, 0, 0]} />
                      </BarChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Product Views</CardTitle><CardDescription>metric=product_views</CardDescription></div>
                    <Eye className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <LineChart data={viewsSeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 10 }} />
                        <Tooltip />
                        <Line type="monotone" dataKey="value" stroke="#f59e0b" strokeWidth={2.5} dot={false} />
                      </LineChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Inventory Restocks</CardTitle><CardDescription>metric=inventory</CardDescription></div>
                    <Package className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <AreaChart data={inventorySeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 10 }} />
                        <Tooltip />
                        <Area type="step" dataKey="value" stroke="#8b5cf6" fill="#8b5cf6" fillOpacity={0.2} />
                      </AreaChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Delivery Status</CardTitle><CardDescription>metric=delivery</CardDescription></div>
                    <Truck className="h-4 w-4 text-muted-foreground" />
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <PieChart>
                        <Pie data={deliverySeries} dataKey="value" nameKey="label" innerRadius={48} outerRadius={72} paddingAngle={4}>
                          {deliverySeries.map((_, i) => <Cell key={i} fill={COLORS[i % COLORS.length]} />)}
                        </Pie>
                        <Tooltip />
                      </PieChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>

                <Card className="shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div><CardTitle className="text-base">Payments &amp; Alerts</CardTitle><CardDescription>metric=payments / notifications</CardDescription></div>
                    <div className="flex gap-1.5 text-muted-foreground"><CreditCard className="h-4 w-4" /><Bell className="h-4 w-4" /></div>
                  </CardHeader>
                  <CardContent className="h-[200px]">
                    <ResponsiveContainer width="100%" height="100%">
                      <BarChart data={paymentsSeries.length ? paymentsSeries : notificationsSeries}>
                        <CartesianGrid strokeDasharray="3 3" vertical={false} />
                        <XAxis dataKey="label" tick={{ fontSize: 10 }} />
                        <Tooltip />
                        <Bar dataKey="value" stackId="a" fill="#10b981" />
                        {paymentsSeries.length > 0 && <Bar dataKey="fail" stackId="a" fill="#ef4444" />}
                      </BarChart>
                    </ResponsiveContainer>
                  </CardContent>
                </Card>
              </div>

              {/* Cross-Domain Live Snapshot + Recent Central Events */}
              <div className="grid gap-6 lg:grid-cols-12">
                <Card className="lg:col-span-5 shadow-sm">
                  <CardHeader className="pb-2">
                    <CardTitle className="text-base">Tenant-Scoped Domain Snapshot</CardTitle>
                    <CardDescription>Click any card to open its dedicated module page (RLS-scoped)</CardDescription>
                  </CardHeader>
                  <CardContent>
                    <div className="grid grid-cols-2 gap-3">
                      {[
                        ["Open RFQs", "rfqs", "/analytics/commerce"],
                        ["AI Pricing Rules", "pricing_rules", "/analytics/ai"],
                        ["CRM Accounts", "accounts", "/analytics/crm"],
                        ["CRM Leads", "leads", "/analytics/crm"],
                        ["Growth Campaigns", "campaigns", "/analytics/growth"],
                        ["ETL Pipelines", "etl_pipelines", "/analytics/data"],
                        ["Webhooks", "webhooks", "/analytics/events"],
                        ["Warehouses", "warehouses", "/analytics/infrastructure"],
                      ].map(([label, key, href]) => (
                        <Link
                          key={key}
                          href={href}
                          className="group rounded-lg border p-3 text-left hover:bg-muted/60 hover:border-indigo-500/40 transition-colors block"
                        >
                          <div className="flex items-center justify-between text-[11px] text-muted-foreground">
                            <span>{label}</span>
                            <ArrowUpRight className="h-3 w-3 opacity-0 group-hover:opacity-100 transition-opacity" />
                          </div>
                          <div className="text-xl font-bold tabular-nums mt-0.5">{domainCounts[key] ?? 0}</div>
                        </Link>
                      ))}
                    </div>
                  </CardContent>
                </Card>

                <Card className="lg:col-span-7 shadow-sm">
                  <CardHeader className="pb-2 flex flex-row items-center justify-between">
                    <div>
                      <CardTitle className="text-base">Recent Central Event Store Stream</CardTitle>
                      <CardDescription>GET /api/v1/events/store (analytics.events · tenant-isolated via FORCE RLS)</CardDescription>
                    </div>
                    <Button variant="outline" size="sm" asChild>
                      <Link href="/analytics/events">Inspect</Link>
                    </Button>
                  </CardHeader>
                  <CardContent>
                    <div className="overflow-x-auto rounded-md border">
                      <table className="w-full text-xs">
                        <thead className="bg-muted/60">
                          <tr>
                            <th className="px-3 py-2 text-left font-mono">event_type</th>
                            <th className="px-3 py-2 text-left font-mono">source_service</th>
                            <th className="px-3 py-2 text-left font-mono">occurred_at</th>
                          </tr>
                        </thead>
                        <tbody className="divide-y font-mono">
                          {recentEvents.length === 0 ? (
                            <tr>
                              <td colSpan={3} className="px-3 py-6 text-center text-muted-foreground font-sans">
                                No events returned yet (connect a Bearer token to stream tenant events).
                              </td>
                            </tr>
                          ) : (
                            recentEvents.map((ev, i) => (
                              <tr key={ev.event_id || i} className="hover:bg-muted/30">
                                <td className="px-3 py-2 text-indigo-600 dark:text-indigo-400">{ev.event_type}</td>
                                <td className="px-3 py-2">{ev.source_service || "analytics"}</td>
                                <td className="px-3 py-2 text-muted-foreground">{ev.occurred_at || "-"}</td>
                              </tr>
                            ))
                          )}
                        </tbody>
                      </table>
                    </div>
                  </CardContent>
                </Card>
              </div>

              <PlatformTallyBar />
            </>
          )}

          {tab === "crud" && <DomainCrudPanel auth={auth} />}

          {tab === "workbench" && (
            <HandlerWorkbench key={workbenchDomain} auth={auth} initialDomain={workbenchDomain} />
          )}

          {tab === "docs" && (
            <Card className="shadow-sm">
              <CardHeader>
                <CardTitle>Documentation &amp; Handler Coverage Parity</CardTitle>
                <CardDescription>
                  Every Actix-Web route registered in <code>rust-backend/analytics</code> mapped to its interactive console &amp; documentation page.
                </CardDescription>
              </CardHeader>
              <CardContent>
                <div className="overflow-x-auto rounded-md border">
                  <table className="w-full text-sm">
                    <thead className="bg-muted/60 text-xs uppercase">
                      <tr>
                        <th className="px-4 py-2.5 text-left">Domain</th>
                        <th className="px-4 py-2.5 text-right">Total</th>
                        <th className="px-4 py-2.5 text-right">GET</th>
                        <th className="px-4 py-2.5 text-right">POST</th>
                        <th className="px-4 py-2.5 text-right">PATCH/PUT</th>
                        <th className="px-4 py-2.5 text-right">DELETE</th>
                        <th className="px-4 py-2.5 text-left">Actions</th>
                      </tr>
                    </thead>
                    <tbody className="divide-y font-mono text-xs">
                      {domainBreakdown.map((d) => (
                        <tr key={d.domain} className="hover:bg-muted/30">
                          <td className="px-4 py-2.5 font-semibold">{d.domain}</td>
                          <td className="px-4 py-2.5 text-right">{d.total}</td>
                          <td className="px-4 py-2.5 text-right text-emerald-600">{d.get}</td>
                          <td className="px-4 py-2.5 text-right text-indigo-600">{d.post}</td>
                          <td className="px-4 py-2.5 text-right text-amber-600">{d.patch}</td>
                          <td className="px-4 py-2.5 text-right text-rose-600">{d.del}</td>
                          <td className="px-4 py-2.5 space-x-3 font-sans">
                            <Link
                              href={DOMAIN_TO_MODULE_HREF[d.domain] || "/analytics/handlers"}
                              className="text-indigo-600 dark:text-indigo-400 hover:underline"
                            >
                              Open Module
                            </Link>
                            <Link href={d.docUrl} className="text-muted-foreground hover:text-foreground hover:underline">
                              Open Docs →
                            </Link>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </CardContent>
            </Card>
          )}
        </main>
      </div>
    </div>
  )
}
