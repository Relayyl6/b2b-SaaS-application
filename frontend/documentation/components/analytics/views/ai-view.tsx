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

const AI_PROBES: ModuleProbeDef[] = [
  { id: "pricing_rules", path: "/api/v1/ai/pricing/rules" },
  { id: "volume_rules", path: "/api/v1/ai/pricing/volume-rules" },
  { id: "demand", path: "/api/v1/ai/demand-forecasts" },
  { id: "inventory_fc", path: "/api/v1/ai/inventory-forecasts" },
  { id: "churn", path: "/api/v1/ai/churn-assessments" },
  { id: "twins", path: "/api/v1/ai/digital-twin/simulations" },
  { id: "bots", path: "/api/v1/ai/procurement/bots" },
  { id: "support", path: "/api/v1/ai/support/categories" },
]

export function AiModuleView() {
  const config = getAnalyticsModule("ai")!
  return (
    <ModuleShell
      config={config}
      probes={AI_PROBES}
      workspaceLabel="ML Control Room"
      renderWorkspace={(ctx) => (
        <div className="space-y-6">
          {/* ML Engine Status Grid */}
          <Card className="shadow-sm">
            <CardHeader className="pb-3 flex flex-row items-center justify-between">
              <div>
                <CardTitle className="text-base">Autonomous AI &amp; ML Engines (82 Routes)</CardTitle>
                <CardDescription>POST-heavy inference surface — pricing, forecasting, digital twins, triage &amp; procurement</CardDescription>
              </div>
              <Badge variant="outline" className="font-mono text-xs">
                POST {ctx.resourceGroups.reduce((a, g) => a + g.post, 0)} / GET {ctx.resourceGroups.reduce((a, g) => a + g.get, 0)}
              </Badge>
            </CardHeader>
            <CardContent className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
              {[
                ["Dynamic Pricing Rules", ctx.data.pricing_rules?.count ?? 0, "pricing"],
                ["Volume Pricing Rules", ctx.data.volume_rules?.count ?? 0, "pricing"],
                ["Demand Forecasts", ctx.data.demand?.count ?? 0, "demand-forecasts"],
                ["Inventory Forecasts", ctx.data.inventory_fc?.count ?? 0, "inventory-forecasts"],
                ["Churn Assessments", ctx.data.churn?.count ?? 0, "churn-assessments"],
                ["Digital Twin Runs", ctx.data.twins?.count ?? 0, "digital-twin"],
                ["Procurement Bots", ctx.data.bots?.count ?? 0, "procurement"],
                ["Support Categories", ctx.data.support?.count ?? 0, "support"],
              ].map(([label, val, grp]) => (
                <button
                  key={String(label)}
                  onClick={() => ctx.openGroup(String(grp))}
                  className="flex items-center justify-between rounded-lg border p-3 text-left hover:bg-muted/60 hover:border-violet-500/40 transition-colors"
                >
                  <div>
                    <div className="text-xs font-medium">{label}</div>
                    <div className="text-[10px] font-mono text-muted-foreground mt-0.5">{grp}</div>
                  </div>
                  <span className="text-lg font-bold tabular-nums">{val}</span>
                </button>
              ))}
            </CardContent>
          </Card>

          {/* Inference Console */}
          <QuickActionLauncher
            title="Live Inference Console"
            description="Invoke AI scoring, dynamic price computation, semantic search, and support routing"
            onInvoke={ctx.invokeRoute}
            actions={[
              { label: "Compute Dynamic Price", method: "POST", path: "/api/v1/ai/pricing/compute", note: "Non-compounding margin check" },
              { label: "Semantic Search", method: "GET", path: "/api/v1/ai/search/semantic", note: "pgvector cosine retrieval" },
              { label: "Digital Twin Sim", method: "GET", path: "/api/v1/ai/digital-twin/simulations", note: "Supply shock simulations" },
              { label: "Support Analytics", method: "GET", path: "/api/v1/ai/support/analytics", note: "Triage & SLA metrics" },
            ]}
          />

          {/* Live AI Tables + Verb Chart */}
          <div className="grid gap-6 lg:grid-cols-12">
            <div className="lg:col-span-7 grid gap-4">
              <LiveDataTable
                title="Demand Forecasts"
                endpoint="GET /api/v1/ai/demand-forecasts"
                rows={ctx.data.demand?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/ai/demand-forecasts")}
              />
              <LiveDataTable
                title="Autonomous Procurement Bots"
                endpoint="GET /api/v1/ai/procurement/bots"
                rows={ctx.data.bots?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/ai/procurement/bots")}
              />
              <LiveDataTable
                title="Digital Twin Simulations"
                endpoint="GET /api/v1/ai/digital-twin/simulations"
                rows={ctx.data.twins?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/ai/digital-twin/simulations")}
              />
            </div>
            <div className="lg:col-span-5 space-y-4">
              <VerbMixDonut
                title="AI Inference vs Read Split"
                description="Higher POST ratio for real-time compute"
                groups={ctx.resourceGroups}
                height={220}
              />
              <ResourceCompositionChart
                title="AI Route Groups"
                description="Click any engine group to inspect endpoints"
                groups={ctx.resourceGroups}
                height={300}
                onSelectGroup={ctx.openGroup}
              />
            </div>
          </div>

          <div className="space-y-2">
            <h2 className="text-base font-semibold">AI Dynamic Pricing Rules CRUD</h2>
            <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
          </div>
        </div>
      )}
    />
  )
}
