"use client"

import { ShieldCheck } from "lucide-react"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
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

const COMMERCE_PROBES: ModuleProbeDef[] = [
  { id: "rfqs", path: "/api/v1/commerce/rfqs", query: { limit: 25 } },
  { id: "quotes", path: "/api/v1/commerce/quotes" },
  { id: "orders", path: "/api/v1/commerce/orders" },
  { id: "inventory", path: "/api/v1/commerce/inventory/forecast" },
  { id: "txns", path: "/api/v1/commerce/transactions" },
  { id: "tax", path: "/api/v1/commerce/tax/rules" },
  { id: "ledger", path: "/api/v1/commerce/finance/ledger/entries" },
]

export function CommerceModuleView() {
  const config = getAnalyticsModule("commerce")!
  return (
    <ModuleShell
      config={config}
      probes={COMMERCE_PROBES}
      workspaceLabel="Procurement & RFQ Desk"
      renderWorkspace={(ctx) => {
        const gCount = (k: string) => ctx.resourceGroups.find((g) => g.key === k)?.routes.length ?? 0
        return (
          <div className="space-y-6">
            {/* Interactive B2B RFQ-to-Ledger State Machine */}
            <StageFlowStrip
              title="B2B Procurement & RFQ-to-Ledger Workflow (68 Routes)"
              description="Click any workflow stage to jump straight to its state-machine routes"
              onSelect={ctx.openGroup}
              stages={[
                { key: "rfqs", label: "RFQ Draft & Approval", count: gCount("rfqs"), caption: `${ctx.data.rfqs?.count ?? 0} RFQs · submit/approve/reject` },
                { key: "quotes", label: "Quote Negotiation", count: gCount("quotes"), caption: `${ctx.data.quotes?.count ?? 0} quotes · accept/counter` },
                { key: "orders", label: "B2B & Blanket Orders", count: gCount("orders") + gCount("blanket-orders"), caption: `${ctx.data.orders?.count ?? 0} orders · replenishment` },
                { key: "tax", label: "Tax & Sagas", count: gCount("tax") + gCount("sagas"), caption: `${ctx.data.tax?.count ?? 0} tax rules · orchestration` },
                { key: "finance", label: "Finance & Ledger", count: gCount("finance") + gCount("transactions"), caption: `${ctx.data.ledger?.count ?? 0} ledger entries` },
              ]}
            />

            {/* Separation-of-duties notice */}
            <Card className="border-emerald-500/30 bg-emerald-500/5 shadow-sm">
              <CardHeader className="py-3 flex flex-row items-center gap-3">
                <ShieldCheck className="h-5 w-5 text-emerald-600 shrink-0" />
                <div>
                  <CardTitle className="text-sm">RFQ Separation-of-Duties Enforced Server-Side</CardTitle>
                  <CardDescription className="text-xs">
                    Creators cannot self-approve their own RFQs; every transition is logged with tenant_id into <code>rfq_audit_logs</code> under FORCE RLS.
                  </CardDescription>
                </div>
              </CardHeader>
            </Card>

            {/* Operations Deck */}
            <div className="grid gap-6 lg:grid-cols-2">
              <LiveDataTable
                title="Open RFQs"
                endpoint="GET /api/v1/commerce/rfqs"
                rows={ctx.data.rfqs?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/commerce/rfqs")}
              />
              <LiveDataTable
                title="Quotes"
                endpoint="GET /api/v1/commerce/quotes"
                rows={ctx.data.quotes?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/commerce/quotes")}
              />
              <LiveDataTable
                title="Finance Ledger Entries"
                endpoint="GET /api/v1/commerce/finance/ledger/entries"
                rows={ctx.data.ledger?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/commerce/finance/ledger/entries")}
              />
              <LiveDataTable
                title="Tax Rules"
                endpoint="GET /api/v1/commerce/tax/rules"
                rows={ctx.data.tax?.rows || []}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/commerce/tax/rules")}
              />
            </div>

            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-8">
                <ResourceCompositionChart
                  title="Commerce Route Groups (68 Routes)"
                  description="RFQs, Orders, Quotes, Tax, Inventory, Finance, Sagas & Contracts"
                  groups={ctx.resourceGroups}
                  height={260}
                  onSelectGroup={ctx.openGroup}
                />
              </div>
              <div className="lg:col-span-4">
                <VerbMixDonut
                  title="Commerce Verb Mix"
                  description="Approval actions + CRUD"
                  groups={ctx.resourceGroups}
                  height={260}
                />
              </div>
            </div>

            <QuickActionLauncher
              title="Procurement & Finance Shortcuts"
              description="Jump into high-frequency B2B commerce operations"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Inventory Forecast", method: "GET", path: "/api/v1/commerce/inventory/forecast", note: "Replenishment demand view" },
                { label: "Order Replenishments", method: "GET", path: "/api/v1/commerce/orders/replenishments", note: "Scheduled re-order queue" },
                { label: "Price Contracts", method: "GET", path: "/api/v1/commerce/contracts/price", note: "Negotiated B2B price tiers" },
                { label: "Transactions Log", method: "GET", path: "/api/v1/commerce/transactions", note: "Tenant-scoped payment refs" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Live RFQs &amp; Commerce Orders CRUD</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
