"use client"

import { useEffect, useMemo, useState } from "react"
import Link from "next/link"
import { Search, Play, ExternalLink, Clock, CheckCircle2, AlertTriangle, Code2, Table2 } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import catalogData from "@/lib/analytics-catalog.json"
import {
  type AnalyticsAuthConfig,
  type AnalyticsCatalogEntry,
  type ApiCallResult,
  invokeAnalyticsRoute,
} from "@/lib/analytics-api"

const ALL_ENTRIES = catalogData as AnalyticsCatalogEntry[]

const METHOD_COLORS: Record<string, string> = {
  GET: "bg-emerald-500/15 text-emerald-700 dark:text-emerald-300 border-emerald-500/30",
  POST: "bg-indigo-500/15 text-indigo-700 dark:text-indigo-300 border-indigo-500/30",
  PATCH: "bg-amber-500/15 text-amber-700 dark:text-amber-300 border-amber-500/30",
  PUT: "bg-sky-500/15 text-sky-700 dark:text-sky-300 border-sky-500/30",
  DELETE: "bg-rose-500/15 text-rose-700 dark:text-rose-300 border-rose-500/30",
}

export function HandlerWorkbench({
  auth,
  initialDomain = "all",
  allowedDomains,
  initialSearch = "",
  initialEntryKey,
}: {
  auth: AnalyticsAuthConfig
  initialDomain?: string
  allowedDomains?: string[]
  initialSearch?: string
  initialEntryKey?: string
}) {
  const baseEntries = useMemo(() => {
    if (!allowedDomains || allowedDomains.length === 0) return ALL_ENTRIES
    return ALL_ENTRIES.filter((e) => allowedDomains.includes(e.domain))
  }, [allowedDomains])

  const initialEntry = useMemo(() => {
    if (initialEntryKey) {
      const found = baseEntries.find((e) => `${e.method}:${e.path}` === initialEntryKey)
      if (found) return found
    }
    if (initialDomain !== "all") {
      const found = baseEntries.find((e) => e.domain === initialDomain)
      if (found) return found
    }
    return baseEntries[0] || ALL_ENTRIES[0]
  }, [baseEntries, initialDomain, initialEntryKey])

  const [search, setSearch] = useState(initialSearch)
  const [domain, setDomain] = useState(allowedDomains && allowedDomains.length === 1 ? allowedDomains[0] : initialDomain)
  const [method, setMethod] = useState("ALL")
  const [crud, setCrud] = useState("ALL")
  const [selected, setSelected] = useState<AnalyticsCatalogEntry>(initialEntry)
  const [paramValues, setParamValues] = useState<Record<string, string>>({})
  const [queryStr, setQueryStr] = useState("")
  const [bodyText, setBodyText] = useState<string>(
    initialEntry?.sampleBody ? JSON.stringify(initialEntry.sampleBody, null, 2) : ""
  )
  const [running, setRunning] = useState(false)
  const [result, setResult] = useState<ApiCallResult | null>(null)
  const [viewMode, setViewMode] = useState<"json" | "table">("json")

  useEffect(() => {
    setResult(null)
  }, [auth.token, auth.mode, auth.directBaseUrl])

  const domains = useMemo(() => {
    const counts: Record<string, number> = {}
    baseEntries.forEach((e) => {
      counts[e.domain] = (counts[e.domain] || 0) + 1
    })
    return Object.entries(counts).sort((a, b) => a[0].localeCompare(b[0]))
  }, [baseEntries])

  const filtered = useMemo(() => {
    const q = search.trim().toLowerCase()
    return baseEntries.filter((e) => {
      if (domain !== "all" && e.domain !== domain) return false
      if (method !== "ALL" && e.method !== method) return false
      if (crud !== "ALL" && e.crud !== crud) return false
      if (!q) return true
      return (
        e.path.toLowerCase().includes(q) ||
        e.handler.toLowerCase().includes(q) ||
        e.domain.toLowerCase().includes(q) ||
        e.permission.toLowerCase().includes(q)
      )
    })
  }, [baseEntries, search, domain, method, crud])

  function selectEntry(entry: AnalyticsCatalogEntry) {
    setSelected(entry)
    setParamValues({})
    setBodyText(entry.sampleBody ? JSON.stringify(entry.sampleBody, null, 2) : "")
    setResult(null)
  }

  async function runSelected() {
    setRunning(true)
    let resolvedPath = selected.path
    for (const p of selected.params) {
      resolvedPath = resolvedPath.replace(`{${p}}`, encodeURIComponent(paramValues[p] || "REPLACE_ID"))
    }
    const query: Record<string, string> = {}
    if (queryStr.trim()) {
      new URLSearchParams(queryStr.replace(/^\?/, "")).forEach((v, k) => {
        query[k] = v
      })
    }
    let parsedBody: unknown = undefined
    if (!["GET", "DELETE"].includes(selected.method) && bodyText.trim()) {
      try {
        parsedBody = JSON.parse(bodyText)
      } catch {
        setResult({
          ok: false,
          status: 0,
          latencyMs: 0,
          requestId: null,
          url: resolvedPath,
          data: null,
          error: "Invalid JSON in request body",
        })
        setRunning(false)
        return
      }
    }
    const res = await invokeAnalyticsRoute({
      method: selected.method,
      path: resolvedPath,
      query,
      body: parsedBody,
      auth,
    })
    setResult(res)
    setRunning(false)
  }

  const tableRows = useMemo(() => {
    const d = result?.data as Record<string, unknown> | unknown[] | null
    if (!d) return []
    if (Array.isArray(d)) return d.slice(0, 50)
    if (typeof d === "object") {
      for (const key of ["items", "data", "events", "rows", "quotas", "results"]) {
        const val = (d as Record<string, unknown>)[key]
        if (Array.isArray(val)) return val.slice(0, 50)
      }
    }
    return []
  }, [result])

  return (
    <div className="grid gap-4 lg:grid-cols-12">
      {/* Left: Filterable 661-route catalog */}
      <Card className="lg:col-span-5 shadow-sm flex flex-col max-h-[760px]">
        <CardHeader className="pb-3 space-y-3">
          <div className="flex items-center justify-between">
            <div>
              <CardTitle className="text-base">
                {allowedDomains && allowedDomains.length > 0
                  ? `${baseEntries.length} Module Routes`
                  : `All ${baseEntries.length} Handler Routes`}
              </CardTitle>
              <CardDescription>Showing {filtered.length} across {domains.length} domain{domains.length === 1 ? "" : "s"}</CardDescription>
            </div>
            <Badge variant="outline" className="font-mono text-xs">{baseEntries.length} wired</Badge>
          </div>
          <div className="relative">
            <Search className="h-4 w-4 absolute left-2.5 top-2.5 text-muted-foreground" />
            <Input
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder="Filter path, handler, or scope..."
              className="pl-8 h-9 text-sm"
            />
          </div>
          <div className="grid grid-cols-3 gap-2">
            <select
              value={domain}
              onChange={(e) => setDomain(e.target.value)}
              className="h-8 rounded-md border bg-background px-2 text-xs"
            >
              <option value="all">All Domains</option>
              {domains.map(([d, c]) => (
                <option key={d} value={d}>{d} ({c})</option>
              ))}
            </select>
            <select
              value={method}
              onChange={(e) => setMethod(e.target.value)}
              className="h-8 rounded-md border bg-background px-2 text-xs"
            >
              <option value="ALL">All Methods</option>
              <option value="GET">GET</option>
              <option value="POST">POST</option>
              <option value="PATCH">PATCH</option>
              <option value="PUT">PUT</option>
              <option value="DELETE">DELETE</option>
            </select>
            <select
              value={crud}
              onChange={(e) => setCrud(e.target.value)}
              className="h-8 rounded-md border bg-background px-2 text-xs"
            >
              <option value="ALL">All Ops</option>
              <option value="list">List</option>
              <option value="read">Read</option>
              <option value="create">Create</option>
              <option value="update">Update</option>
              <option value="delete">Delete</option>
              <option value="action">Action</option>
            </select>
          </div>
        </CardHeader>
        <CardContent className="flex-1 overflow-y-auto divide-y p-0">
          {filtered.map((entry, idx) => {
            const active =
              selected.domain === entry.domain &&
              selected.method === entry.method &&
              selected.path === entry.path
            return (
              <button
                key={`${entry.domain}-${entry.method}-${entry.path}-${idx}`}
                onClick={() => selectEntry(entry)}
                className={`w-full text-left px-4 py-2.5 transition-colors hover:bg-muted/60 ${
                  active ? "bg-indigo-500/10 border-l-2 border-l-indigo-500" : ""
                }`}
              >
                <div className="flex items-center gap-2">
                  <span className={`text-[10px] font-mono font-bold px-1.5 py-0.5 rounded border ${METHOD_COLORS[entry.method] || ""}`}>
                    {entry.method}
                  </span>
                  <span className="font-mono text-xs truncate">{entry.path}</span>
                </div>
                <div className="flex items-center justify-between mt-1 text-[11px] text-muted-foreground">
                  <span className="truncate">{entry.handler}</span>
                  <span className="font-mono ml-2 shrink-0">{entry.permission}</span>
                </div>
              </button>
            )
          })}
        </CardContent>
      </Card>

      {/* Right: Live invocation console */}
      <Card className="lg:col-span-7 shadow-sm flex flex-col">
        <CardHeader className="pb-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <span className={`text-xs font-mono font-bold px-2 py-0.5 rounded border ${METHOD_COLORS[selected.method] || ""}`}>
                {selected.method}
              </span>
              <code className="text-sm font-semibold">{selected.path}</code>
            </div>
            <Link
              href={selected.docUrl}
              className="inline-flex items-center gap-1 text-xs text-indigo-600 dark:text-indigo-400 hover:underline"
            >
              Docs ({selected.domain}) <ExternalLink className="h-3 w-3" />
            </Link>
          </div>
          <div className="flex flex-wrap items-center gap-3 text-xs text-muted-foreground pt-1">
            <span>Handler: <code className="text-foreground">{selected.handler}</code></span>
            <span>Scope: <code className="text-foreground">{selected.permission}</code></span>
            <span className="inline-flex items-center gap-1.5">Op: <Badge variant="secondary" className="text-[10px]">{selected.crud}</Badge></span>
          </div>
        </CardHeader>

        <CardContent className="space-y-4">
          {selected.params.length > 0 && (
            <div className="grid gap-2 sm:grid-cols-2">
              {selected.params.map((p) => (
                <div key={p} className="space-y-1">
                  <label className="text-[11px] font-mono text-muted-foreground">Path param: {`{${p}}`}</label>
                  <Input
                    value={paramValues[p] || ""}
                    onChange={(e) => setParamValues((prev) => ({ ...prev, [p]: e.target.value }))}
                    placeholder={`Enter ${p}`}
                    className="h-8 font-mono text-xs"
                  />
                </div>
              ))}
            </div>
          )}

          <div className="space-y-1">
            <label className="text-[11px] font-mono text-muted-foreground">Query string (optional, e.g. limit=20&amp;metric=revenue)</label>
            <Input
              value={queryStr}
              onChange={(e) => setQueryStr(e.target.value)}
              placeholder="limit=20&offset=0"
              className="h-8 font-mono text-xs"
            />
          </div>

          {!["GET", "DELETE"].includes(selected.method) && (
            <div className="space-y-1">
              <label className="text-[11px] font-mono text-muted-foreground">Request Body (JSON)</label>
              <textarea
                value={bodyText}
                onChange={(e) => setBodyText(e.target.value)}
                rows={7}
                className="w-full rounded-md border bg-muted/30 p-2.5 font-mono text-xs focus:outline-none focus:ring-2 focus:ring-indigo-500"
              />
            </div>
          )}

          <div className="flex items-center gap-3">
            <Button onClick={runSelected} disabled={running} className="gap-2">
              <Play className="h-4 w-4" />
              {running ? "Invoking..." : `Invoke ${selected.method}`}
            </Button>
            {result && (
              <div className="flex flex-wrap items-center gap-2 text-xs">
                <span className={`inline-flex items-center gap-1 px-2 py-0.5 rounded font-mono font-semibold ${result.ok ? "bg-emerald-500/15 text-emerald-600" : "bg-rose-500/15 text-rose-600"}`}>
                  {result.ok ? <CheckCircle2 className="h-3.5 w-3.5" /> : <AlertTriangle className="h-3.5 w-3.5" />}
                  HTTP {result.status || "ERR"}
                </span>
                <span className="inline-flex items-center gap-1 text-muted-foreground font-mono">
                  <Clock className="h-3.5 w-3.5" /> {result.latencyMs}ms
                </span>
                {result.requestId && (
                  <span className="text-muted-foreground font-mono">req={result.requestId}</span>
                )}
              </div>
            )}
          </div>

          {result && (
            <div className="space-y-2">
              <div className="flex items-center justify-between text-xs">
                <span className="font-mono text-muted-foreground truncate">{result.url}</span>
                {tableRows.length > 0 && (
                  <div className="flex gap-1">
                    <Button size="sm" variant={viewMode === "json" ? "default" : "outline"} className="h-6 px-2 text-[11px] gap-1" onClick={() => setViewMode("json")}>
                      <Code2 className="h-3 w-3" /> JSON
                    </Button>
                    <Button size="sm" variant={viewMode === "table" ? "default" : "outline"} className="h-6 px-2 text-[11px] gap-1" onClick={() => setViewMode("table")}>
                      <Table2 className="h-3 w-3" /> Table ({tableRows.length})
                    </Button>
                  </div>
                )}
              </div>
              {result.error && (
                <div className="rounded-md border border-rose-500/40 bg-rose-500/10 px-3 py-2 text-xs text-rose-600 dark:text-rose-300">
                  {result.error}
                </div>
              )}
              {viewMode === "table" && tableRows.length > 0 ? (
                <div className="overflow-auto max-h-[320px] rounded-md border">
                  <table className="w-full text-xs">
                    <thead className="bg-muted/60 sticky top-0">
                      <tr>
                        {Object.keys((tableRows[0] as Record<string, unknown>) || {}).slice(0, 6).map((k) => (
                          <th key={k} className="px-2 py-1.5 text-left font-mono font-medium">{k}</th>
                        ))}
                      </tr>
                    </thead>
                    <tbody className="divide-y">
                      {tableRows.map((row, rIdx) => (
                        <tr key={rIdx} className="hover:bg-muted/30">
                          {Object.keys((tableRows[0] as Record<string, unknown>) || {}).slice(0, 6).map((k) => (
                            <td key={k} className="px-2 py-1.5 font-mono truncate max-w-[180px]">
                              {typeof (row as Record<string, unknown>)[k] === "object"
                                ? JSON.stringify((row as Record<string, unknown>)[k])
                                : String((row as Record<string, unknown>)[k] ?? "")}
                            </td>
                          ))}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              ) : (
                <pre className="rounded-md border bg-slate-950 text-slate-100 p-3 text-xs font-mono overflow-auto max-h-[340px]">
                  {JSON.stringify(result.data, null, 2) ?? "null"}
                </pre>
              )}
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  )
}
