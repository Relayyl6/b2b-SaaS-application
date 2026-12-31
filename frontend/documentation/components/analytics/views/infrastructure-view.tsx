"use client"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import { SupplyNetworkMap } from "@/components/analytics/supply-network-map"
import {
  LiveDataTable,
  QuickActionLauncher,
  ResourceCompositionChart,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const INFRA_PROBES: ModuleProbeDef[] = [
  { id: "warehouses", path: "/api/v1/infrastructure/warehouses" },
  { id: "functions", path: "/api/v1/infrastructure/compute/functions" },
  { id: "shards", path: "/api/v1/infrastructure/shards" },
  { id: "quotas", path: "/api/v1/infrastructure/quotas/current" },
  { id: "outbox", path: "/api/v1/infrastructure/outbox/jobs" },
  { id: "cdc", path: "/api/v1/infrastructure/cdc/configs" },
  { id: "tuning", path: "/api/v1/infrastructure/db/tuning-recommendations" },
  { id: "iot", path: "/api/v1/infrastructure/iot/devices" },
]

export function InfrastructureModuleView() {
  const config = getAnalyticsModule("infrastructure")!
  return (
    <ModuleShell
      config={config}
      probes={INFRA_PROBES}
      workspaceLabel="SRE & Geo Topology"
      renderWorkspace={(ctx) => {
        const whRows = (ctx.data.warehouses?.rows || []) as {
          name: string
          latitude?: number | null
          longitude?: number | null
          region?: string
        }[]
        return (
          <div className="space-y-6">
            {/* Live OpenStreetMap Geo Topology + Infrastructure Counters */}
            <div className="grid gap-6 lg:grid-cols-12">
              <Card className="lg:col-span-8 shadow-sm">
                <CardHeader className="pb-2">
                  <CardTitle className="text-base">PostGIS Warehouse &amp; Region Topology (OpenStreetMap)</CardTitle>
                  <CardDescription>
                    Live coordinates from <code>GET /api/v1/infrastructure/warehouses</code> rendered with dark/light Leaflet tiles (no API key required)
                  </CardDescription>
                </CardHeader>
                <CardContent>
                  <SupplyNetworkMap
                    countryRows={[]}
                    warehouses={whRows}
                    onSelectRegion={() => ctx.openGroup("warehouses")}
                  />
                </CardContent>
              </Card>

              <div className="lg:col-span-4 grid grid-cols-2 gap-3 content-start">
                {[
                  ["Warehouses", ctx.data.warehouses?.count ?? 0, "warehouses"],
                  ["Compute Fn", ctx.data.functions?.count ?? 0, "compute"],
                  ["DB Shards", ctx.data.shards?.count ?? 0, "shards"],
                  ["Outbox Jobs", ctx.data.outbox?.count ?? 0, "outbox"],
                  ["CDC Configs", ctx.data.cdc?.count ?? 0, "cdc"],
                  ["DB Tuning", ctx.data.tuning?.count ?? 0, "db"],
                  ["IoT Devices", ctx.data.iot?.count ?? 0, "iot"],
                  ["Quotas", ctx.data.quotas?.count ?? 0, "quotas"],
                ].map(([label, val, grp]) => (
                  <button key={String(label)} onClick={() => ctx.openGroup(String(grp))} className="text-left">
                    <Card className="shadow-sm hover:border-indigo-500/40 transition-colors h-full">
                      <CardHeader className="pb-1 px-3 pt-3">
                        <CardTitle className="text-[11px] font-medium text-muted-foreground">{label}</CardTitle>
                      </CardHeader>
                      <CardContent className="px-3 pb-3">
                        <div className="text-xl font-bold tabular-nums">{val}</div>
                      </CardContent>
                    </Card>
                  </button>
                ))}
              </div>
            </div>

            {/* Watchlist Tables */}
            <div className="grid gap-6 lg:grid-cols-2">
              <LiveDataTable
                title="DB Tuning Recommendations"
                endpoint="GET /api/v1/infrastructure/db/tuning-recommendations"
                rows={ctx.data.tuning?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/infrastructure/db/tuning-recommendations")}
              />
              <LiveDataTable
                title="Transactional Outbox Jobs"
                endpoint="GET /api/v1/infrastructure/outbox/jobs"
                rows={ctx.data.outbox?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/infrastructure/outbox/jobs")}
              />
              <LiveDataTable
                title="CDC Configs"
                endpoint="GET /api/v1/infrastructure/cdc/configs"
                rows={ctx.data.cdc?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/infrastructure/cdc/configs")}
              />
              <LiveDataTable
                title="Compute Functions"
                endpoint="GET /api/v1/infrastructure/compute/functions"
                rows={ctx.data.functions?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/infrastructure/compute/functions")}
              />
            </div>

            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-8">
                <ResourceCompositionChart
                  title="Infrastructure Route Groups (56 Routes)"
                  description="CDC, Replication, IoT, DB Tuning, Compute, Warehouses, Quotas, Outbox, Edge & Ingest"
                  groups={ctx.resourceGroups}
                  height={260}
                  onSelectGroup={ctx.openGroup}
                />
              </div>
              <div className="lg:col-span-4">
                <VerbMixDonut
                  title="Infra Verb Mix"
                  description="Monitor-heavy SRE surface"
                  groups={ctx.resourceGroups}
                  height={260}
                />
              </div>
            </div>

            <QuickActionLauncher
              title="SRE Diagnostics"
              description="Inspect outbox lag, CDC status, edge sync, and replication state"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Outbox Metrics", method: "GET", path: "/api/v1/infrastructure/outbox/metrics", note: "Pending/failed delivery counts" },
                { label: "CDC Status", method: "GET", path: "/api/v1/infrastructure/cdc/status", note: "WAL/slot replication health" },
                { label: "Edge Sync Jobs", method: "GET", path: "/api/v1/infrastructure/edge/sync/jobs", note: "Regional CDN/cache sync" },
                { label: "Replication Configs", method: "GET", path: "/api/v1/infrastructure/replication/configs", note: "Multi-region failover rules" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Live Warehouses &amp; Regions CRUD</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
