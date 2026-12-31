"use client"

import { useCallback, useEffect, useMemo, useState } from "react"
import Link from "next/link"
import {
  Activity,
  AlertCircle,
  BookOpen,
  ChevronDown,
  ChevronRight,
  ExternalLink,
  FolderKanban,
  Play,
  RefreshCw,
  Search,
  Terminal,
  Zap,
} from "lucide-react"
import { Sidebar } from "@/components/sidebar"
import { useSidebar } from "@/components/sidebar-provider"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import { cn } from "@/lib/utils"
import catalogData from "@/lib/analytics-catalog.json"
import {
  type AnalyticsAuthConfig,
  type AnalyticsCatalogEntry,
  invokeAnalyticsRoute,
  loadAuthConfig,
  saveAuthConfig,
} from "@/lib/analytics-api"
import {
  ANALYTICS_MODULES,
  type AnalyticsModuleConfig,
  type SweepSummary,
  extractSubResource,
  formatSubResourceLabel,
  getRouteClassification,
  runPromiseAllSweep,
} from "@/lib/analytics-modules"
import { AnalyticsAuthHeader } from "@/components/analytics/analytics-auth-header"
import { HandlerWorkbench } from "@/components/analytics/handler-workbench"

const ALL_ROUTES = catalogData as AnalyticsCatalogEntry[]
export const TOTAL_PLATFORM_ROUTES = ALL_ROUTES.length // 661

export const METHOD_COLORS: Record<string, string> = {
  GET: "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30",
  POST: "bg-indigo-500/15 text-indigo-700 dark:text-indigo-300 border-indigo-500/30",
  PATCH: "bg-amber-500/15 text-amber-700 dark:text-amber-300 border-amber-500/30",
  PUT: "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30",
  DELETE: "bg-rose-500/15 text-rose-700 dark:text-rose-300 border-rose-500/30",
}

export interface ResourceGroup {
  key: string
  label: string
  routes: AnalyticsCatalogEntry[]
  get: number
  post: number
  patch: number
  del: number
}

export interface ModuleProbeDef {
  id: string
  path: string
  query?: Record<string, string | number>
}

export interface ModuleContextValue {
  config: AnalyticsModuleConfig
  auth: AnalyticsAuthConfig
  data: Record<string, { ok: boolean; status: number; latencyMs: number; raw: unknown; rows: Record<string, unknown>[]; count: number; error: string | null }>
  loading: boolean
  moduleRoutes: AnalyticsCatalogEntry[]
  resourceGroups: ResourceGroup[]
  openGroup: (groupKey: string) => void
  invokeRoute: (method: string, path: string) => void
  invokeSearch: (query: string) => void
  refresh: () => void
}

export function extractRows(payload: unknown): Record<string, unknown>[] {
  if (!payload) return []
  if (Array.isArray(payload)) return payload.filter((x): x is Record<string, unknown> => typeof x === "object" && x !== null)
  if (typeof payload === "object") {
    const obj = payload as Record<string, unknown>
    for (const k of ["items", "data", "events", "rows", "quotas", "results", "alerts", "predictions", "rules", "pipelines", "profiles", "policies", "configs", "jobs", "tiers", "campaigns", "accounts", "leads", "rfqs", "orders", "quotes", "warehouses", "webhooks"]) {
      if (Array.isArray(obj[k])) {
        return (obj[k] as unknown[]).filter((x): x is Record<string, unknown> => typeof x === "object" && x !== null)
      }
    }
  }
  return []
}

export function extractCountFromPayload(payload: unknown, rows: Record<string, unknown>[]): number {
  if (payload && typeof payload === "object" && !Array.isArray(payload)) {
    const o = payload as Record<string, unknown>
    if (typeof o.total === "number") return o.total
    if (typeof o.count === "number") return o.count
  }
  return rows.length
}

type ModuleTab = "workspace" | "routes" | "workbench" | "docs"

export function ModuleShell({
  config,
  probes,
  workspaceLabel = "Workspace",
  renderWorkspace,
}: {
  config: AnalyticsModuleConfig
  probes: ModuleProbeDef[]
  workspaceLabel?: string
  renderWorkspace: (ctx: ModuleContextValue) => React.ReactNode
}) {
  const { isOpen } = useSidebar()
  const [tab, setTab] = useState<ModuleTab>("workspace")
  const [auth, setAuth] = useState<AnalyticsAuthConfig>({
    mode: "proxy",
    directBaseUrl: "http://localhost:3007",
    token: "",
  })
  const [health, setHealth] = useState<{ ok: boolean; label: string }>({ ok: false, label: "Not checked" })
  const [loading, setLoading] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)
  const [lastSync, setLastSync] = useState<string | null>(null)
  const [probeData, setProbeData] = useState<ModuleContextValue["data"]>({})
  const [routeSearch, setRouteSearch] = useState("")
  const [activeGroup, setActiveGroup] = useState<string>("all")
  const [expandedGroups, setExpandedGroups] = useState<string[]>([])
  const [selectedEntryKey, setSelectedEntryKey] = useState<string | undefined>(undefined)
  const [workbenchSearch, setWorkbenchSearch] = useState("")
  const [sweep, setSweep] = useState<SweepSummary | null>(null)
  const [sweeping, setSweeping] = useState(false)

  const moduleRoutes = useMemo(
    () => ALL_ROUTES.filter((r) => config.domains.includes(r.domain)),
    [config.domains]
  )

  const classification = useMemo(() => getRouteClassification(config.domains), [config.domains])

  const resourceGroups = useMemo<ResourceGroup[]>(() => {
    const map: Record<string, ResourceGroup> = {}
    for (const r of moduleRoutes) {
      const key = extractSubResource(r)
      if (!map[key]) {
        map[key] = { key, label: formatSubResourceLabel(key), routes: [], get: 0, post: 0, patch: 0, del: 0 }
      }
      map[key].routes.push(r)
      if (r.method === "GET") map[key].get += 1
      else if (r.method === "POST") map[key].post += 1
      else if (r.method === "PATCH" || r.method === "PUT") map[key].patch += 1
      else if (r.method === "DELETE") map[key].del += 1
    }
    return Object.values(map).sort((a, b) => b.routes.length - a.routes.length || a.label.localeCompare(b.label))
  }, [moduleRoutes])

  useEffect(() => {
    if (resourceGroups.length > 0 && expandedGroups.length === 0) {
      setExpandedGroups(resourceGroups.slice(0, 3).map((g) => g.key))
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [config.slug])

  const filteredGroups = useMemo(() => {
    const q = routeSearch.trim().toLowerCase()
    return resourceGroups
      .filter((g) => activeGroup === "all" || g.key === activeGroup)
      .map((g) => ({
        ...g,
        routes: q
          ? g.routes.filter(
              (r) =>
                r.path.toLowerCase().includes(q) ||
                r.handler.toLowerCase().includes(q) ||
                r.permission.toLowerCase().includes(q) ||
                r.method.toLowerCase().includes(q)
            )
          : g.routes,
      }))
      .filter((g) => g.routes.length > 0)
  }, [resourceGroups, activeGroup, routeSearch])

  const clearTenantState = useCallback(() => {
    setProbeData({})
    setSweep(null)
    setLastSync(null)
  }, [])

  const runModulePromiseAllSweep = useCallback(async () => {
    setSweeping(true)
    setSweep({
      total: classification.safeJsonGets.length,
      completed: 0,
      ok: 0,
      authBlocked: 0,
      failed: 0,
      avgLatencyMs: 0,
      outcomes: {},
    })
    await runPromiseAllSweep(classification.safeJsonGets, auth, {
      chunkSize: 12,
      onProgress: (summary) => setSweep(summary),
    })
    setSweeping(false)
  }, [auth, classification.safeJsonGets])

  const loadAll = useCallback(
    async (cfg: AnalyticsAuthConfig) => {
      // Clear previous tenant state immediately before fetching (prevents any cross-tenant flash)
      clearTenantState()
      setLoading(true)
      setNotice(null)

      const ready = await invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg })
      setHealth(
        ready.ok
          ? { ok: true, label: `READY (${ready.latencyMs}ms)` }
          : { ok: false, label: ready.status ? `HTTP ${ready.status}` : "Backend offline" }
      )

      if (!cfg.token.trim()) {
        setNotice(
          "Connect a tenant JWT or scoped API key via Auth to populate live RLS-isolated records and invoke handlers."
        )
        setLoading(false)
        return
      }

      const results = await Promise.all(
        probes.map(async (p) => {
          const res = await invokeAnalyticsRoute({ method: "GET", path: p.path, query: p.query, auth: cfg })
          const rows = res.ok ? extractRows(res.data) : []
          const count = res.ok ? extractCountFromPayload(res.data, rows) : 0
          return {
            id: p.id,
            val: {
              ok: res.ok,
              status: res.status,
              latencyMs: res.latencyMs,
              raw: res.data,
              rows,
              count,
              error: res.error,
            },
          }
        })
      )

      const next: ModuleContextValue["data"] = {}
      let firstErr: { status: number; error: string | null } | null = null
      for (const r of results) {
        next[r.id] = r.val
        if (!r.val.ok && !firstErr) firstErr = { status: r.val.status, error: r.val.error }
      }
      setProbeData(next)
      if (firstErr) {
        setNotice(`One or more ${config.navTitle} probes returned HTTP ${firstErr.status || "ERR"}: ${firstErr.error}`)
      }
      setLastSync(new Date().toLocaleTimeString())
      setLoading(false)
    },
    [clearTenantState, config.navTitle, probes]
  )

  useEffect(() => {
    const cfg = loadAuthConfig()
    setAuth(cfg)
    if (cfg.token) void loadAll(cfg)
    else {
      void invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg }).then((r) =>
        setHealth(
          r.ok
            ? { ok: true, label: `READY (${r.latencyMs}ms)` }
            : { ok: false, label: r.status ? `HTTP ${r.status}` : "Backend offline" }
        )
      )
    }
  }, [loadAll])

  function handleSaveConnect() {
    clearTenantState()
    saveAuthConfig(auth)
    void loadAll(auth)
  }

  function handleSignOut() {
    const cleared: AnalyticsAuthConfig = { ...auth, token: "" }
    setAuth(cleared)
    saveAuthConfig(cleared)
    clearTenantState()
    setNotice("Signed out and cleared all in-memory tenant data.")
  }

  const openGroup = useCallback((groupKey: string) => {
    setActiveGroup(groupKey)
    setExpandedGroups((prev) => (prev.includes(groupKey) ? prev : [...prev, groupKey]))
    setTab("routes")
  }, [])

  const invokeRoute = useCallback((method: string, path: string) => {
    setSelectedEntryKey(`${method.toUpperCase()}:${path}`)
    setWorkbenchSearch("")
    setTab("workbench")
  }, [])

  const invokeSearch = useCallback((query: string) => {
    setSelectedEntryKey(undefined)
    setWorkbenchSearch(query)
    setTab("workbench")
  }, [])

  const ctx: ModuleContextValue = {
    config,
    auth,
    data: probeData,
    loading,
    moduleRoutes,
    resourceGroups,
    openGroup,
    invokeRoute,
    invokeSearch,
    refresh: () => void loadAll(auth),
  }

  const pctOfPlatform = ((moduleRoutes.length / TOTAL_PLATFORM_ROUTES) * 100).toFixed(1)

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <AnalyticsAuthHeader
          title={config.title}
          subtitle={`${moduleRoutes.length} of ${TOTAL_PLATFORM_ROUTES} routes (${pctOfPlatform}%) · ${resourceGroups.length} resource groups · FORCE RLS tenant-isolated`}
          breadcrumb="Analytics"
          health={health}
          auth={auth}
          onAuthChange={setAuth}
          onSaveConnect={handleSaveConnect}
          onSignOut={handleSignOut}
          onSync={() => void loadAll(auth)}
          loading={loading}
          extraActions={
            <Button variant="outline" size="sm" className="gap-1.5" asChild>
              <Link href={config.docUrl}>
                <BookOpen className="h-3.5 w-3.5" /> Docs
              </Link>
            </Button>
          }
        >
          <div className="flex items-center gap-1 px-6 border-t bg-background overflow-x-auto">
            {(
              [
                ["workspace", workspaceLabel, Activity],
                ["routes", `All ${moduleRoutes.length} Routes`, FolderKanban],
                ["workbench", "Live Workbench", Terminal],
                ["docs", "Tally & Docs", BookOpen],
              ] as const
            ).map(([key, label, Icon]) => (
              <button
                key={key}
                onClick={() => setTab(key)}
                className={cn(
                  "inline-flex items-center gap-1.5 px-3 py-2.5 text-xs font-medium border-b-2 whitespace-nowrap transition-colors",
                  tab === key
                    ? "border-indigo-600 text-indigo-600 dark:text-indigo-400"
                    : "border-transparent text-muted-foreground hover:text-foreground"
                )}
              >
                <Icon className="h-3.5 w-3.5" /> {label}
              </button>
            ))}
            {lastSync && (
              <span className="ml-auto text-[11px] font-mono text-muted-foreground shrink-0">
                Synced {lastSync}
              </span>
            )}
          </div>
        </AnalyticsAuthHeader>

        <main className="p-6 space-y-6 bg-zinc-50/50 dark:bg-zinc-950/50 min-h-[calc(100vh-110px)]">
          {notice && (
            <div className="flex items-center gap-2 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-800 dark:text-amber-200">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span>{notice}</span>
            </div>
          )}

          {tab === "workspace" && renderWorkspace(ctx)}

          {tab === "routes" && (
            <div className="space-y-4">
              <div className="flex flex-wrap items-center gap-3">
                <div className="relative flex-1 min-w-[240px] max-w-md">
                  <Search className="h-4 w-4 absolute left-2.5 top-2.5 text-muted-foreground" />
                  <Input
                    value={routeSearch}
                    onChange={(e) => setRouteSearch(e.target.value)}
                    placeholder={`Filter all ${moduleRoutes.length} ${config.navTitle} routes...`}
                    className="pl-8 h-9 text-sm"
                  />
                </div>
                <Button
                  size="sm"
                  className="gap-1.5"
                  onClick={() => void runModulePromiseAllSweep()}
                  disabled={sweeping || classification.safeJsonGets.length === 0}
                >
                  {sweeping ? <RefreshCw className="h-3.5 w-3.5 animate-spin" /> : <Zap className="h-3.5 w-3.5" />}
                  {sweeping
                    ? `Sweeping ${sweep?.completed ?? 0}/${classification.safeJsonGets.length}...`
                    : `Run ${classification.safeJsonGets.length} Safe GETs (Promise.all)`}
                </Button>
                <Button variant="outline" size="sm" onClick={() => setExpandedGroups(resourceGroups.map((g) => g.key))}>
                  Expand All
                </Button>
                <Button variant="outline" size="sm" onClick={() => setExpandedGroups([])}>
                  Collapse All
                </Button>
              </div>

              {sweep && (
                <div className="flex flex-wrap items-center gap-3 rounded-lg border bg-card px-4 py-2 text-xs font-mono">
                  <span>
                    Promise.all Sweep: <strong>{sweep.completed}/{sweep.total}</strong>
                  </span>
                  <span className="text-emerald-600 dark:text-emerald-400">2xx={sweep.ok}</span>
                  <span className="text-amber-600 dark:text-amber-400">401/403={sweep.authBlocked}</span>
                  <span className="text-rose-600 dark:text-rose-400">ERR={sweep.failed}</span>
                  <span className="text-muted-foreground">avg={sweep.avgLatencyMs}ms</span>
                  <span className="text-muted-foreground ml-auto font-sans">
                    (Mutating {classification.mutating.length} &amp; parameterized {classification.paramGets.length} run on-demand only)
                  </span>
                </div>
              )}

              <div className="flex flex-wrap gap-1.5">
                <Button
                  size="sm"
                  variant={activeGroup === "all" ? "default" : "outline"}
                  className="h-7 text-xs"
                  onClick={() => setActiveGroup("all")}
                >
                  All ({moduleRoutes.length})
                </Button>
                {resourceGroups.map((g) => (
                  <Button
                    key={g.key}
                    size="sm"
                    variant={activeGroup === g.key ? "default" : "outline"}
                    className="h-7 text-xs"
                    onClick={() => {
                      setActiveGroup(g.key)
                      setExpandedGroups((prev) => (prev.includes(g.key) ? prev : [...prev, g.key]))
                    }}
                  >
                    {g.label} ({g.routes.length})
                  </Button>
                ))}
              </div>

              <div className="space-y-3">
                {filteredGroups.map((g) => {
                  const open =
                    expandedGroups.includes(g.key) || activeGroup !== "all" || routeSearch.trim().length > 0
                  return (
                    <Card key={g.key} className="shadow-sm overflow-hidden">
                      <button
                        onClick={() =>
                          setExpandedGroups((prev) =>
                            prev.includes(g.key) ? prev.filter((k) => k !== g.key) : [...prev, g.key]
                          )
                        }
                        className="w-full flex items-center justify-between px-4 py-3 text-left hover:bg-muted/40 transition-colors"
                      >
                        <div className="flex items-center gap-2">
                          {open ? (
                            <ChevronDown className="h-4 w-4 text-muted-foreground" />
                          ) : (
                            <ChevronRight className="h-4 w-4 text-muted-foreground" />
                          )}
                          <span className="font-semibold text-sm">{g.label}</span>
                          <Badge variant="secondary" className="font-mono text-[10px]">
                            {g.routes.length}
                          </Badge>
                        </div>
                        <div className="hidden sm:flex gap-3 text-[11px] font-mono text-muted-foreground">
                          <span className="text-emerald-600 dark:text-emerald-400">GET {g.get}</span>
                          <span className="text-indigo-600 dark:text-indigo-400">POST {g.post}</span>
                          <span className="text-amber-600 dark:text-amber-400">UPD {g.patch}</span>
                          <span className="text-rose-600 dark:text-rose-400">DEL {g.del}</span>
                        </div>
                      </button>
                      {open && (
                        <div className="border-t divide-y">
                          {g.routes.map((r, idx) => (
                            <div
                              key={`${r.method}-${r.path}-${idx}`}
                              className="flex flex-wrap items-center justify-between gap-2 px-4 py-2.5 text-xs hover:bg-muted/30"
                            >
                              <div className="flex items-center gap-2.5 min-w-0 flex-1">
                                <span
                                  className={cn(
                                    "text-[10px] font-mono font-bold px-1.5 py-0.5 rounded border shrink-0 w-14 text-center",
                                    METHOD_COLORS[r.method] || ""
                                  )}
                                >
                                  {r.method}
                                </span>
                                <code className="font-mono text-xs truncate">{r.path}</code>
                              </div>
                              <div className="flex items-center gap-3 shrink-0">
                                {(() => {
                                  const outcome = sweep?.outcomes[`${r.method}:${r.path}`]
                                  if (!outcome) return null
                                  return (
                                    <Badge
                                      variant="outline"
                                      className={cn(
                                        "font-mono text-[10px]",
                                        outcome.ok
                                          ? "border-emerald-500/40 text-emerald-600 dark:text-emerald-400"
                                          : outcome.status === 401 || outcome.status === 403
                                            ? "border-amber-500/40 text-amber-600 dark:text-amber-400"
                                            : "border-rose-500/40 text-rose-600 dark:text-rose-400"
                                      )}
                                    >
                                      {outcome.status || "ERR"} · {outcome.latencyMs}ms
                                    </Badge>
                                  )
                                })()}
                                <span className="hidden md:inline font-mono text-[11px] text-muted-foreground">
                                  {r.handler}
                                </span>
                                <Badge variant="outline" className="font-mono text-[10px]">
                                  {r.permission}
                                </Badge>
                                <Button
                                  size="sm"
                                  variant="secondary"
                                  className="h-7 px-2.5 text-[11px] gap-1"
                                  onClick={() => invokeRoute(r.method, r.path)}
                                >
                                  <Play className="h-3 w-3" /> Invoke
                                </Button>
                              </div>
                            </div>
                          ))}
                        </div>
                      )}
                    </Card>
                  )
                })}
                {filteredGroups.length === 0 && (
                  <Card className="p-8 text-center text-sm text-muted-foreground">
                    No routes matched your filter.
                  </Card>
                )}
              </div>
            </div>
          )}

          {tab === "workbench" && (
            <HandlerWorkbench
              key={`${config.slug}-${selectedEntryKey || workbenchSearch || "default"}`}
              auth={auth}
              allowedDomains={config.domains}
              initialEntryKey={selectedEntryKey}
              initialSearch={workbenchSearch}
            />
          )}

          {tab === "docs" && (
            <div className="space-y-6">
              <Card className="shadow-sm">
                <CardHeader className="flex flex-row items-center justify-between">
                  <div>
                    <CardTitle>{config.navTitle} HTTP Verb &amp; Sub-Resource Parity</CardTitle>
                    <CardDescription>
                      Covers <code>{config.domains.join(", ")}</code> — {moduleRoutes.length} of{" "}
                      {TOTAL_PLATFORM_ROUTES} routes ({classification.safeJsonGets.length} safe JSON GET ·{" "}
                      {classification.binaryGets.length} binary · {classification.paramGets.length} {"{id}"} GET ·{" "}
                      {classification.mutating.length} mutating).
                    </CardDescription>
                  </div>
                  <Button variant="outline" size="sm" className="gap-1.5" asChild>
                    <Link href={config.docUrl}>
                      Reference Docs <ExternalLink className="h-3.5 w-3.5" />
                    </Link>
                  </Button>
                </CardHeader>
                <CardContent>
                  <div className="overflow-x-auto rounded-md border">
                    <table className="w-full text-sm">
                      <thead className="bg-muted/60 text-xs uppercase">
                        <tr>
                          <th className="px-4 py-2.5 text-left">Sub-Resource</th>
                          <th className="px-4 py-2.5 text-right">Total</th>
                          <th className="px-4 py-2.5 text-right">GET</th>
                          <th className="px-4 py-2.5 text-right">POST</th>
                          <th className="px-4 py-2.5 text-right">PATCH/PUT</th>
                          <th className="px-4 py-2.5 text-right">DELETE</th>
                          <th className="px-4 py-2.5 text-left">Action</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y font-mono text-xs">
                        {resourceGroups.map((g) => (
                          <tr key={g.key} className="hover:bg-muted/30">
                            <td className="px-4 py-2.5 font-sans font-medium">{g.label}</td>
                            <td className="px-4 py-2.5 text-right">{g.routes.length}</td>
                            <td className="px-4 py-2.5 text-right text-emerald-600">{g.get}</td>
                            <td className="px-4 py-2.5 text-right text-indigo-600">{g.post}</td>
                            <td className="px-4 py-2.5 text-right text-amber-600">{g.patch}</td>
                            <td className="px-4 py-2.5 text-right text-rose-600">{g.del}</td>
                            <td className="px-4 py-2.5 font-sans">
                              <button
                                className="text-indigo-600 dark:text-indigo-400 hover:underline"
                                onClick={() => openGroup(g.key)}
                              >
                                Explore Routes →
                              </button>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </CardContent>
              </Card>

              <PlatformTallyBar currentSlug={config.slug} />
            </div>
          )}

          {tab === "workspace" && <PlatformTallyBar currentSlug={config.slug} compact />}
        </main>
      </div>
    </div>
  )
}

/** Displays how all 10 modular sidebar pages sum cleanly to 661 total Analytics routes. */
export function PlatformTallyBar({ currentSlug, compact = false }: { currentSlug?: string; compact?: boolean }) {
  const sum = ANALYTICS_MODULES.reduce((acc, m) => acc + m.badgeCount, 0)
  return (
    <Card className={cn("shadow-sm", compact && "bg-card/60")}>
      <CardHeader className="pb-2 flex flex-row items-center justify-between gap-2">
        <div>
          <CardTitle className={compact ? "text-xs font-medium text-muted-foreground uppercase tracking-wide" : "text-base"}>
            Platform Route Tally: {sum} / {TOTAL_PLATFORM_ROUTES} Routes Accounted For
          </CardTitle>
          {!compact && (
            <CardDescription>
              Every one of the 10 Analytics sidebar pages encapsulates a disjoint slice that sums to 661.
            </CardDescription>
          )}
        </div>
        <Link href="/analytics/handlers">
          <Badge variant="outline" className="font-mono text-[10px] hover:bg-accent cursor-pointer">
            Explore all {TOTAL_PLATFORM_ROUTES}
          </Badge>
        </Link>
      </CardHeader>
      <CardContent className="flex flex-wrap gap-1.5">
        {ANALYTICS_MODULES.map((m) => (
          <Link key={m.slug} href={m.href}>
            <Badge
              variant={m.slug === currentSlug ? "default" : "outline"}
              className="gap-1.5 py-0.5 px-2 text-[11px] font-normal cursor-pointer hover:opacity-90"
            >
              <span>{m.navTitle}</span>
              <span className="font-mono text-[10px] opacity-80">{m.badgeCount}</span>
            </Badge>
          </Link>
        ))}
      </CardContent>
    </Card>
  )
}
