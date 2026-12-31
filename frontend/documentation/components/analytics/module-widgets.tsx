"use client"

import { Play, ArrowRight } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import {
  ResponsiveContainer,
  BarChart,
  Bar,
  XAxis,
  YAxis,
  CartesianGrid,
  Tooltip,
  PieChart,
  Pie,
  Cell,
} from "recharts"
import { cn } from "@/lib/utils"
import type { ResourceGroup } from "@/components/analytics/module-shell"

export const CHART_COLORS = ["#6366f1", "#10b981", "#f59e0b", "#ef4444", "#8b5cf6", "#0ea5e9"]

/** Compact live-data table bound directly to a backend GET probe. */
export function LiveDataTable({
  title,
  endpoint,
  rows,
  emptyText = "Connect a Bearer token via Auth to load live RLS-scoped records.",
  maxRows = 6,
  maxCols = 4,
  onInspect,
}: {
  title: string
  endpoint: string
  rows: Record<string, unknown>[]
  emptyText?: string
  maxRows?: number
  maxCols?: number
  onInspect?: () => void
}) {
  const cols = rows.length > 0 ? Object.keys(rows[0]).slice(0, maxCols) : ["id", "name", "status", "created_at"]
  return (
    <Card className="shadow-sm flex flex-col">
      <CardHeader className="pb-2 flex flex-row items-start justify-between gap-2">
        <div className="min-w-0">
          <CardTitle className="text-sm font-semibold">{title}</CardTitle>
          <CardDescription className="font-mono text-[11px] truncate">{endpoint}</CardDescription>
        </div>
        <div className="flex items-center gap-1.5 shrink-0">
          <Badge variant="secondary" className="font-mono text-[10px]">
            {rows.length}
          </Badge>
          {onInspect && (
            <Button size="sm" variant="ghost" className="h-6 px-2 text-[11px] gap-1" onClick={onInspect}>
              <Play className="h-3 w-3" /> Invoke
            </Button>
          )}
        </div>
      </CardHeader>
      <CardContent className="flex-1">
        <div className="overflow-x-auto rounded-md border">
          <table className="w-full text-xs">
            <thead className="bg-muted/60">
              <tr>
                {cols.map((c) => (
                  <th key={c} className="px-2.5 py-1.5 text-left font-mono font-medium whitespace-nowrap">
                    {c}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="divide-y">
              {rows.length === 0 ? (
                <tr>
                  <td colSpan={cols.length} className="px-3 py-5 text-center text-muted-foreground">
                    {emptyText}
                  </td>
                </tr>
              ) : (
                rows.slice(0, maxRows).map((r, i) => (
                  <tr key={i} className="hover:bg-muted/30">
                    {cols.map((c) => (
                      <td key={c} className="px-2.5 py-1.5 font-mono truncate max-w-[160px]">
                        {typeof r[c] === "object" ? JSON.stringify(r[c]) : String(r[c] ?? "—")}
                      </td>
                    ))}
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </CardContent>
    </Card>
  )
}

/** Stacked GET/POST/UPD/DEL breakdown chart over a module's sub-resource groups. */
export function ResourceCompositionChart({
  title,
  description,
  groups,
  height = 240,
  onSelectGroup,
}: {
  title: string
  description: string
  groups: ResourceGroup[]
  height?: number
  onSelectGroup?: (key: string) => void
}) {
  const data = groups.slice(0, 12).map((g) => ({
    key: g.key,
    name: g.label,
    GET: g.get,
    POST: g.post,
    UPD: g.patch,
    DEL: g.del,
  }))
  return (
    <Card className="shadow-sm">
      <CardHeader className="pb-2">
        <CardTitle className="text-sm font-semibold">{title}</CardTitle>
        <CardDescription className="text-xs">{description}</CardDescription>
      </CardHeader>
      <CardContent style={{ height }}>
        <ResponsiveContainer width="100%" height="100%">
          <BarChart data={data} layout="vertical" margin={{ left: 8, right: 12 }}>
            <CartesianGrid strokeDasharray="3 3" horizontal={false} />
            <XAxis type="number" tick={{ fontSize: 10 }} />
            <YAxis dataKey="name" type="category" width={105} tick={{ fontSize: 10 }} interval={0} />
            <Tooltip />
            <Bar
              dataKey="GET"
              stackId="a"
              fill="#10b981"
              className="cursor-pointer"
              onClick={(d) => {
                const k = (d as unknown as { payload?: { key?: string } })?.payload?.key
                if (k && onSelectGroup) onSelectGroup(k)
              }}
            />
            <Bar
              dataKey="POST"
              stackId="a"
              fill="#6366f1"
              className="cursor-pointer"
              onClick={(d) => {
                const k = (d as unknown as { payload?: { key?: string } })?.payload?.key
                if (k && onSelectGroup) onSelectGroup(k)
              }}
            />
            <Bar dataKey="UPD" stackId="a" fill="#f59e0b" />
            <Bar dataKey="DEL" stackId="a" fill="#ef4444" radius={[0, 3, 3, 0]} />
          </BarChart>
        </ResponsiveContainer>
      </CardContent>
    </Card>
  )
}

/** Donut chart of HTTP verbs for a module. */
export function VerbMixDonut({
  title,
  description,
  groups,
  height = 220,
}: {
  title: string
  description: string
  groups: ResourceGroup[]
  height?: number
}) {
  const totals = [
    { name: "GET", value: groups.reduce((a, g) => a + g.get, 0), color: "#10b981" },
    { name: "POST", value: groups.reduce((a, g) => a + g.post, 0), color: "#6366f1" },
    { name: "PATCH/PUT", value: groups.reduce((a, g) => a + g.patch, 0), color: "#f59e0b" },
    { name: "DELETE", value: groups.reduce((a, g) => a + g.del, 0), color: "#ef4444" },
  ].filter((t) => t.value > 0)

  return (
    <Card className="shadow-sm">
      <CardHeader className="pb-2">
        <CardTitle className="text-sm font-semibold">{title}</CardTitle>
        <CardDescription className="text-xs">{description}</CardDescription>
      </CardHeader>
      <CardContent className="flex items-center gap-4" style={{ height }}>
        <div className="flex-1 h-full min-w-[140px]">
          <ResponsiveContainer width="100%" height="100%">
            <PieChart>
              <Pie data={totals} dataKey="value" nameKey="name" innerRadius={46} outerRadius={72} paddingAngle={3}>
                {totals.map((entry, idx) => (
                  <Cell key={idx} fill={entry.color} />
                ))}
              </Pie>
              <Tooltip />
            </PieChart>
          </ResponsiveContainer>
        </div>
        <div className="space-y-1.5 text-xs font-mono pr-2">
          {totals.map((t) => (
            <div key={t.name} className="flex items-center justify-between gap-4">
              <span className="flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded-full" style={{ background: t.color }} />
                {t.name}
              </span>
              <span className="font-semibold">{t.value}</span>
            </div>
          ))}
        </div>
      </CardContent>
    </Card>
  )
}

/** Interactive horizontal pipeline/state-machine strip linking straight to route groups. */
export function StageFlowStrip({
  title,
  description,
  stages,
  onSelect,
}: {
  title: string
  description: string
  stages: { key: string; label: string; count: number; caption: string; accentClass?: string }[]
  onSelect: (key: string) => void
}) {
  return (
    <Card className="shadow-sm">
      <CardHeader className="pb-3">
        <CardTitle className="text-sm font-semibold">{title}</CardTitle>
        <CardDescription className="text-xs">{description}</CardDescription>
      </CardHeader>
      <CardContent>
        <div className="flex flex-col md:flex-row items-stretch gap-2">
          {stages.map((s, idx) => (
            <div key={s.key} className="flex-1 flex items-center gap-2">
              <button
                onClick={() => onSelect(s.key)}
                className={cn(
                  "flex-1 h-full rounded-lg border p-3 text-left transition-colors hover:bg-muted/60 hover:border-indigo-500/40",
                  s.accentClass
                )}
              >
                <div className="flex items-center justify-between gap-2">
                  <span className="text-xs font-semibold truncate">{s.label}</span>
                  <Badge variant="secondary" className="font-mono text-[10px]">
                    {s.count}
                  </Badge>
                </div>
                <p className="text-[11px] text-muted-foreground mt-1 line-clamp-2">{s.caption}</p>
              </button>
              {idx < stages.length - 1 && (
                <ArrowRight className="h-4 w-4 text-muted-foreground shrink-0 hidden md:block" />
              )}
            </div>
          ))}
        </div>
      </CardContent>
    </Card>
  )
}

/** Action button grid invoking specific real endpoints in the Live Workbench. */
export function QuickActionLauncher({
  title,
  description,
  actions,
  onInvoke,
}: {
  title: string
  description: string
  actions: { label: string; method: string; path: string; note: string }[]
  onInvoke: (method: string, path: string) => void
}) {
  return (
    <Card className="shadow-sm">
      <CardHeader className="pb-2">
        <CardTitle className="text-sm font-semibold">{title}</CardTitle>
        <CardDescription className="text-xs">{description}</CardDescription>
      </CardHeader>
      <CardContent className="grid gap-2 sm:grid-cols-2 lg:grid-cols-4">
        {actions.map((a) => (
          <button
            key={`${a.method}-${a.path}`}
            onClick={() => onInvoke(a.method, a.path)}
            className="rounded-md border p-2.5 text-left hover:bg-muted/60 hover:border-indigo-500/40 transition-colors"
          >
            <div className="flex items-center justify-between gap-1">
              <span className="text-xs font-medium truncate">{a.label}</span>
              <Badge variant="outline" className="font-mono text-[9px] px-1.5 py-0">
                {a.method}
              </Badge>
            </div>
            <div className="font-mono text-[10px] text-muted-foreground truncate mt-1">{a.path}</div>
            <div className="text-[10px] text-muted-foreground mt-0.5 truncate">{a.note}</div>
          </button>
        ))}
      </CardContent>
    </Card>
  )
}
