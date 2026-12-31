"use client"

import { Badge } from "@/components/ui/badge"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  QuickActionLauncher,
  StageFlowStrip,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const EVENTS_PROBES: ModuleProbeDef[] = [
  { id: "events", path: "/api/v1/events/store", query: { limit: 25 } },
  { id: "webhooks", path: "/api/v1/webhooks" },
]

export function EventsModuleView() {
  const config = getAnalyticsModule("events")!
  return (
    <ModuleShell
      config={config}
      probes={EVENTS_PROBES}
      workspaceLabel="Event Stream & Webhooks"
      renderWorkspace={(ctx) => (
        <div className="space-y-6">
          {/* End-to-End Event Bus Flow */}
          <StageFlowStrip
            title="Central Event Store & HMAC Webhook Fan-Out (15 Routes)"
            description="Every platform event flows through the transactional outbox into stream:central_events (61 canonical event types in platform::contracts::events)"
            onSelect={ctx.openGroup}
            stages={[
              { key: "event-store", label: "1. Central Event Store", count: 3, caption: `${ctx.data.events?.count ?? 0} indexed events · replayable` },
              { key: "webhooks", label: "2. Outbound Webhooks", count: 8, caption: `${ctx.data.webhooks?.count ?? 0} subscriptions · HMAC-SHA256` },
              { key: "webhooks", label: "3. Inbound Hooks", count: 4, caption: "support-triage, abandonment, triage, sendgrid" },
            ]}
          />

          {/* Live Event Store + Webhook Registry Split */}
          <div className="grid gap-6 lg:grid-cols-12">
            <div className="lg:col-span-7">
              <LiveDataTable
                title="Recent Central Event Store Stream"
                endpoint="GET /api/v1/events/store"
                rows={ctx.data.events?.rows || []}
                maxRows={10}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/events/store")}
              />
            </div>
            <div className="lg:col-span-5 space-y-4">
              <LiveDataTable
                title="Registered Webhooks"
                endpoint="GET /api/v1/webhooks"
                rows={ctx.data.webhooks?.rows || []}
                maxRows={6}
                onInspect={() => ctx.invokeRoute("GET", "/api/v1/webhooks")}
              />
              <VerbMixDonut
                title="Events & Webhooks Verb Mix"
                description="Write/publish heavy fan-out surface"
                groups={ctx.resourceGroups}
                height={190}
              />
            </div>
          </div>

          {/* Inbound Hook Shortcuts */}
          <QuickActionLauncher
            title="Inbound Ingestion & Event Publish Hooks"
            description="Test SSRF-guarded webhook callbacks and append events to stream:central_events"
            onInvoke={ctx.invokeRoute}
            actions={[
              { label: "Publish Event", method: "POST", path: "/api/v1/events/store/publish", note: "Writes analytics.events + stream" },
              { label: "Support Triage Hook", method: "POST", path: "/api/v1/webhooks/support-triage", note: "AI ticket routing webhook" },
              { label: "Abandonment Hook", method: "POST", path: "/api/v1/webhooks/abandonment", note: "Cart abandonment trigger" },
              { label: "SendGrid Events Hook", method: "POST", path: "/api/v1/webhooks/sendgrid-events", note: "Email bounce/open ingestion" },
            ]}
          />

          {/* Quick Contract Note */}
          <Card className="shadow-sm">
            <CardHeader className="pb-2">
              <CardTitle className="text-sm">Shared Rust Contract Coverage</CardTitle>
              <CardDescription className="text-xs">
                Synced with <code>rust-backend/platform/src/contracts/events.rs</code>
              </CardDescription>
            </CardHeader>
            <CardContent className="flex flex-wrap gap-1.5">
              {["order.*", "payment.*", "product.*", "category.*", "inventory.*", "user.*", "customer.*", "supplier.*", "rfq.*", "quote.*", "ai.*", "crm.*", "data.*", "security.*", "webhook.*", "notification.*"].map((pat) => (
                <Badge key={pat} variant="outline" className="font-mono text-[10px]">
                  {pat}
                </Badge>
              ))}
            </CardContent>
          </Card>

          <div className="space-y-2">
            <h2 className="text-base font-semibold">Live Event Store &amp; Webhooks CRUD</h2>
            <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
          </div>
        </div>
      )}
    />
  )
}
