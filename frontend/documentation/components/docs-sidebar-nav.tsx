"use client"

import React, { useState, useEffect } from "react"
import Link from "next/link"
import { usePathname } from "next/navigation"
import { cn } from "@/lib/utils"
import {
  Rocket,
  KeyRound,
  Layers,
  Webhook,
  Package,
  ShieldCheck,
  BookOpen,
  ChevronRight,
  ChevronLeft,
  Search,
  Home,
  Book,
  FileCode,
  GraduationCap,
  ExternalLink,
  Archive,
  MessageSquare,
  Mail,
  Zap,
  ShoppingBag,
  CreditCard,
  Cpu,
  Server
} from "lucide-react"

interface NavLink {
  label: string
  href: string
}

interface NavSubGroup {
  subTitle: string
  icon?: React.ReactNode
  links: NavLink[]
}

interface NavGroup {
  id: string
  title: string
  icon: React.ReactNode
  links?: NavLink[]
  subGroups?: NavSubGroup[]
}

const NAV_GROUPS: NavGroup[] = [
  {
    id: "getting-started",
    title: "Getting Started",
    icon: <Rocket className="h-3.5 w-3.5" />,
    links: [
      { label: "Introduction", href: "/docs/introduction" },
      { label: "Platform Architecture", href: "/docs/architecture" },
      { label: "Quickstart Guide", href: "/docs/quickstart" },
      { label: "Authentication Overview", href: "/docs/auth-overview" },
      { label: "Environments & Base URLs", href: "/docs/environments" },
    ],
  },
  {
    id: "authentication",
    title: "Authentication",
    icon: <KeyRound className="h-3.5 w-3.5" />,
    links: [
      { label: "API Keys", href: "/docs/api-keys" },
      { label: "JWT & Bearer Tokens", href: "/docs/jwt" },
      { label: "OAuth2 / PKCE Flow", href: "/docs/oauth2" },
      { label: "Tenant Scoping", href: "/docs/tenant-scoping" },
      { label: "Rate Limiting", href: "/docs/rate-limiting" },
    ],
  },
  {
    id: "core-apis",
    title: "Core APIs",
    icon: <Layers className="h-3.5 w-3.5" />,
    subGroups: [
      {
        subTitle: "Commerce & Orders",
        icon: <ShoppingBag className="h-3 w-3 text-blue-400" />,
        links: [
          { label: "B2B Commerce Workflows API", href: "/docs/api-commerce" },
          { label: "Orders & Fulfillment API", href: "/docs/api-orders" },
          { label: "Product Catalog & Matrix API", href: "/docs/api-catalog" },
          { label: "Inventory & Ledgers API", href: "/docs/api-inventory" },
        ],
      },
      {
        subTitle: "FinTech & Accounts",
        icon: <CreditCard className="h-3 w-3 text-purple-400" />,
        links: [
          { label: "Payments & Escrow API", href: "/docs/api-payments" },
          { label: "CRM & Net Terms API", href: "/docs/api-crm" },
          { label: "Supplier & KYC API", href: "/docs/api-suppliers" },
          { label: "Tenant Management API", href: "/docs/api-tenants" },
        ],
      },
      {
        subTitle: "Data & Intelligence",
        icon: <Cpu className="h-3 w-3 text-cyan-400" />,
        links: [
          { label: "AI & Machine Learning API", href: "/docs/api-ai" },
          { label: "Analytics & BI API", href: "/docs/api-analytics" },
          { label: "Growth & Retention API", href: "/docs/api-growth" },
          { label: "Data Engineering & CDC API", href: "/docs/api-data-engineering" },
        ],
      },
      {
        subTitle: "Platform & SRE",
        icon: <Server className="h-3 w-3 text-emerald-400" />,
        links: [
          { label: "Infrastructure & SRE API", href: "/docs/api-infrastructure" },
          { label: "Security & Compliance API", href: "/docs/api-security" },
        ],
      },
    ],
  },
  {
    id: "webhooks",
    title: "Webhooks & Events",
    icon: <Webhook className="h-3.5 w-3.5" />,
    links: [
      { label: "Webhook Fundamentals", href: "/docs/webhooks" },
      { label: "Event Catalog", href: "/docs/webhook-events" },
      { label: "Retry & Delivery Policy", href: "/docs/webhook-retries" },
      { label: "Signature Verification", href: "/docs/webhook-signatures" },
    ],
  },
  {
    id: "sdks",
    title: "SDKs & Libraries",
    icon: <Package className="h-3.5 w-3.5" />,
    links: [
      { label: "TypeScript / Node.js SDK", href: "/docs/sdk-typescript" },
      { label: "Python SDK", href: "/docs/sdk-python" },
      { label: "SDK Reference", href: "/docs/sdk-reference" },
      { label: "Postman Collection", href: "/docs/postman" },
    ],
  },
  {
    id: "security",
    title: "Security & Governance",
    icon: <ShieldCheck className="h-3.5 w-3.5" />,
    links: [
      { label: "Data Encryption", href: "/docs/encryption" },
      { label: "RBAC & Permissions", href: "/docs/rbac" },
      { label: "Audit Logs", href: "/docs/audit-logs" },
      { label: "IP Allowlisting", href: "/docs/ip-allowlist" },
    ],
  },
  {
    id: "guides",
    title: "Guides & Tutorials",
    icon: <BookOpen className="h-3.5 w-3.5" />,
    links: [
      { label: "Syncing Shopify Inventory", href: "/docs/guide-shopify-sync" },
      { label: "Handling Webhook Retries", href: "/docs/guide-webhook-retries" },
      { label: "Implementing Vector Search", href: "/docs/guide-vector-search" },
      { label: "Dropshipper Onboarding", href: "/docs/guide-dropshipper" },
      { label: "Multi-Tenant Setup", href: "/docs/guide-multi-tenant" },
      { label: "Migrating from v1 to v2", href: "/docs/guide-migration" },
    ],
  },
]

export function DocsSidebarNav({ 
  onNavigate,
  onToggleCollapse,
  isCollapsed = false
}: { 
  onNavigate?: () => void
  onToggleCollapse?: () => void
  isCollapsed?: boolean
}) {
  const pathname = usePathname()

  // Track accordion expand/collapse state
  const [openGroups, setOpenGroups] = useState<Record<string, boolean>>({
    "getting-started": false,
    "authentication": false,
    "core-apis": true, // open Core APIs by default
    "webhooks": false,
    "sdks": false,
    "security": false,
    "guides": false,
  })

  // Track sub-groups expand/collapse state in Core APIs
  const [openSubGroups, setOpenSubGroups] = useState<Record<string, boolean>>({
    "Commerce & Orders": true,
    "FinTech & Accounts": false,
    "Data & Intelligence": false,
    "Platform & SRE": false,
  })

  // Automatically expand the group and sub-group that contains the active URL
  useEffect(() => {
    NAV_GROUPS.forEach((group) => {
      if (group.links?.some((l) => l.href === pathname)) {
        setOpenGroups((prev) => ({ ...prev, [group.id]: true }))
      }
      if (group.subGroups) {
        group.subGroups.forEach((sub) => {
          if (sub.links.some((l) => l.href === pathname)) {
            setOpenGroups((prev) => ({ ...prev, [group.id]: true }))
            setOpenSubGroups((prev) => ({ ...prev, [sub.subTitle]: true }))
          }
        })
      }
    })
  }, [pathname])

  const toggleGroup = (groupId: string) => {
    setOpenGroups((prev) => ({ ...prev, [groupId]: !prev[groupId] }))
  }

  const toggleSubGroup = (subTitle: string) => {
    setOpenSubGroups((prev) => ({ ...prev, [subTitle]: !prev[subTitle] }))
  }

  const handleSearchClick = () => {
    if (onNavigate) onNavigate()
    window.dispatchEvent(new CustomEvent("open-caas-search"))
  }

  return (
    <nav className="relative h-full px-3 text-sm bg-background text-muted-foreground flex flex-col justify-between">
      <div>
        {/* Search Bar matching Expo Docs Screenshot 1 */}
        <div className="mb-4">
          <button 
            type="button"
            onClick={handleSearchClick}
            className="flex w-full items-center justify-between rounded-xl border border-zinc-800 bg-[#12151a] px-3 py-2 text-sm text-zinc-400 hover:text-zinc-200 hover:border-zinc-700 transition-colors cursor-pointer group"
          >
            <div className="flex items-center gap-2">
              <Search className="h-4 w-4 text-zinc-400 group-hover:text-blue-400 transition-colors" />
              <span className="text-xs">Search or Ask AI</span>
            </div>
            <div className="flex items-center gap-1">
              <kbd className="inline-flex h-5 items-center justify-center rounded border border-zinc-700 bg-zinc-800 px-1 font-mono text-[10px] text-zinc-400">
                ⌘
              </kbd>
              <kbd className="inline-flex h-5 items-center justify-center rounded border border-zinc-700 bg-zinc-800 px-1 font-mono text-[10px] text-zinc-400">
                K
              </kbd>
            </div>
          </button>
        </div>

        {/* Quick Top Icon Row matching Expo Docs Screenshot 1 */}
        <div className="grid grid-cols-4 gap-1 p-1 mb-4 rounded-xl border border-zinc-800/80 bg-[#12151a]/80 text-center">
          <Link 
            href="/docs" 
            onClick={onNavigate}
            title="Home"
            className={cn("flex flex-col items-center py-1.5 rounded-lg transition-colors", pathname === "/docs" ? "bg-zinc-800 text-blue-400" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/40")}
          >
            <Home className="h-4 w-4" />
            <span className="text-[10px] mt-0.5 font-medium">Home</span>
          </Link>
          <Link 
            href="/docs/guide-multi-tenant" 
            onClick={onNavigate}
            title="Guides"
            className={cn("flex flex-col items-center py-1.5 rounded-lg transition-colors", pathname?.startsWith("/docs/guide") ? "bg-zinc-800 text-blue-400" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/40")}
          >
            <Book className="h-4 w-4" />
            <span className="text-[10px] mt-0.5 font-medium">Guides</span>
          </Link>
          <Link 
            href="/docs/sdk-reference" 
            onClick={onNavigate}
            title="SDK Reference"
            className={cn("flex flex-col items-center py-1.5 rounded-lg transition-colors", pathname?.startsWith("/docs/sdk") ? "bg-zinc-800 text-blue-400" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/40")}
          >
            <FileCode className="h-4 w-4" />
            <span className="text-[10px] mt-0.5 font-medium">SDKs</span>
          </Link>
          <Link 
            href="/docs/introduction" 
            onClick={onNavigate}
            title="Learn"
            className={cn("flex flex-col items-center py-1.5 rounded-lg transition-colors", pathname === "/docs/introduction" ? "bg-zinc-800 text-blue-400" : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/40")}
          >
            <GraduationCap className="h-4 w-4" />
            <span className="text-[10px] mt-0.5 font-medium">Learn</span>
          </Link>
        </div>

        <div className="h-px bg-border/60 mb-4" />

        {/* Collapsible Accordion Navigation Groups */}
        <div className="space-y-1.5">
          {NAV_GROUPS.map((group) => {
            const isGroupOpen = !!openGroups[group.id]

            return (
              <div key={group.id} className="rounded-lg">
                {/* Accordion Group Header */}
                <button
                  type="button"
                  onClick={() => toggleGroup(group.id)}
                  className="flex w-full items-center justify-between px-2.5 py-1.5 text-xs font-semibold text-foreground hover:bg-accent/40 rounded-lg transition-colors"
                >
                  <div className="flex items-center gap-2">
                    <span className="text-zinc-400">{group.icon}</span>
                    <span>{group.title}</span>
                  </div>
                  <ChevronRight 
                    className={cn(
                      "h-3.5 w-3.5 text-zinc-500 transition-transform duration-200",
                      isGroupOpen && "rotate-90 text-zinc-300"
                    )} 
                  />
                </button>

                {/* Direct Links (When group is open and has links) */}
                {isGroupOpen && group.links && (
                  <ul className="space-y-0.5 mt-1 pl-4 border-l border-zinc-800/80 ml-4 mb-2 animate-in fade-in-50 duration-150">
                    {group.links.map((link) => {
                      const isActive = pathname === link.href
                      return (
                        <li key={link.href}>
                          <Link
                            href={link.href}
                            onClick={onNavigate}
                            className={cn(
                              "block rounded-md px-2.5 py-1 text-xs transition-colors",
                              isActive
                                ? "text-blue-400 font-semibold bg-blue-950/40"
                                : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/30"
                            )}
                          >
                            {link.label}
                          </Link>
                        </li>
                      )
                    })}
                  </ul>
                )}

                {/* Sub-Groups (for Core APIs to dramatically shorten vertical height!) */}
                {isGroupOpen && group.subGroups && (
                  <div className="space-y-1.5 mt-1 pl-2 border-l border-zinc-800/80 ml-3 mb-2 animate-in fade-in-50 duration-150">
                    {group.subGroups.map((sub) => {
                      const isSubOpen = !!openSubGroups[sub.subTitle]

                      return (
                        <div key={sub.subTitle} className="rounded-md">
                          {/* Sub-group Dropdown Trigger with Chevron matching Expo Docs Screenshot 1 */}
                          <button
                            type="button"
                            onClick={() => toggleSubGroup(sub.subTitle)}
                            className="flex w-full items-center justify-between px-2 py-1 text-[11px] font-medium text-zinc-300 hover:bg-accent/30 rounded transition-colors"
                          >
                            <div className="flex items-center gap-1.5">
                              {sub.icon}
                              <span>{sub.subTitle}</span>
                              <span className="text-[10px] text-zinc-500 font-mono">({sub.links.length})</span>
                            </div>
                            <ChevronRight 
                              className={cn(
                                "h-3 w-3 text-zinc-500 transition-transform duration-200",
                                isSubOpen && "rotate-90 text-zinc-300"
                              )} 
                            />
                          </button>

                          {/* Sub-group links */}
                          {isSubOpen && (
                            <ul className="space-y-0.5 mt-0.5 pl-3 border-l border-zinc-800/60 ml-3 animate-in fade-in-50 duration-100">
                              {sub.links.map((link) => {
                                const isActive = pathname === link.href
                                return (
                                  <li key={link.href}>
                                    <Link
                                      href={link.href}
                                      onClick={onNavigate}
                                      className={cn(
                                        "block rounded-md px-2 py-1 text-[11px] transition-colors leading-tight",
                                        isActive
                                          ? "text-blue-400 font-semibold bg-blue-950/50"
                                          : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/30"
                                      )}
                                    >
                                      {link.label}
                                    </Link>
                                  </li>
                                )
                              })}
                            </ul>
                          )}
                        </div>
                      )
                    })}
                  </div>
                )}
              </div>
            )
          })}
        </div>
      </div>

      {/* Expo Docs Inspired Bottom Ending & Resources Footer matching Screenshot 8 */}
      <div className="mt-8 pt-4 border-t border-border/80 pb-12 relative">
        {/* Floating Collapse Sidebar Toggle Button matching Expo Docs Screenshot 8 */}
        {onToggleCollapse && (
          <button
            type="button"
            onClick={onToggleCollapse}
            title={isCollapsed ? "Expand sidebar" : "Collapse sidebar"}
            className="hidden md:flex absolute -right-3 top-3 h-6 w-6 items-center justify-center rounded-full border border-zinc-700 bg-zinc-900 text-zinc-400 hover:text-white shadow-lg hover:border-zinc-500 transition-all z-20"
          >
            {isCollapsed ? (
              <ChevronRight className="h-3.5 w-3.5" />
            ) : (
              <ChevronLeft className="h-3.5 w-3.5" />
            )}
          </button>
        )}

        {/* More section */}
        <div className="px-2 mb-3">
          <div className="text-[11px] font-bold text-foreground uppercase tracking-wider mb-2">
            More
          </div>
          <ul className="space-y-1">
            <li>
              <Link 
                href="/docs/architecture" 
                onClick={onNavigate}
                className="block text-xs text-zinc-400 hover:text-zinc-100 py-1 transition-colors"
              >
                Core concepts
              </Link>
            </li>
            <li>
              <Link 
                href="/docs/quickstart" 
                onClick={onNavigate}
                className="block text-xs text-zinc-400 hover:text-zinc-100 py-1 transition-colors"
              >
                FAQ &amp; Quickstart
              </Link>
            </li>
          </ul>
        </div>

        <div className="h-px bg-border/60 my-3" />

        {/* Community & External Links with ↗ matching Screenshot 8 */}
        <ul className="space-y-1 px-2 text-xs">
          <li>
            <Link 
              href="/docs/changelog" 
              onClick={onNavigate}
              className="flex items-center justify-between text-zinc-400 hover:text-zinc-100 py-1 transition-colors group"
            >
              <div className="flex items-center gap-2">
                <Archive className="h-3.5 w-3.5 text-zinc-500 group-hover:text-zinc-300" />
                <span>Archive</span>
              </div>
            </Link>
          </li>
          <li>
            <Link 
              href="/docs/postman" 
              onClick={onNavigate}
              className="flex items-center justify-between text-zinc-400 hover:text-zinc-100 py-1 transition-colors group"
            >
              <div className="flex items-center gap-2">
                <Zap className="h-3.5 w-3.5 text-amber-500" />
                <span>Postman API Collection</span>
              </div>
              <ExternalLink className="h-3 w-3 text-zinc-500 group-hover:text-zinc-300" />
            </Link>
          </li>
          <li>
            <Link 
              href="https://discord.gg/caas-platform" 
              target="_blank" 
              rel="noreferrer"
              className="flex items-center justify-between text-zinc-400 hover:text-zinc-100 py-1 transition-colors group"
            >
              <div className="flex items-center gap-2">
                <MessageSquare className="h-3.5 w-3.5 text-blue-400" />
                <span>Discord and forums</span>
              </div>
              <ExternalLink className="h-3 w-3 text-zinc-500 group-hover:text-zinc-300" />
            </Link>
          </li>
          <li>
            <Link 
              href="https://newsletter.caas-platform.com" 
              target="_blank" 
              rel="noreferrer"
              className="flex items-center justify-between text-zinc-400 hover:text-zinc-100 py-1 transition-colors group"
            >
              <div className="flex items-center gap-2">
                <Mail className="h-3.5 w-3.5 text-zinc-500 group-hover:text-zinc-300" />
                <span>Newsletter</span>
              </div>
              <ExternalLink className="h-3 w-3 text-zinc-500 group-hover:text-zinc-300" />
            </Link>
          </li>
        </ul>
      </div>
    </nav>
  )
}
