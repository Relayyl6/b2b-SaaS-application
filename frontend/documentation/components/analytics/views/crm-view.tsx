"use client"

import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  QuickActionLauncher,
  ResourceCompositionChart,
  StageFlowStrip,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const CRM_PROBES: ModuleProbeDef[] = [
  { id: "accounts", path: "/api/v1/crm/accounts" },
  { id: "leads", path: "/api/v1/crm/leads" },
  { id: "net_terms", path: "/api/v1/crm/net-terms" },
  { id: "wallets", path: "/api/v1/crm/wallets" },
  { id: "contracts", path: "/api/v1/crm/contracts/alerts" },
  { id: "churn", path: "/api/v1/crm/churn/predictions" },
  { id: "csat", path: "/api/v1/crm/csat/results" },
  { id: "reps", path: "/api/v1/crm/reps/next-actions" },
  { id: "abm", path: "/api/v1/crm/abm/campaigns" },
]

export function CrmModuleView() {
  const config = getAnalyticsModule("crm")!
  return (
    <ModuleShell
      config={config}
      probes={CRM_PROBES}
      workspaceLabel="CRM Workspace & Pipeline"
      renderWorkspace={(ctx) => {
        const gCount = (k: string) => ctx.resourceGroups.find((g) => g.key === k)?.routes.length ?? 0
        return (
          <div className="space-y-6">
            {/* B2B Customer Lifecycle Funnel */}
            <StageFlowStrip
              title="B2B Account & Revenue Lifecycle (78 CRM Routes)"
              description="Click any lifecycle stage to browse and invoke its tenant-isolated CRM endpoints"
              onSelect={ctx.openGroup}
              stages={[
                { key: "leads", label: "Leads & Scoring", count: gCount("leads"), caption: `${ctx.data.leads?.count ?? 0} live leads · AI scoring` },
                { key: "abm", label: "ABM Campaigns", count: gCount("abm"), caption: `${ctx.data.abm?.count ?? 0} active ABM plays` },
                { key: "accounts", label: "Accounts & Hierarchy", count: gCount("accounts"), caption: `${ctx.data.accounts?.count ?? 0} accounts · spend rollups` },
                { key: "net-terms", label: "Net Terms", count: gCount("net-terms"), caption: `${ctx.data.net_terms?.count ?? 0} credit policies` },
                { key: "wallets", label: "Wallets & Rebates", count: gCount("wallets"), caption: `${ctx.data.wallets?.count ?? 0} credit wallets` },
                { key: "contracts", label: "Contracts & Renewals", count: gCount("contracts"), caption: `${ctx.data.contracts?.count ?? 0} renewal alerts` },
              ]}
            />

            {/* Split Sales Operations + CRM Route Breakdown */}
            <div className="grid gap-6 lg:grid-cols-12">
              <div className="lg:col-span-7 grid gap-4 sm:grid-cols-2">
                <LiveDataTable
                  title="Rep Next-Best Actions"
                  endpoint="GET /api/v1/crm/reps/next-actions"
                  rows={ctx.data.reps?.rows || []}
                  onInspect={() => ctx.invokeRoute("GET", "/api/v1/crm/reps/next-actions")}
                />
                <LiveDataTable
                  title="Contract Alerts"
                  endpoint="GET /api/v1/crm/contracts/alerts"
                  rows={ctx.data.contracts?.rows || []}
                  onInspect={() => ctx.invokeRoute("GET", "/api/v1/crm/contracts/alerts")}
                />
                <LiveDataTable
                  title="Churn Risk Predictions"
                  endpoint="GET /api/v1/crm/churn/predictions"
                  rows={ctx.data.churn?.rows || []}
                  onInspect={() => ctx.invokeRoute("GET", "/api/v1/crm/churn/predictions")}
                />
                <LiveDataTable
                  title="CSAT Results"
                  endpoint="GET /api/v1/crm/csat/results"
                  rows={ctx.data.csat?.rows || []}
                  onInspect={() => ctx.invokeRoute("GET", "/api/v1/crm/csat/results")}
                />
              </div>

              <div className="lg:col-span-5 space-y-4">
                <ResourceCompositionChart
                  title="CRM Capability Mix (12 Groups)"
                  description="Accounts, Contracts, Leads, Net Terms, Wallets, ABM, Reps, Churn & CSAT"
                  groups={ctx.resourceGroups}
                  height={310}
                  onSelectGroup={ctx.openGroup}
                />
                <Card className="shadow-sm">
                  <CardHeader className="pb-2">
                    <CardTitle className="text-sm">Credit &amp; Sync Snapshot</CardTitle>
                    <CardDescription className="text-xs">Live tenant-scoped counts across commercial CRM records</CardDescription>
                  </CardHeader>
                  <CardContent className="grid grid-cols-3 gap-2 text-center">
                    {[
                      ["Accounts", ctx.data.accounts?.count ?? 0],
                      ["Leads", ctx.data.leads?.count ?? 0],
                      ["Wallets", ctx.data.wallets?.count ?? 0],
                    ].map(([label, val]) => (
                      <div key={String(label)} className="rounded-md border p-2">
                        <div className="text-[11px] text-muted-foreground">{label}</div>
                        <div className="text-lg font-bold tabular-nums">{val}</div>
                      </div>
                    ))}
                  </CardContent>
                </Card>
              </div>
            </div>

            <QuickActionLauncher
              title="CRM AI & Sync Actions"
              description="Run predictive scoring, credit adjustments, wallet rebates, and external CRM sync"
              onInvoke={ctx.invokeRoute}
              actions={[
                { label: "Score Lead (AI)", method: "POST", path: "/api/v1/crm/intelligence/score-lead", note: "Predictive conversion score" },
                { label: "Predict Churn", method: "POST", path: "/api/v1/crm/churn/predict", note: "Flag at-risk accounts" },
                { label: "Recover Cart", method: "POST", path: "/api/v1/crm/cart/recover", note: "Launch abandoned-cart outreach" },
                { label: "Trigger CRM Sync", method: "POST", path: "/api/v1/crm/sync/trigger", note: "Sync HubSpot/Salesforce state" },
              ]}
            />

            <div className="space-y-2">
              <h2 className="text-base font-semibold">Live CRM Accounts &amp; Leads CRUD</h2>
              <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
            </div>
          </div>
        )
      }}
    />
  )
}
