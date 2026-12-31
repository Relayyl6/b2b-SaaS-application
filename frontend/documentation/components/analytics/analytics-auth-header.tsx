"use client"

import { useMemo, useState } from "react"
import Link from "next/link"
import { Menu, KeyRound, RefreshCw, CheckCircle2, AlertCircle, ChevronRight } from "lucide-react"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import { Input } from "@/components/ui/input"
import { useSidebar } from "@/components/sidebar-provider"
import { cn } from "@/lib/utils"
import { type AnalyticsAuthConfig } from "@/lib/analytics-api"
import { decodeJwtIdentity } from "@/lib/analytics-modules"

export interface AnalyticsAuthHeaderProps {
  title: string
  subtitle: string
  breadcrumb?: string
  health: { ok: boolean; label: string }
  auth: AnalyticsAuthConfig
  onAuthChange: (next: AnalyticsAuthConfig) => void
  onSaveConnect: () => void
  onSignOut: () => void
  onSync: () => void
  loading?: boolean
  extraActions?: React.ReactNode
  children?: React.ReactNode
}

export function AnalyticsAuthHeader({
  title,
  subtitle,
  breadcrumb,
  health,
  auth,
  onAuthChange,
  onSaveConnect,
  onSignOut,
  onSync,
  loading = false,
  extraActions,
  children,
}: AnalyticsAuthHeaderProps) {
  const { toggle } = useSidebar()
  const [showAuthBar, setShowAuthBar] = useState(false)

  // Display-only decode of JWT claims — backend always re-verifies signature & enforces FORCE RLS.
  const decodedIdentity = useMemo(() => decodeJwtIdentity(auth.token), [auth.token])

  return (
    <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
      <div className="flex h-16 items-center justify-between px-6 gap-3">
        <div className="flex items-center gap-3 min-w-0">
          <Button variant="ghost" size="icon" onClick={toggle}>
            <Menu className="h-5 w-5" />
          </Button>
          <div className="min-w-0">
            <div className="flex items-center gap-1.5 min-w-0">
              {breadcrumb && (
                <>
                  <Link href="/analytics" className="text-xs font-medium text-muted-foreground hover:text-foreground shrink-0">
                    Analytics
                  </Link>
                  <ChevronRight className="h-3.5 w-3.5 text-muted-foreground shrink-0" />
                </>
              )}
              <h1 className="text-lg font-semibold truncate">{title}</h1>
            </div>
            <p className="text-[11px] text-muted-foreground font-mono truncate">{subtitle}</p>
          </div>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <Badge
            variant={health.ok ? "default" : "secondary"}
            className={cn("gap-1 font-mono text-[11px]", health.ok && "bg-emerald-600")}
          >
            {health.ok ? <CheckCircle2 className="h-3 w-3" /> : <AlertCircle className="h-3 w-3" />}
            {health.label}
          </Badge>
          <Button variant="outline" size="sm" className="gap-1.5" onClick={() => setShowAuthBar((v) => !v)}>
            <KeyRound className="h-3.5 w-3.5" /> Auth
          </Button>
          {extraActions}
          <Button variant="outline" size="sm" className="gap-1.5" onClick={onSync} disabled={loading}>
            <RefreshCw className={cn("h-3.5 w-3.5", loading && "animate-spin")} /> Sync
          </Button>
        </div>
      </div>

      {showAuthBar && (
        <div className="border-t bg-muted/40 px-6 py-3 flex flex-wrap items-end gap-3">
          <div className="space-y-1">
            <label className="text-[11px] font-medium">Transport Mode</label>
            <select
              value={auth.mode}
              onChange={(e) => onAuthChange({ ...auth, mode: e.target.value as "proxy" | "direct" })}
              className="h-8 rounded-md border bg-background px-2 text-xs block"
            >
              <option value="proxy">Next.js Proxy (/api → :8080)</option>
              <option value="direct">Direct Service (:3007)</option>
            </select>
          </div>
          {auth.mode === "direct" && (
            <div className="space-y-1">
              <label className="text-[11px] font-medium">Analytics Base URL</label>
              <Input
                value={auth.directBaseUrl}
                onChange={(e) => onAuthChange({ ...auth, directBaseUrl: e.target.value })}
                className="h-8 w-56 text-xs font-mono"
              />
            </div>
          )}
          <div className="space-y-1 flex-1 min-w-[260px]">
            <label className="text-[11px] font-medium">Bearer Token (JWT or sk_live_ / pk_live_ API Key)</label>
            <Input
              type="password"
              value={auth.token}
              onChange={(e) => onAuthChange({ ...auth, token: e.target.value })}
              placeholder="Paste tenant JWT or sk_live_... API key"
              className="h-8 text-xs font-mono"
            />
          </div>
          <Button
            size="sm"
            onClick={() => {
              setShowAuthBar(false)
              onSaveConnect()
            }}
          >
            Save &amp; Connect
          </Button>
          <Button size="sm" variant="outline" onClick={onSignOut}>
            Clear Session
          </Button>
          {decodedIdentity && (
            <div className="w-full text-[11px] font-mono text-muted-foreground">
              Active token claim (display only — server enforces FORCE RLS):{" "}
              <span className="text-foreground">tenant_id={decodedIdentity.tenantId}</span> · role=
              <span className="text-foreground">{decodedIdentity.role}</span>
            </div>
          )}
        </div>
      )}

      {children}
    </header>
  )
}
