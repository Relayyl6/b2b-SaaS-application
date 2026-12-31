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

const CATALOG_PROBES: ModuleProbeDef[] = [
  { id: "assets", path: "/api/v1/catalog/3d-assets" },
  { id: "renders", path: "/api/v1/catalog/neural-renders" },
  { id: "tags", path: "/api/v1/catalog/tag-rules" },
  { id: "search", path: "/api/v1/catalog/search-configs" },
  { id: "cross", path: "/api/v1/catalog/cross-sell-rules" },
  { id: "indices", path: "/api/v1/catalog/personalized-indices" },
  { id: "partitioning", path: "/api/v1/catalog/partitioning" },
]

export function CatalogModuleView() {
  const config = getAnalyticsModule("catalog")!
  return (
    <ModuleShell
      config={config}
      probes={CATALOG_PROBES}
      workspaceLabel="3D Assets & Search Lab"
      renderWorkspace={(ctx) => {
        const gCount = (k: string) => ctx.resourceGroups.find((g) => g.key === k)?.routes.length ?? 0
        return (
          <div className="space-y-6">
            {/* Asset & Enrichment Pipeline */}
            <StageFlowStrip
              title="3D Asset, Neural Render & Search Enrichment Pipeline (55 Routes)"
              description="Click any stage to browse SSRF-guarded CAD, NeRF/render, tagging, cross-sell & index endpoints"
              onSelect={ctx.openGroup}
              stages={[
                { key: "3d-assets", label: "3D CAD Assets", count: gCount("3d-assets"), caption: `${ctx.data.assets?.count ?? 0} assets · SSRF-guarded URLs` },
                { key: "neural-renders", label: "Neural Renders", count: gCount("neural-renders"), caption: `${ctx.data.renders?.count ?? 0} render jobs` },
                { key: "tag-rules", label: "Tag & Cross-Sell Rules", count: gCount("tag-rules") + gCount("cross-sells"), caption: `${ctx.data.tags?.count ?? 0} tags · ${ctx.data.cross?.count ?? 0} bundles` },
                { key: "search-configs", label: "Search & Personalized Index", count: gCount("search-configs") + gCount("personalized-indices") + gCount("partitioning"), caption: `${ctx.data.indices?.count ?? 0} indices` },
              ]}
            />

            {/* Asset & Render Tables */}
            <div className="grid gap-6 lg:grid-cols-2">
              <LiveDataTable
                title="3D CAD Assets"
                endpoint="GET /api/v1/catalog/3d-assets"
                rows={ctx.data.assets?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/catalog/3d-assets")}
              />
              <LiveDataTable
                title="Neural Renders"
                endpoint="GET /api/v1/catalog/neural-renders"
                rows={ctx.data.renders?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/catalog/neural-renders")}
              />
              <LiveDataTable
                title="Tag Rules"
                endpoint="GET /api/v1/catalog/tag-rules"
                rows={ctx.data.tags?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/catalog/tag-rules")}
              />
              <LiveDataTable
                title="Cross-Sell Rules"
                endpoint="GET /api/v1/catalog/cross-sell-rules"
                rows={ctx.data.cross?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/catalog/cross-sell-rules")}
              />
            </div>

            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-8">
                <ResourceCompositionChart
                  title="Catalog Route Coverage (55 Routes)"
                  description="3D Assets, Neural Renders, Tag Rules, Search, Cross-Sells, Personalized Indices & Partitioning"
                  groups={ctx.resourceGroups}
                  height={260}
                  onSelectGroup={ctx.openGroup}
                />
              </div>
              <div className="lg:col-span-4">
                <VerbMixDonut
                  title="Catalog Verb Mix"
                  description="Asset actions + CRUD"
                  groups={ctx.resourceGroups}
                  height={260}
                />
              </div>
            </div>

            <QuickActionLauncher
              title="Catalog Intelligence Actions"
              description="Manage personalized search indices, partitions, and legacy asset aliases"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Personalized Indices", method: "GET", path: "/api/v1/catalog/personalized-indices", note: "Tenant-scoped ranking indices" },
                { label: "Partitioning Config", method: "GET", path: "/api/v1/catalog/partitioning", note: "Catalog shard layout" },
                { label: "Search Configs", method: "GET", path: "/api/v1/catalog/search-configs", note: "Facet & boost weights" },
                { label: "3D Asset List Alias", method: "GET", path: "/api/v1/catalog/3d-asset/list", note: "Legacy read compatibility" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Live Catalog 3D Assets CRUD</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
