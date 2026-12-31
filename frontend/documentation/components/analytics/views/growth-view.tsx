"use client"

import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  QuickActionLauncher,
  ResourceCompositionChart,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const GROWTH_PROBES: ModuleProbeDef[] = [
  { id: "campaigns", path: "/api/v1/growth/campaigns" },
  { id: "loyalty", path: "/api/v1/growth/loyalty/tiers" },
  { id: "promotions", path: "/api/v1/growth/promotions" },
  { id: "referrals", path: "/api/v1/growth/referrals" },
  { id: "affiliates", path: "/api/v1/growth/affiliates" },
  { id: "affiliate_ledger", path: "/api/v1/growth/affiliates/ledger" },
  { id: "churn_scores", path: "/api/v1/growth/churn-scores" },
  { id: "subscriptions", path: "/api/v1/growth/subscriptions" },
]

export function GrowthModuleView() {
  const config = getAnalyticsModule("growth")!
  return (
    <ModuleShell
      config={config}
      probes={GROWTH_PROBES}
      workspaceLabel="Campaigns & Retention Studio"
      renderWorkspace={(ctx) => (
        <div className="space-y-6">
          {/* Top Growth Program Counters */}
          <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4 xl:grid-cols-8">
            {[
              ["Campaigns", ctx.data.campaigns?.count ?? 0, "campaigns"],
              ["Loyalty Tiers", ctx.data.loyalty?.count ?? 0, "loyalty"],
              ["Promotions", ctx.data.promotions?.count ?? 0, "promotions"],
              ["Subscriptions", ctx.data.subscriptions?.count ?? 0, "subscriptions"],
              ["Referrals", ctx.data.referrals?.count ?? 0, "referrals"],
              ["Affiliates", ctx.data.affiliates?.count ?? 0, "affiliates"],
              ["Ledger Entries", ctx.data.affiliate_ledger?.count ?? 0, "affiliates"],
              ["Churn Scores", ctx.data.churn_scores?.count ?? 0, "churn-scores"],
            ].map(([label, val, grp]) => (
              <button key={String(label)} onClick={() => ctx.openGroup(String(grp))} className="text-left">
                <Card className="shadow-sm hover:border-amber-500/40 transition-colors h-full">
                  <CardHeader className="pb-1 px-4 pt-3">
                    <CardTitle className="text-[11px] font-medium text-muted-foreground">{label}</CardTitle>
                  </CardHeader>
                  <CardContent className="px-4 pb-3">
                    <div className="text-xl font-bold tabular-nums">{val}</div>
                  </CardContent>
                </Card>
              </button>
            ))}
          </div>

          {/* Growth Launchpad BEFORE tables (campaign-first workflow) */}
          <QuickActionLauncher
            title="Growth Launchpad"
            description="Launch multi-channel campaigns, cart recovery, AI copy generation, and affiliate payouts"
            onInvoke={ctx.invokeRoute}
            actions={[
              { label: "Launch Campaign", method: "POST", path: "/api/v1/growth/campaigns/launch", note: "Trigger email/SMS/ABM launch" },
              { label: "Abandoned Cart", method: "POST", path: "/api/v1/growth/campaigns/abandoned-cart", note: "Automated recovery sequence" },
              { label: "Generate AI Copy", method: "POST", path: "/api/v1/growth/campaigns/generate-copy", note: "Create promo copy variants" },
              { label: "Cross-Sell Recs", method: "GET", path: "/api/v1/growth/recommendations/cross-sell", note: "Live bundle upsell suggestions" },
            ]}
          />

          {/* Charts side by side */}
          <div className="grid gap-6 lg:grid-cols-12">
            <div className="lg:col-span-8">
              <ResourceCompositionChart
                title="Growth Route Coverage (88 Routes)"
                description="Campaigns, Pricing, Recommendations, Loyalty, Promotions, Affiliates, Surveys, Forms & Referrals"
                groups={ctx.resourceGroups}
                height={270}
                onSelectGroup={ctx.openGroup}
              />
            </div>
            <div className="lg:col-span-4">
              <VerbMixDonut
                title="Growth HTTP Verb Mix"
                description="Balanced CRUD + launch actions"
                groups={ctx.resourceGroups}
                height={270}
              />
            </div>
          </div>

          {/* Loyalty, Affiliates & Churn Split */}
          <div className="grid gap-6 lg:grid-cols-3">
            <LiveDataTable
              title="Loyalty Tiers"
              endpoint="GET /api/v1/growth/loyalty/tiers"
              rows={ctx.data.loyalty?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/growth/loyalty/tiers")}
            />
            <LiveDataTable
              title="Affiliate Ledger"
              endpoint="GET /api/v1/growth/affiliates/ledger"
              rows={ctx.data.affiliate_ledger?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/growth/affiliates/ledger")}
            />
            <LiveDataTable
              title="Growth Churn Scores"
              endpoint="GET /api/v1/growth/churn-scores"
              rows={ctx.data.churn_scores?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/growth/churn-scores")}
            />
          </div>

          <div className="space-y-2">
            <h2 className="text-base font-semibold">Live Growth Campaigns CRUD</h2>
            <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
          </div>
        </div>
      )}
    />
  )
}
