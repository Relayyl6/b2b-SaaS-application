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
  Search,
  Terminal,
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
  type AnalyticsModuleConfig,
  extractListCount,
  extractSubResource,
  formatSubResourceLabel,
} from "@/lib/analytics-modules"
import { AnalyticsAuthHeader } from "@/components/analytics/analytics-auth-header"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import { HandlerWorkbench } from "@/components/analytics/handler-workbench"

const ALL_ROUTES = catalogData as AnalyticsCatalogEntry[]

const METHOD_COLORS: Record<string, string> = {
  GET: "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30",
  POST: "bg-indigo-500/15 text-indigo-700 dark:text-indigo-300 border-indigo-500/30",
  PATCH: "bg-amber-500/15 text-amber-700 dark:text-amber-300 border-amber-500/30",
  PUT: "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30",
  DELETE: "bg-rose-500/15 text-rose-700 dark:text-rose-300 border-rose-500/30",
}

type ModuleTab = "overview" | "routes" | "workbench" | "docs"

export function DomainModuleView({ config }: { config: AnalyticsModuleConfig }) {
  const { isOpen } = useSidebar()
  const [tab, setTab] = useState<ModuleTab>("overview")
  const [auth, setAuth] = useState<AnalyticsAuthConfig>({
    mode: "proxy",
    directBaseUrl: "http://localhost:3007",
    token: "",
  })
  const [health, setHealth] = useState<{ ok: boolean; label: string }>({ ok: false, label: "Not checked" })
  const [loading, setLoading] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)
  const [lastSync, setLastSync] = useState<string | null>(null)
  const [kpiCounts, setKpiCounts] = useState<Record<string, number>>({})
  const [routeSearch, setRouteSearch] = useState("")
  const [activeGroup, setActiveGroup] = useState<string>("all")
  const [expandedGroups, setExpandedGroups] = useState<string[]>([])
  const [selectedEntryKey, setSelectedEntryKey] = useState<string | undefined>(undefined)

  const moduleRoutes = useMemo(
    () => ALL_ROUTES.filter((r) => config.domains.includes(r.domain)),
    [config.domains]
  )

  const resourceGroups = useMemo(() => {
    const map: Record<
      string,
      {
        key: string
        label: string
        routes: AnalyticsCatalogEntry[]
        get: number
        post: number
        patch: number
        del: number
      }
    > = {}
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
    setKpiCounts({})
    setLastSync(null)
  }, [])

  const loadModuleData = useCallback(
    async (cfg: AnalyticsAuthConfig) => {
      // Wipe previous tenant's in-memory KPI counts immediately before fetching.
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
          "Connect a tenant JWT or scoped API key via Auth to load live RLS-isolated records and invoke routes."
        )
        setLoading(false)
        return
      }

      const results = await Promise.all(
        config.kpis.map((kpi) =>
          invokeAnalyticsRoute({ method: "GET", path: kpi.path, query: kpi.query, auth: cfg }).then((res) => ({
            id: kpi.id,
            res,
          }))
        )
      )

      const nextCounts: Record<string, number> = {}
      let anyFailed = false
      for (const { id, res } of results) {
        nextCounts[id] = extractListCount(res)
        if (!res.ok) anyFailed = true
      }
      setKpiCounts(nextCounts)
      if (anyFailed) {
        const firstErr = results.find((x) => !x.res.ok)?.res
        if (firstErr) {
          setNotice(`One or more ${config.navTitle} probes returned HTTP ${firstErr.status || "ERR"}: ${firstErr.error}`)
        }
      }
      setLastSync(new Date().toLocaleTimeString())
      setLoading(false)
    },
    [clearTenantState, config.kpis, config.navTitle]
  )

  useEffect(() => {
    const cfg = loadAuthConfig()
    setAuth(cfg)
    if (cfg.token) void loadModuleData(cfg)
    else {
      void invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg }).then((r) =>
        setHealth(
          r.ok
            ? { ok: true, label: `READY (${r.latencyMs}ms)` }
            : { ok: false, label: r.status ? `HTTP ${r.status}` : "Backend offline" }
        )
      )
    }
  }, [loadModuleData])

  function handleSaveConnect() {
    clearTenantState()
    saveAuthConfig(auth)
    void loadModuleData(auth)
  }

  function handleSignOut() {
    const cleared: AnalyticsAuthConfig = { ...auth, token: "" }
    setAuth(cleared)
    saveAuthConfig(cleared)
    clearTenantState()
    setNotice("Signed out and cleared all in-memory tenant data.")
  }

  function toggleGroup(key: string) {
    setExpandedGroups((prev) => (prev.includes(key) ? prev.filter((k) => k !== key) : [...prev, key]))
  }

  function openGroupInRoutes(key: string) {
    setActiveGroup(key)
    setExpandedGroups((prev) => (prev.includes(key) ? prev : [...prev, key]))
    setTab("routes")
  }

  function invokeInWorkbench(entry: AnalyticsCatalogEntry) {
    setSelectedEntryKey(`${entry.method}:${entry.path}`)
    setTab("workbench")
  }

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <AnalyticsAuthHeader
          title={config.title}
          subtitle={`${moduleRoutes.length} routes · ${resourceGroups.length} resource groups · FORCE RLS tenant-isolated`}
          breadcrumb="Analytics"
          health={health}
          auth={auth}
          onAuthChange={setAuth}
          onSaveConnect={handleSaveConnect}
          onSignOut={handleSignOut}
          onSync={() => void loadModuleData(auth)}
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
                ["overview", "Overview & Live CRUD", Activity],
                ["routes", `Routes by Resource (${moduleRoutes.length})`, FolderKanban],
                ["workbench", "Live Workbench", Terminal],
                ["docs", "Verb Parity & Docs", BookOpen],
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
            {lastSync && <span className="ml-auto text-[11px] font-mono text-muted-foreground shrink-0">Synced {lastSync}</span>}
          </div>
        </AnalyticsAuthHeader>

        <main className="p-6 space-y-6 bg-zinc-50/50 dark:bg-zinc-950/50 min-h-[calc(100vh-110px)]">
          {notice && (
            <div className="flex items-center gap-2 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-800 dark:text-amber-200">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span>{notice}</span>
            </div>
          )}

          {/* Description + highlights strip */}
          <div className="flex flex-wrap items-center justify-between gap-3">
            <p className="text-sm text-muted-foreground max-w-3xl">{config.description}</p>
            <div className="flex flex-wrap gap-1.5">
              {(config.highlights || []).map((h) => (
                <Badge key={h} variant="secondary" className="text-[11px] font-normal">
                  {h}
                </Badge>
              ))}
            </div>
          </div>

          {tab === "overview" && (
            <>
              {/* Live tenant-scoped KPI cards */}
              <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
                {config.kpis.map((kpi) => (
                  <Card key={kpi.id} className="shadow-sm">
                    <CardHeader className="pb-1">
                      <CardTitle className="text-xs font-medium text-muted-foreground">{kpi.label}</CardTitle>
                    </CardHeader>
                    <CardContent>
                      <div className="text-2xl font-bold tabular-nums">{kpiCounts[kpi.id] ?? 0}</div>
                      <p className="text-[11px] font-mono text-muted-foreground mt-1 truncate">{kpi.hint}</p>
                    </CardContent>
                  </Card>
                ))}
              </div>

              {/* Modular sub-resource directory */}
              <Card className="shadow-sm">
                <CardHeader className="pb-3 flex flex-row items-center justify-between">
                  <div>
                    <CardTitle className="text-base">{config.navTitle} Sub-Resources</CardTitle>
                    <CardDescription>
                      Click any capability group to inspect and invoke its tenant-scoped endpoints
                    </CardDescription>
                  </div>
                  <Badge variant="outline" className="font-mono text-xs">
                    {resourceGroups.length} groups · {moduleRoutes.length} routes
                  </Badge>
                </CardHeader>
                <CardContent>
                  <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
                    {resourceGroups.map((g) => (
                      <button
                        key={g.key}
                        onClick={() => openGroupInRoutes(g.key)}
                        className="rounded-lg border bg-card p-3.5 text-left transition-colors hover:bg-muted/60 hover:border-indigo-500/40"
                      >
                        <div className="flex items-center justify-between gap-2">
                          <span className="font-medium text-sm truncate">{g.label}</span>
                          <Badge variant="secondary" className="font-mono text-[10px] shrink-0">
                            {g.routes.length}
                          </Badge>
                        </div>
                        <div className="mt-2 flex flex-wrap gap-2 text-[10px] font-mono text-muted-foreground">
                          <span className="text-emerald-600 dark:text-emerald-400">GET {g.get}</span>
                          <span className="text-indigo-600 dark:text-indigo-400">POST {g.post}</span>
                          <span className="text-amber-600 dark:text-amber-400">UPD {g.patch}</span>
                          <span className="text-rose-600 dark:text-rose-400">DEL {g.del}</span>
                        </div>
                      </button>
                    ))}
                  </div>
                </CardContent>
              </Card>

              {/* Module-scoped CRUD panel */}
              {config.crudResourceIds.length > 0 && (
                <div className="space-y-2">
                  <div className="flex items-center justify-between">
                    <h2 className="text-base font-semibold">Live {config.navTitle} CRUD Manager</h2>
                    <span className="text-[11px] font-mono text-muted-foreground">
                      Enforced server-side via verified JWT/API key + FORCE RLS
                    </span>
                  </div>
                  <DomainCrudPanel key={config.slug} auth={auth} filterIds={config.crudResourceIds} />
                </div>
              )}
            </>
          )}

          {tab === "routes" && (
            <div className="space-y-4">
              {/* Filter bar */}
              <div className="flex flex-wrap items-center gap-3">
                <div className="relative flex-1 min-w-[240px] max-w-md">
                  <Search className="h-4 w-4 absolute left-2.5 top-2.5 text-muted-foreground" />
                  <Input
                    value={routeSearch}
                    onChange={(e) => setRouteSearch(e.target.value)}
                    placeholder={`Filter ${moduleRoutes.length} ${config.navTitle} routes...`}
                    className="pl-8 h-9 text-sm"
                  />
                </div>
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => setExpandedGroups(resourceGroups.map((g) => g.key))}
                >
                  Expand All
                </Button>
                <Button variant="outline" size="sm" onClick={() => setExpandedGroups([])}>
                  Collapse All
                </Button>
              </div>

              {/* Sub-resource filter chips */}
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

              {/* Grouped route accordions */}
              <div className="space-y-3">
                {filteredGroups.map((g) => {
                  const open = expandedGroups.includes(g.key) || activeGroup !== "all" || routeSearch.trim().length > 0
                  return (
                    <Card key={g.key} className="shadow-sm overflow-hidden">
                      <button
                        onClick={() => toggleGroup(g.key)}
                        className="w-full flex items-center justify-between px-4 py-3 text-left hover:bg-muted/40 transition-colors"
                      >
                        <div className="flex items-center gap-2">
                          {open ? <ChevronDown className="h-4 w-4 text-muted-foreground" /> : <ChevronRight className="h-4 w-4 text-muted-foreground" />}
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
                                  onClick={() => invokeInWorkbench(r)}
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
              key={`${config.slug}-${selectedEntryKey || "default"}`}
              auth={auth}
              allowedDomains={config.domains}
              initialEntryKey={selectedEntryKey}
            />
          )}

          {tab === "docs" && (
            <Card className="shadow-sm">
              <CardHeader className="flex flex-row items-center justify-between">
                <div>
                  <CardTitle>{config.navTitle} HTTP Verb &amp; Resource Parity</CardTitle>
                  <CardDescription>
                    Every route registered for <code>{config.domains.join(", ")}</code> mapped to its documentation page.
                  </CardDescription>
                </div>
                <Button variant="outline" size="sm" className="gap-1.5" asChild>
                  <Link href={config.docUrl}>
                    Open Reference Docs <ExternalLink className="h-3.5 w-3.5" />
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
                              onClick={() => openGroupInRoutes(g.key)}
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
          )}
        </main>
      </div>
    </div>
  )
}
