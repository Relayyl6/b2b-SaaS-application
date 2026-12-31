"use client"

import { useCallback, useEffect, useMemo, useState } from "react"
import Link from "next/link"
import { AlertCircle, RefreshCw, Zap } from "lucide-react"
import { Sidebar } from "@/components/sidebar"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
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
  type SweepSummary,
  getRouteClassification,
  runPromiseAllSweep,
} from "@/lib/analytics-modules"
import { AnalyticsAuthHeader } from "@/components/analytics/analytics-auth-header"
import { HandlerWorkbench } from "@/components/analytics/handler-workbench"

const ALL_ROUTES = catalogData as AnalyticsCatalogEntry[]

export default function AnalyticsAllHandlersPage() {
  const { isOpen } = useSidebar()
  const [auth, setAuth] = useState<AnalyticsAuthConfig>({
    mode: "proxy",
    directBaseUrl: "http://localhost:3007",
    token: "",
  })
  const [health, setHealth] = useState<{ ok: boolean; label: string }>({ ok: false, label: "Not checked" })
  const [loading, setLoading] = useState(false)
  const [notice, setNotice] = useState<string | null>(null)
  const [sweep, setSweep] = useState<SweepSummary | null>(null)
  const [sweeping, setSweeping] = useState(false)

  const classification = useMemo(() => getRouteClassification(), [])
  const moduleSum = useMemo(() => ANALYTICS_MODULES.reduce((a, m) => a + m.badgeCount, 0), [])

  const checkHealth = useCallback(async (cfg: AnalyticsAuthConfig) => {
    setLoading(true)
    const r = await invokeAnalyticsRoute({ method: "GET", path: "/readyz", auth: cfg })
    setHealth(
      r.ok
        ? { ok: true, label: `READY (${r.latencyMs}ms)` }
        : { ok: false, label: r.status ? `HTTP ${r.status}` : "Backend offline" }
    )
    setLoading(false)
  }, [])

  useEffect(() => {
    const cfg = loadAuthConfig()
    setAuth(cfg)
    void checkHealth(cfg)
  }, [checkHealth])

  function handleSaveConnect() {
    setSweep(null)
    saveAuthConfig(auth)
    setNotice(null)
    void checkHealth(auth)
  }

  function handleSignOut() {
    const cleared: AnalyticsAuthConfig = { ...auth, token: "" }
    setAuth(cleared)
    saveAuthConfig(cleared)
    setSweep(null)
    setNotice("Signed out and cleared all in-memory tenant data.")
  }

  async function handleGlobalSweep() {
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
      onProgress: (s) => setSweep(s),
    })
    setSweeping(false)
  }

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <AnalyticsAuthHeader
          title={`All ${ALL_ROUTES.length} Analytics Handlers`}
          subtitle={`Verified ${moduleSum}/${ALL_ROUTES.length} tally across 10 modules & 14 backend domains · Promise.all async sweep`}
          breadcrumb="Analytics"
          health={health}
          auth={auth}
          onAuthChange={setAuth}
          onSaveConnect={handleSaveConnect}
          onSignOut={handleSignOut}
          onSync={() => void checkHealth(auth)}
          loading={loading}
        />

        <main className="p-6 space-y-6 bg-zinc-50/50 dark:bg-zinc-950/50 min-h-[calc(100vh-64px)]">
          {notice && (
            <div className="flex items-center gap-2 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-800 dark:text-amber-200">
              <AlertCircle className="h-4 w-4 shrink-0" />
              <span>{notice}</span>
            </div>
          )}

          {/* Global 661 Route Classification + Promise.all Async Sweep */}
          <Card className="shadow-sm">
            <CardHeader className="pb-3 flex flex-wrap flex-row items-center justify-between gap-3">
              <div>
                <CardTitle className="text-base">
                  661-Route Verification &amp; Asynchronous <code>Promise.all</code> Sweep
                </CardTitle>
                <CardDescription className="text-xs">
                  Only parameter-free JSON <code>GET</code> routes run in parallel via <code>Promise.all</code> (waves of 12). Binary downloads, <code>{"{id}"}</code> reads, and mutating routes stay on-demand for safety.
                </CardDescription>
              </div>
              <Button size="sm" className="gap-1.5" onClick={() => void handleGlobalSweep()} disabled={sweeping}>
                {sweeping ? <RefreshCw className="h-3.5 w-3.5 animate-spin" /> : <Zap className="h-3.5 w-3.5" />}
                {sweeping
                  ? `Running ${sweep?.completed ?? 0}/${classification.safeJsonGets.length}...`
                  : `Run All ${classification.safeJsonGets.length} Safe GETs (Promise.all)`}
              </Button>
            </CardHeader>
            <CardContent className="space-y-3">
              <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-5">
                {[
                  ["Catalog Total", classification.total, "unique (method, path)"],
                  ["Safe JSON GETs", classification.safeJsonGets.length, "Promise.all runnable"],
                  ["Binary GETs", classification.binaryGets.length, ".parquet downloads"],
                  ["Parameterized GETs", classification.paramGets.length, "require {id} param"],
                  ["Mutating Routes", classification.mutating.length, "POST/PATCH/PUT/DELETE"],
                ].map(([label, val, sub]) => (
                  <div key={String(label)} className="rounded-lg border p-3">
                    <div className="text-[11px] text-muted-foreground">{label}</div>
                    <div className="text-xl font-bold tabular-nums">{val}</div>
                    <div className="text-[10px] font-mono text-muted-foreground">{sub}</div>
                  </div>
                ))}
              </div>
              {sweep && (
                <div className="space-y-2">
                  <div className="h-2 w-full rounded-full bg-muted overflow-hidden">
                    <div
                      className="h-full bg-indigo-600 transition-all"
                      style={{ width: `${sweep.total > 0 ? Math.round((sweep.completed / sweep.total) * 100) : 0}%` }}
                    />
                  </div>
                  <div className="flex flex-wrap gap-4 text-xs font-mono">
                    <span>
                      Progress: <strong>{sweep.completed}/{sweep.total}</strong>
                    </span>
                    <span className="text-emerald-600 dark:text-emerald-400">2xx OK: {sweep.ok}</span>
                    <span className="text-amber-600 dark:text-amber-400">401/403 Auth: {sweep.authBlocked}</span>
                    <span className="text-rose-600 dark:text-rose-400">Other/ERR: {sweep.failed}</span>
                    <span className="text-muted-foreground">Avg latency: {sweep.avgLatencyMs}ms</span>
                  </div>
                </div>
              )}
            </CardContent>
          </Card>

          {/* Quick jump pills to every modular sub-page */}
          <Card className="shadow-sm">
            <CardHeader className="pb-2">
              <CardTitle className="text-sm">Jump to Dedicated Module Page ({moduleSum} / {ALL_ROUTES.length})</CardTitle>
              <CardDescription className="text-xs">
                Prefer focused views? Open any module below for live KPIs, grouped sub-resources, and CRUD forms.
              </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-wrap gap-2">
              {ANALYTICS_MODULES.map((m) => (
                <Link key={m.slug} href={m.href}>
                  <Badge variant="outline" className="gap-1.5 py-1 px-2.5 hover:bg-accent cursor-pointer">
                    <span>{m.navTitle}</span>
                    <span className="font-mono text-[10px] text-muted-foreground">{m.badgeCount}</span>
                  </Badge>
                </Link>
              ))}
            </CardContent>
          </Card>

          <HandlerWorkbench auth={auth} />
        </main>
      </div>
    </div>
  )
}
