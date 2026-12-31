"use client"

import { useEffect, useState } from "react"
import Link from "next/link"
import { RefreshCw, Plus, Trash2, Eye, Pencil, ExternalLink, AlertCircle } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Input } from "@/components/ui/input"
import {
  CURATED_CRUD_RESOURCES,
  type AnalyticsAuthConfig,
  type CrudResourceDef,
  invokeAnalyticsRoute,
} from "@/lib/analytics-api"

function extractList(data: unknown): Record<string, unknown>[] {
  if (!data) return []
  if (Array.isArray(data)) return data as Record<string, unknown>[]
  if (typeof data === "object") {
    const obj = data as Record<string, unknown>
    for (const key of ["items", "data", "events", "rows", "quotas", "results"]) {
      if (Array.isArray(obj[key])) return obj[key] as Record<string, unknown>[]
    }
  }
  return []
}

export function DomainCrudPanel({
  auth,
  filterIds,
}: {
  auth: AnalyticsAuthConfig
  filterIds?: string[]
}) {
  const resources =
    filterIds && filterIds.length > 0
      ? CURATED_CRUD_RESOURCES.filter((r) => filterIds.includes(r.id))
      : CURATED_CRUD_RESOURCES

  const [selectedId, setSelectedId] = useState(resources[0]?.id || CURATED_CRUD_RESOURCES[0].id)
  const resource: CrudResourceDef =
    resources.find((r) => r.id === selectedId) || resources[0] || CURATED_CRUD_RESOURCES[0]

  const [rows, setRows] = useState<Record<string, unknown>[]>([])
  const [loading, setLoading] = useState(false)
  const [statusMsg, setStatusMsg] = useState<{ ok: boolean; text: string } | null>(null)
  const [formState, setFormState] = useState<Record<string, string>>({})
  const [inspected, setInspected] = useState<unknown>(null)
  const [patchId, setPatchId] = useState<string | null>(null)
  const [patchBody, setPatchBody] = useState('{"status":"active"}')

  useEffect(() => {
    const init: Record<string, string> = {}
    resource.fields.forEach((f) => {
      init[f.name] = f.defaultValue || ""
    })
    setFormState(init)
    setRows([])
    setInspected(null)
    setPatchId(null)
    void refresh()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedId, auth.token, auth.mode, auth.directBaseUrl])

  async function refresh() {
    if (!auth.token.trim()) {
      setRows([])
      setLoading(false)
      setStatusMsg({
        ok: false,
        text: "No Bearer token configured. Open Auth in the header and paste a JWT or sk_live_ API key to load live records.",
      })
      return
    }
    setLoading(true)
    setStatusMsg(null)
    const res = await invokeAnalyticsRoute({ method: "GET", path: resource.listPath, auth })
    if (res.ok) {
      const list = extractList(res.data)
      setRows(list)
      setStatusMsg({ ok: true, text: `GET ${resource.listPath} → ${res.status} (${list.length} records, ${res.latencyMs}ms)` })
    } else {
      setRows([])
      setStatusMsg({ ok: false, text: `GET ${resource.listPath} → HTTP ${res.status || "ERR"}: ${res.error}` })
    }
    setLoading(false)
  }

  async function handleCreate() {
    const body: Record<string, unknown> = {}
    for (const f of resource.fields) {
      const raw = formState[f.name] ?? ""
      if (f.type === "number") body[f.name] = Number(raw || 0)
      else if (f.type === "json") {
        try {
          body[f.name] = JSON.parse(raw || "{}")
        } catch {
          setStatusMsg({ ok: false, text: `Invalid JSON in field "${f.label}"` })
          return
        }
      } else {
        body[f.name] = raw
      }
    }
    const res = await invokeAnalyticsRoute({ method: "POST", path: resource.createPath, body, auth })
    if (res.ok) {
      setStatusMsg({ ok: true, text: `POST ${resource.createPath} → ${res.status} (${res.latencyMs}ms)` })
      setInspected(res.data)
      void refresh()
    } else {
      setStatusMsg({ ok: false, text: `POST ${resource.createPath} → HTTP ${res.status || "ERR"}: ${res.error}` })
    }
  }

  async function handleGet(id: string) {
    if (!resource.getPath) return
    const p = resource.getPath.replace("{id}", encodeURIComponent(id))
    const res = await invokeAnalyticsRoute({ method: "GET", path: p, auth })
    setInspected(res.data)
    setStatusMsg({ ok: res.ok, text: `GET ${p} → HTTP ${res.status} (${res.latencyMs}ms)` })
  }

  async function handleUpdate() {
    if (!resource.updatePath || !patchId) return
    let parsed: unknown
    try {
      parsed = JSON.parse(patchBody)
    } catch {
      setStatusMsg({ ok: false, text: "Invalid JSON in PATCH body" })
      return
    }
    const p = resource.updatePath.replace("{id}", encodeURIComponent(patchId))
    const res = await invokeAnalyticsRoute({ method: "PATCH", path: p, body: parsed, auth })
    setStatusMsg({ ok: res.ok, text: `PATCH ${p} → HTTP ${res.status} (${res.latencyMs}ms)` })
    if (res.ok) {
      setInspected(res.data)
      setPatchId(null)
      void refresh()
    }
  }

  async function handleDelete(id: string) {
    if (!resource.deletePath) return
    const p = resource.deletePath.replace("{id}", encodeURIComponent(id))
    const res = await invokeAnalyticsRoute({ method: "DELETE", path: p, auth })
    setStatusMsg({ ok: res.ok, text: `DELETE ${p} → HTTP ${res.status} (${res.latencyMs}ms)` })
    if (res.ok) void refresh()
  }

  const cols = rows.length > 0 ? Object.keys(rows[0]).slice(0, 5) : ["id", "name", "status", "created_at"]

  return (
    <div className="space-y-4">
      {resources.length > 1 && (
        <div className="flex flex-wrap gap-2">
          {resources.map((r) => (
            <Button
              key={r.id}
              size="sm"
              variant={r.id === selectedId ? "default" : "outline"}
              onClick={() => setSelectedId(r.id)}
              className="text-xs"
            >
              {r.label}
            </Button>
          ))}
        </div>
      )}

      <div className="grid gap-4 lg:grid-cols-12">
        {/* Create form */}
        <Card className="lg:col-span-4 shadow-sm">
          <CardHeader className="pb-3">
            <CardTitle className="text-base flex items-center justify-between">
              <span>Create {resource.label}</span>
              <Link href={resource.docUrl} className="text-xs text-indigo-500 inline-flex items-center gap-1 hover:underline">
                Docs <ExternalLink className="h-3 w-3" />
              </Link>
            </CardTitle>
            <CardDescription className="text-xs">{resource.description}</CardDescription>
          </CardHeader>
          <CardContent className="space-y-3">
            {resource.fields.map((f) => (
              <div key={f.name} className="space-y-1">
                <label className="text-xs font-medium">{f.label}</label>
                {f.type === "select" ? (
                  <select
                    value={formState[f.name] || ""}
                    onChange={(e) => setFormState((s) => ({ ...s, [f.name]: e.target.value }))}
                    className="w-full h-9 rounded-md border bg-background px-2 text-sm"
                  >
                    {(f.options || []).map((o) => (
                      <option key={o} value={o}>{o}</option>
                    ))}
                  </select>
                ) : f.type === "json" ? (
                  <textarea
                    value={formState[f.name] || ""}
                    onChange={(e) => setFormState((s) => ({ ...s, [f.name]: e.target.value }))}
                    rows={3}
                    className="w-full rounded-md border bg-muted/30 p-2 font-mono text-xs"
                  />
                ) : (
                  <Input
                    type={f.type === "number" ? "number" : "text"}
                    value={formState[f.name] || ""}
                    placeholder={f.placeholder}
                    onChange={(e) => setFormState((s) => ({ ...s, [f.name]: e.target.value }))}
                    className="h-9 text-sm"
                  />
                )}
              </div>
            ))}
            <Button onClick={handleCreate} className="w-full gap-2">
              <Plus className="h-4 w-4" /> POST {resource.createPath}
            </Button>
          </CardContent>
        </Card>

        {/* Live table + inspect/patch/delete */}
        <Card className="lg:col-span-8 shadow-sm">
          <CardHeader className="pb-3 flex flex-row items-center justify-between">
            <div>
              <CardTitle className="text-base">{resource.label} Records</CardTitle>
              <CardDescription className="font-mono text-xs">{resource.listPath}</CardDescription>
            </div>
            <Button variant="outline" size="sm" onClick={refresh} disabled={loading} className="gap-1.5">
              <RefreshCw className={`h-3.5 w-3.5 ${loading ? "animate-spin" : ""}`} /> Refresh
            </Button>
          </CardHeader>
          <CardContent className="space-y-3">
            {statusMsg && (
              <div className={`flex items-center gap-2 rounded-md border px-3 py-2 text-xs font-mono ${statusMsg.ok ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300" : "border-amber-500/40 bg-amber-500/10 text-amber-700 dark:text-amber-300"}`}>
                {!statusMsg.ok && <AlertCircle className="h-3.5 w-3.5 shrink-0" />}
                <span className="truncate">{statusMsg.text}</span>
              </div>
            )}

            <div className="overflow-x-auto rounded-md border">
              <table className="w-full text-xs">
                <thead className="bg-muted/60">
                  <tr>
                    {cols.map((c) => (
                      <th key={c} className="px-3 py-2 text-left font-mono font-medium">{c}</th>
                    ))}
                    <th className="px-3 py-2 text-right font-medium">Actions</th>
                  </tr>
                </thead>
                <tbody className="divide-y">
                  {rows.length === 0 ? (
                    <tr>
                      <td colSpan={cols.length + 1} className="px-3 py-6 text-center text-muted-foreground">
                        {loading ? "Loading live records..." : "No records returned (or configure a valid Bearer token above)."}
                      </td>
                    </tr>
                  ) : (
                    rows.map((r, i) => {
                      const rid = String(r.id || r.event_id || r.profile_id || r.job_id || i)
                      return (
                        <tr key={rid} className="hover:bg-muted/30">
                          {cols.map((c) => (
                            <td key={c} className="px-3 py-2 font-mono truncate max-w-[160px]">
                              {typeof r[c] === "object" ? JSON.stringify(r[c]) : String(r[c] ?? "")}
                            </td>
                          ))}
                          <td className="px-3 py-2 text-right space-x-1 whitespace-nowrap">
                            {resource.getPath && (
                              <Button size="icon" variant="ghost" className="h-7 w-7" onClick={() => handleGet(rid)} title="GET">
                                <Eye className="h-3.5 w-3.5" />
                              </Button>
                            )}
                            {resource.updatePath && (
                              <Button size="icon" variant="ghost" className="h-7 w-7" onClick={() => setPatchId(rid)} title="PATCH">
                                <Pencil className="h-3.5 w-3.5" />
                              </Button>
                            )}
                            {resource.deletePath && (
                              <Button size="icon" variant="ghost" className="h-7 w-7 text-rose-500" onClick={() => handleDelete(rid)} title="DELETE">
                                <Trash2 className="h-3.5 w-3.5" />
                              </Button>
                            )}
                          </td>
                        </tr>
                      )
                    })
                  )}
                </tbody>
              </table>
            </div>

            {patchId && (
              <div className="rounded-md border p-3 space-y-2 bg-muted/20">
                <div className="text-xs font-mono font-semibold">PATCH {resource.updatePath?.replace("{id}", patchId)}</div>
                <textarea
                  value={patchBody}
                  onChange={(e) => setPatchBody(e.target.value)}
                  rows={3}
                  className="w-full rounded-md border bg-background p-2 font-mono text-xs"
                />
                <div className="flex gap-2">
                  <Button size="sm" onClick={handleUpdate}>Apply Update</Button>
                  <Button size="sm" variant="outline" onClick={() => setPatchId(null)}>Cancel</Button>
                </div>
              </div>
            )}

            {inspected !== null && (
              <pre className="rounded-md border bg-slate-950 text-slate-100 p-3 text-xs font-mono overflow-auto max-h-[240px]">
                {JSON.stringify(inspected, null, 2)}
              </pre>
            )}
          </CardContent>
        </Card>
      </div>
    </div>
  )
}
