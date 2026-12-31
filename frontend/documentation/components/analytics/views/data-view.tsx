"use client"

import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  QuickActionLauncher,
  ResourceCompositionChart,
  StageFlowStrip,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const DATA_PROBES: ModuleProbeDef[] = [
  { id: "pipelines", path: "/api/v1/data/etl/pipelines" },
  { id: "schemas", path: "/api/v1/data/schemas" },
  { id: "segments", path: "/api/v1/data/segments" },
  { id: "exports", path: "/api/v1/data/datalake/exports" },
  { id: "lineage", path: "/api/v1/data/lineage" },
  { id: "cleanse", path: "/api/v1/data/cleanse/jobs" },
  { id: "quality", path: "/api/v1/data/data-quality/scans" },
  { id: "federated", path: "/api/v1/data/federated-queries" },
]

export function DataModuleView() {
  const config = getAnalyticsModule("data")!
  return (
    <ModuleShell
      config={config}
      probes={DATA_PROBES}
      workspaceLabel="ETL Pipeline & Lineage"
      renderWorkspace={(ctx) => {
        const gCount = (k: string) => ctx.resourceGroups.find((g) => g.key === k)?.routes.length ?? 0
        return (
          <div className="space-y-6">
            {/* Interactive 4-stage Data Engineering Pipeline */}
            <StageFlowStrip
              title="Data Engineering Pipeline Architecture (72 Routes)"
              description="Click any stage to jump straight to that layer's tenant-isolated endpoints"
              onSelect={ctx.openGroup}
              stages={[
                { key: "schemas", label: "1. Ingest & Schemas", count: gCount("schemas") + gCount("events"), caption: `${ctx.data.schemas?.count ?? 0} registered schemas` },
                { key: "cleanse", label: "2. Cleanse & Quality", count: gCount("cleanse") + gCount("data-quality"), caption: `${ctx.data.cleanse?.count ?? 0} cleanse · ${ctx.data.quality?.count ?? 0} DQ scans` },
                { key: "etl", label: "3. ETL & Lineage", count: gCount("etl") + gCount("lineage"), caption: `${ctx.data.pipelines?.count ?? 0} pipelines · ${ctx.data.lineage?.count ?? 0} edges` },
                { key: "datalake", label: "4. Lake, Parquet & Segments", count: gCount("datalake") + gCount("segments") + gCount("exports"), caption: `${ctx.data.exports?.count ?? 0} exports · ${ctx.data.segments?.count ?? 0} segments` },
              ]}
            />

            {/* Live Pipeline & Governance Tables */}
            <div className="grid gap-6 lg:grid-cols-2">
              <LiveDataTable
                title="Data Quality Scans"
                endpoint="GET /api/v1/data/data-quality/scans"
                rows={ctx.data.quality?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/data/data-quality/scans")}
              />
              <LiveDataTable
                title="Lineage Edges"
                endpoint="GET /api/v1/data/lineage"
                rows={ctx.data.lineage?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/data/lineage")}
              />
              <LiveDataTable
                title="Data Lake Exports"
                endpoint="GET /api/v1/data/datalake/exports"
                rows={ctx.data.exports?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/data/datalake/exports")}
              />
              <LiveDataTable
                title="Customer Segments"
                endpoint="GET /api/v1/data/segments"
                rows={ctx.data.segments?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/data/segments")}
              />
            </div>

            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-8">
                <ResourceCompositionChart
                  title="Data Engineering Route Distribution"
                  description="ETL, Events, Lineage, Data Quality, Data Lake, Archive, Cleanse & Federation"
                  groups={ctx.resourceGroups}
                  height={270}
                  onSelectGroup={ctx.openGroup}
                />
              </div>
              <div className="lg:col-span-4">
                <VerbMixDonut
                  title="Data HTTP Verb Mix"
                  description="Across all 72 data routes"
                  groups={ctx.resourceGroups}
                  height={270}
                />
              </div>
            </div>

            <QuickActionLauncher
              title="Parquet, Archive & Federation Actions"
              description="Run ad-hoc warehouse exports, archive sweeps, and schema validation"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Trigger ETL Run", method: "POST", path: "/api/v1/data/etl/run", note: "Execute SSRF-guarded sync" },
                { label: "Download Invoices Parquet", method: "GET", path: "/api/v1/data/downloads/invoices.parquet", note: "Tenant-scoped Parquet export" },
                { label: "Federated Queries", method: "GET", path: "/api/v1/data/federated-queries", note: "Cross-store read definitions" },
                { label: "Archive Jobs", method: "GET", path: "/api/v1/data/archive/jobs", note: "Cold-storage retention jobs" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Live Data ETL Pipelines CRUD</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
