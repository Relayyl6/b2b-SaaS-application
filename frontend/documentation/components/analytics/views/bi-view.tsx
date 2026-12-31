"use client"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  QuickActionLauncher,
  ResourceCompositionChart,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const BI_PROBES: ModuleProbeDef[] = [
  { id: "dashboards", path: "/api/v1/analytics/dashboards" },
  { id: "cubes", path: "/api/v1/analytics/cubes" },
  { id: "reports", path: "/api/v1/analytics/reports" },
  { id: "anomalies", path: "/api/v1/analytics/anomalies/active" },
  { id: "rfm", path: "/api/v1/analytics/rfm-clusters" },
  { id: "ltv", path: "/api/v1/analytics/ltv-cohorts" },
  { id: "retention", path: "/api/v1/analytics/retention" },
  { id: "trending", path: "/recommendations/trending" },
]

export function BiModuleView() {
  const config = getAnalyticsModule("bi")!
  return (
    <ModuleShell
      config={config}
      probes={BI_PROBES}
      workspaceLabel="BI Studio & Cohorts"
      renderWorkspace={(ctx) => {
        const gCount = (k: string) => ctx.resourceGroups.find((g) => g.key === k)?.routes.length ?? 0
        return (
          <div className="space-y-6">
            {/* Top: Executive BI Metrics + Core Probes */}
            <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4 xl:grid-cols-8">
              {[
                ["Dashboards", ctx.data.dashboards?.count ?? 0, "analytics/dashboards"],
                ["OLAP Cubes", ctx.data.cubes?.count ?? 0, "analytics/cubes"],
                ["Saved Reports", ctx.data.reports?.count ?? 0, "analytics/reports"],
                ["Active Anomalies", ctx.data.anomalies?.count ?? 0, "anomalies/active"],
                ["RFM Clusters", ctx.data.rfm?.count ?? 0, "rfm-clusters"],
                ["LTV Cohorts", ctx.data.ltv?.count ?? 0, "ltv-cohorts"],
                ["Retention Rows", ctx.data.retention?.count ?? 0, "retention"],
                ["Trending Recs", ctx.data.trending?.count ?? 0, "recommendations"],
              ].map(([label, val, hint]) => (
                <Card key={String(label)} className="shadow-sm">
                  <CardHeader className="pb-1 px-4 pt-3">
                    <CardTitle className="text-[11px] font-medium text-muted-foreground">{label}</CardTitle>
                  </CardHeader>
                  <CardContent className="px-4 pb-3">
                    <div className="text-xl font-bold tabular-nums">{val}</div>
                    <p className="text-[10px] font-mono text-muted-foreground truncate">{hint}</p>
                  </CardContent>
                </Card>
              ))}
            </div>

            {/* Chart Deck: Sub-resource coverage + Verb Mix */}
            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-8">
                <ResourceCompositionChart
                  title="BI Capability Breakdown (111 Routes)"
                  description={`analytics (${gCount("dashboards") ? "incl. dashboards, cubes, RFM, CLV, retention, anomaly detection" : ""}) + reports (2) + recommendations (3) + core probes (4)`}
                  groups={ctx.resourceGroups}
                  height={300}
                  onSelectGroup={ctx.openGroup}
                />
              </div>
              <div className="lg:col-span-4 space-y-4">
                <VerbMixDonut
                  title="BI HTTP Verb Mix"
                  description="Read-heavy analytical surface"
                  groups={ctx.resourceGroups}
                  height={200}
                />
                <Card className="shadow-sm">
                  <CardHeader className="pb-2">
                    <CardTitle className="text-sm">Core Service Probes</CardTitle>
                    <CardDescription className="text-xs">Health &amp; root metric endpoints</CardDescription>
                  </CardHeader>
                  <CardContent className="flex flex-wrap gap-1.5">
                    {[
                      ["GET", "/healthz"],
                      ["GET", "/readyz"],
                      ["GET", "/health"],
                      ["GET", "/"],
                    ].map(([m, p]) => (
                      <button key={p} onClick={() => ctx.invokeRoute(m, p)}>
                        <Badge variant="outline" className="font-mono text-[10px] hover:bg-accent cursor-pointer">
                          {m} {p}
                        </Badge>
                      </button>
                    ))}
                  </CardContent>
                </Card>
              </div>
            </div>

            {/* Anomaly & Cohort Radar Tables */}
            <div className="grid gap-6 lg:grid-cols-2">
              <LiveDataTable
                title="Active Anomalies Radar"
                endpoint="GET /api/v1/analytics/anomalies/active"
                rows={ctx.data.anomalies?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/analytics/anomalies/active")}
              />
              <LiveDataTable
                title="RFM Clusters"
                endpoint="GET /api/v1/analytics/rfm-clusters"
                rows={ctx.data.rfm?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/analytics/rfm-clusters")}
              />
              <LiveDataTable
                title="LTV Cohorts"
                endpoint="GET /api/v1/analytics/ltv-cohorts"
                rows={ctx.data.ltv?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/analytics/ltv-cohorts")}
              />
              <LiveDataTable
                title="Trending Recommendations"
                endpoint="GET /recommendations/trending"
                rows={ctx.data.trending?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/recommendations/trending")}
              />
            </div>

            <QuickActionLauncher
              title="BI Quick Operations"
              description="Jump straight into high-value BI, reporting & recommendation handlers"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Generate Report", method: "POST", path: "/reports", note: "Export financial/executive report" },
                { label: "Create OLAP Cube", method: "POST", path: "/api/v1/analytics/cubes", note: "Define custom multi-dim cube" },
                { label: "Zero-Copy Query", method: "GET", path: "/api/v1/analytics/query/zero-copy", note: "Direct warehouse readout" },
                { label: "Recommendation Feed", method: "GET", path: "/recommendations/feed", note: "Personalized tenant feed" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Dashboards CRUD Manager</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
