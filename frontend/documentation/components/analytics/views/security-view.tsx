"use client"

import { ShieldCheck, Lock, Globe, KeyRound } from "lucide-react"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { ModuleShell, type ModuleProbeDef } from "@/components/analytics/module-shell"
import { DomainCrudPanel } from "@/components/analytics/domain-crud-panel"
import {
  LiveDataTable,
  ResourceCompositionChart,
  VerbMixDonut,
} from "@/components/analytics/module-widgets"
import { getAnalyticsModule } from "@/lib/analytics-modules"

const SECURITY_PROBES: ModuleProbeDef[] = [
  { id: "retention", path: "/api/v1/security/compliance/retention" },
  { id: "masking", path: "/api/v1/security/compliance/mask/jobs" },
  { id: "encryption", path: "/api/v1/security/encryption/configs" },
  { id: "vault", path: "/api/v1/security/vault/tokens" },
  { id: "identity", path: "/api/v1/security/identity/profiles" },
  { id: "cdp", path: "/api/v1/security/cdp/profiles" },
  { id: "residency", path: "/api/v1/security/residency/policies" },
]

export function SecurityModuleView() {
  const config = getAnalyticsModule("security")!
  return (
    <ModuleShell
      config={config}
      probes={SECURITY_PROBES}
      workspaceLabel="Compliance Posture & Vault"
      renderWorkspace={(ctx) => (
        <div className="space-y-6">
          {/* Zero-Trust Posture Strip */}
          <div className="grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
            {[
              { icon: ShieldCheck, title: "FORCE RLS Active", sub: "355 Neon tables · analytics_app (NOBYPASSRLS)" },
              { icon: KeyRound, title: "Asymmetric JWKS", sub: "RS256/ES256/EdDSA · no client X-Tenant-Id" },
              { icon: Lock, title: "Vault & Masking", sub: `${ctx.data.vault?.count ?? 0} tokens · ${ctx.data.masking?.count ?? 0} mask jobs` },
              { icon: Globe, title: "Data Residency", sub: `${ctx.data.residency?.count ?? 0} regional policies · ${ctx.data.retention?.count ?? 0} GDPR rules` },
            ].map((p) => (
              <Card key={p.title} className="shadow-sm border-emerald-500/25">
                <CardHeader className="pb-1 flex flex-row items-center gap-2">
                  <p.icon className="h-4 w-4 text-emerald-600 shrink-0" />
                  <CardTitle className="text-sm">{p.title}</CardTitle>
                </CardHeader>
                <CardContent>
                  <CardDescription className="text-xs font-mono">{p.sub}</CardDescription>
                </CardContent>
              </Card>
            ))}
          </div>

          {/* 6 Compliance Control Tables */}
          <div className="grid gap-6 lg:grid-cols-2">
            <LiveDataTable
              title="GDPR Retention Policies"
              endpoint="GET /api/v1/security/compliance/retention"
              rows={ctx.data.retention?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/compliance/retention")}
            />
            <LiveDataTable
              title="PII Masking Jobs"
              endpoint="GET /api/v1/security/compliance/mask/jobs"
              rows={ctx.data.masking?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/compliance/mask/jobs")}
            />
            <LiveDataTable
              title="Encryption Configs"
              endpoint="GET /api/v1/security/encryption/configs"
              rows={ctx.data.encryption?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/encryption/configs")}
            />
            <LiveDataTable
              title="Vault Tokens"
              endpoint="GET /api/v1/security/vault/tokens"
              rows={ctx.data.vault?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/vault/tokens")}
            />
            <LiveDataTable
              title="Residency Policies"
              endpoint="GET /api/v1/security/residency/policies"
              rows={ctx.data.residency?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/residency/policies")}
            />
            <LiveDataTable
              title="Identity & CDP Profiles"
              endpoint="GET /api/v1/security/identity/profiles"
              rows={ctx.data.identity?.rows || []}
              onInspect={() => ctx.invokeRoute("GET", "/api/v1/security/identity/profiles")}
            />
          </div>

          <div className="grid gap-6 lg:grid-cols-12">
            <div className="lg:col-span-8">
              <ResourceCompositionChart
                title="Security Control Domains (36 Routes)"
                description="Compliance, Encryption, Identity, Residency, CDP & Vault"
                groups={ctx.resourceGroups}
                height={240}
                onSelectGroup={ctx.openGroup}
              />
            </div>
            <div className="lg:col-span-4">
              <VerbMixDonut
                title="Security Verb Mix"
                description="Governance & policy surface"
                groups={ctx.resourceGroups}
                height={240}
              />
            </div>
          </div>

          <div className="space-y-2">
            <h2 className="text-base font-semibold">Live Retention Policies CRUD</h2>
            <DomainCrudPanel auth={ctx.auth} filterIds={config.crudResourceIds} />
          </div>
        </div>
      )}
    />
  )
}
