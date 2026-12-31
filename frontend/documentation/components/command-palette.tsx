"use client"

import React, { useState, useEffect, useRef } from "react"
import { useRouter } from "next/navigation"
import {
  Search,
  Sparkles,
  X,
  CornerDownLeft,
  ArrowRight,
  BookOpen,
  KeyRound,
  Layers,
  Webhook,
  Package,
  ShieldCheck,
  Zap,
  Compass,
  Cpu,
  Workflow,
  CheckCircle2
} from "lucide-react"
import { cn } from "@/lib/utils"

interface DocItem {
  category: "Home" | "Authentication" | "Core APIs" | "Webhooks & Events" | "SDKs & Libraries" | "Security & Governance" | "Guides & Tutorials"
  title: string
  subtitle: string
  href: string
  icon: React.ComponentType<{ className?: string }>
}

const DOCS_INDEX: DocItem[] = [
  // Home
  {
    category: "Home",
    title: "Introduction to Platform Architecture",
    subtitle: "API-first, multi-tenant CaaS infrastructure primitives powering 800+ B2B features.",
    href: "/docs/introduction",
    icon: Compass,
  },
  {
    category: "Home",
    title: "Platform Architecture & Topology",
    subtitle: "Microservices, SPIFFE/SPIRE zero trust, TimescaleDB, and Redis event streaming.",
    href: "/docs/architecture",
    icon: Workflow,
  },
  {
    category: "Home",
    title: "Quickstart Guide",
    subtitle: "Provision your first tenant, mint API keys, and test distributed sagas in 5 minutes.",
    href: "/docs/quickstart",
    icon: Zap,
  },
  {
    category: "Home",
    title: "Environments & Base URLs",
    subtitle: "Production and sandbox endpoints, versioning policies, and latency SLAs.",
    href: "/docs/environments",
    icon: Compass,
  },

  // Authentication
  {
    category: "Authentication",
    title: "API Keys & Scopes",
    subtitle: "Provision scoped, rotatable keys (sk_live_...) with HMAC-SHA256 hashed storage.",
    href: "/docs/api-keys",
    icon: KeyRound,
  },
  {
    category: "Authentication",
    title: "JWT & Bearer Tokens",
    subtitle: "Stateless user authorization with Argon2 password hashing and tenant scoping.",
    href: "/docs/jwt",
    icon: KeyRound,
  },
  {
    category: "Authentication",
    title: "OAuth2 / PKCE Flow",
    subtitle: "B2B Single Sign-On and delegated authorization for third-party developer integrations.",
    href: "/docs/oauth2",
    icon: KeyRound,
  },
  {
    category: "Authentication",
    title: "Multi-Tenant Row-Level Security (RLS)",
    subtitle: "PostgreSQL RLS policies enforcing tenant data isolation across shared database pools.",
    href: "/docs/tenant-scoping",
    icon: ShieldCheck,
  },
  {
    category: "Authentication",
    title: "Sliding Window Rate Limiting",
    subtitle: "Distributed deadpool-redis sliding window throttles protecting API gateways.",
    href: "/docs/rate-limiting",
    icon: Zap,
  },

  // Core APIs
  {
    category: "Core APIs",
    title: "Product Catalog & Matrix API",
    subtitle: "Multi-dimensional variant matrices, SKU parent-child trees, and Cloudinary 3D assets.",
    href: "/docs/api-catalog",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Inventory & Ledgers API",
    subtitle: "Event-sourced double-entry stock ledgers, real-time reservations, and TTL hold expiries.",
    href: "/docs/api-inventory",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Orders & Fulfillment API",
    subtitle: "Distributed saga orchestration, 2PC transactions, and optimistic concurrency versioning.",
    href: "/docs/api-orders",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "B2B Commerce Workflows API",
    subtitle: "Multi-tier PO approvals, RFQ conversion cycles, blanket purchase agreements, and tax exemption.",
    href: "/docs/api-commerce",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Payments & Escrow API",
    subtitle: "Stripe intent state machines, milestone escrow releases, and multi-party revenue splits.",
    href: "/docs/api-payments",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Supplier & KYC API",
    subtitle: "Vendor onboarding workflows, KYB document verification, and Stripe Connect linkage.",
    href: "/docs/api-suppliers",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Tenant Management API",
    subtitle: "SaaS tenant provisioning, custom metadata JSONB schemas, and tier quota enforcement.",
    href: "/docs/api-tenants",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Analytics & BI API",
    subtitle: "TimescaleDB hypertables, dynamic rollups, request latency monitoring, and reporting.",
    href: "/docs/api-analytics",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "AI & Machine Learning API",
    subtitle: "ONNX dynamic pricing with margin floor protection, pgvector search, and ticket triage.",
    href: "/docs/api-ai",
    icon: Cpu,
  },
  {
    category: "Core APIs",
    title: "Growth & Retention API",
    subtitle: "ABM contact intent, automated drip campaigns, and multi-touch revenue attribution.",
    href: "/docs/api-growth",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Data Engineering & CDC API",
    subtitle: "Debezium CDC streaming, PostgreSQL to ClickHouse zero-ETL, and embedded Polars.",
    href: "/docs/api-data-engineering",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Infrastructure & SRE API",
    subtitle: "eBPF egress filtering, chaos engineering experiments, and multi-region failovers.",
    href: "/docs/api-infrastructure",
    icon: Layers,
  },
  {
    category: "Core APIs",
    title: "Security & Compliance API",
    subtitle: "KMS envelope encryption, Merkle tree audit logs, and GDPR erasure sagas.",
    href: "/docs/api-security",
    icon: ShieldCheck,
  },
  {
    category: "Core APIs",
    title: "CRM & Net Terms API",
    subtitle: "B2B commercial credit accounts, trade limits, wallet credits, and churn risk scoring.",
    href: "/docs/api-crm",
    icon: Layers,
  },

  // Webhooks
  {
    category: "Webhooks & Events",
    title: "Webhook Fundamentals",
    subtitle: "Subscribe to real-time domain events via Redis Streams and transactional outbox.",
    href: "/docs/webhooks",
    icon: Webhook,
  },
  {
    category: "Webhooks & Events",
    title: "Event Catalog",
    subtitle: "Full reference of domain event payloads including order.created, inventory.low, payment.held.",
    href: "/docs/webhook-events",
    icon: Webhook,
  },
  {
    category: "Webhooks & Events",
    title: "Retry Policy & Dead Letter Queue (DLQ)",
    subtitle: "Exponential backoff retries with jitter and automated dead-letter routing.",
    href: "/docs/webhook-retries",
    icon: Webhook,
  },
  {
    category: "Webhooks & Events",
    title: "HMAC Signature Verification",
    subtitle: "Verify incoming webhook signatures using SHA256 hex digests and secret keys.",
    href: "/docs/webhook-signatures",
    icon: ShieldCheck,
  },

  // SDKs
  {
    category: "SDKs & Libraries",
    title: "TypeScript / Node.js SDK",
    subtitle: "Official typed client library with retry backoff, tenant context, and auto-completion.",
    href: "/docs/sdk-typescript",
    icon: Package,
  },
  {
    category: "SDKs & Libraries",
    title: "Python SDK",
    subtitle: "Async Python library for data pipelines, AI models, and back-office automations.",
    href: "/docs/sdk-python",
    icon: Package,
  },
  {
    category: "SDKs & Libraries",
    title: "Postman Collection & OpenAPI",
    subtitle: "Download pre-configured Postman environment variables and OpenAPI 3.1 JSON schemas.",
    href: "/docs/postman",
    icon: BookOpen,
  },

  // Guides
  {
    category: "Guides & Tutorials",
    title: "Shopify Inventory Sync Guide",
    subtitle: "Bi-directional inventory sync with webhook listeners and conflict resolution.",
    href: "/docs/guide-shopify-sync",
    icon: BookOpen,
  },
  {
    category: "Guides & Tutorials",
    title: "Handling Webhook Retries",
    subtitle: "Building idempotent webhook endpoints using delivery IDs and Redis caches.",
    href: "/docs/guide-webhook-retries",
    icon: BookOpen,
  },
  {
    category: "Guides & Tutorials",
    title: "Implementing Vector Semantic Search",
    subtitle: "HNSW indexing with pgvector and sentence-transformers embeddings in PostgreSQL.",
    href: "/docs/guide-vector-search",
    icon: Cpu,
  },
  {
    category: "Guides & Tutorials",
    title: "Multi-Tenant Architecture Guide",
    subtitle: "Deploying hybrid tenancy with shared RLS databases and dedicated enterprise pools.",
    href: "/docs/guide-multi-tenant",
    icon: BookOpen,
  },
  {
    category: "Guides & Tutorials",
    title: "Migrating from v1 to v2",
    subtitle: "Step-by-step migration guide for breaking schema changes and zero-downtime cutover.",
    href: "/docs/guide-migration",
    icon: BookOpen,
  },
]

const AI_SUGGESTIONS = [
  {
    query: "How do I verify webhook HMAC signatures?",
    answer: "Every webhook contains the `x-caas-signature` header formatted as `t=1700000000,v1=hex_digest`. To verify: 1) extract timestamp `t` and signature `v1`; 2) construct signed payload `${t}.${raw_body}`; 3) compute HMAC-SHA256 with your webhook secret; 4) compare signatures using constant-time string equality.",
    link: "/docs/webhook-signatures",
  },
  {
    query: "What is the formula for dynamic ONNX margin floor?",
    answer: "In `ai_pricing_rules`, prices cannot fall below the guaranteed tenant margin floor: `floor_price = base_cost * (1.0 + min_margin_pct / 100.0)`. If competitor prices drop lower, the system caps the discount at the floor to prevent negative margins.",
    link: "/docs/api-ai",
  },
  {
    query: "How does the distributed 2PC checkout saga work?",
    answer: "Checkout sagas coordinate across Inventory (Port 3006), Payments (Port 3010), and Orders (Port 3005). Step 1 reserves inventory with a 15-minute TTL. Step 2 creates an escrow payment hold. Step 3 finalizes the order. If payment fails, an automatic compensating transaction rolls back the stock reservation.",
    link: "/docs/api-commerce",
  },
  {
    query: "How do I enforce Row-Level Security in queries?",
    answer: "Every SQL transaction begins with `SET LOCAL app.current_tenant_id = $1`. The PostgreSQL policy `CREATE POLICY tenant_isolation_policy ON table_name USING (tenant_id = current_setting('app.current_tenant_id')::uuid)` guarantees zero cross-tenant data leakage.",
    link: "/docs/tenant-scoping",
  },
]

export function CommandPalette() {
  const [open, setOpen] = useState(false)
  const [mode, setMode] = useState<"search" | "ai">("search")
  const [query, setQuery] = useState("")
  const [selectedIndex, setSelectedIndex] = useState(0)
  const [aiAnswer, setAiAnswer] = useState<{ query: string; answer: string; link: string } | null>(null)
  const router = useRouter()
  const inputRef = useRef<HTMLInputElement>(null)

  // Listen for open events (Cmd+K, Ctrl+K, or custom event)
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault()
        setOpen((prev) => !prev)
      }
      if (e.key === "Escape" && open) {
        setOpen(false)
      }
    }

    const handleCustomOpen = () => {
      setOpen(true)
    }

    window.addEventListener("keydown", handleKeyDown)
    window.addEventListener("open-caas-search", handleCustomOpen)
    return () => {
      window.removeEventListener("keydown", handleKeyDown)
      window.removeEventListener("open-caas-search", handleCustomOpen)
    }
  }, [open])

  // Filter items based on query
  const filteredItems = DOCS_INDEX.filter((item) => {
    if (!query.trim()) return true
    const q = query.toLowerCase()
    return (
      item.title.toLowerCase().includes(q) ||
      item.subtitle.toLowerCase().includes(q) ||
      item.category.toLowerCase().includes(q)
    )
  })

  // Group filtered items by category
  const categories = Array.from(new Set(filteredItems.map((i) => i.category)))

  // Handle keyboard navigation
  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Tab") {
      e.preventDefault()
      setMode((prev) => (prev === "search" ? "ai" : "search"))
      return
    }

    if (mode === "search") {
      if (e.key === "ArrowDown") {
        e.preventDefault()
        setSelectedIndex((prev) => (prev + 1) % Math.max(1, filteredItems.length))
      } else if (e.key === "ArrowUp") {
        e.preventDefault()
        setSelectedIndex((prev) => (prev - 1 + filteredItems.length) % Math.max(1, filteredItems.length))
      } else if (e.key === "Enter" && filteredItems.length > 0) {
        e.preventDefault()
        const selected = filteredItems[selectedIndex]
        if (selected) {
          router.push(selected.href)
          setOpen(false)
        }
      }
    }
  }

  const navigateTo = (href: string) => {
    router.push(href)
    setOpen(false)
  }

  const handleAskAI = (suggestion: typeof AI_SUGGESTIONS[0]) => {
    setAiAnswer(suggestion)
  }

  if (!open) return null

  return (
    <div className="fixed inset-0 z-50 flex items-start justify-center pt-20 sm:pt-24 px-4">
      {/* Backdrop */}
      <div
        className="fixed inset-0 bg-black/70 backdrop-blur-md transition-opacity"
        onClick={() => setOpen(false)}
      />

      {/* Modal Dialog matching Expo Docs Screenshot 2 */}
      <div 
        className="relative z-50 w-full max-w-[640px] overflow-hidden rounded-2xl border border-zinc-800 bg-[#12151a] text-zinc-100 shadow-2xl animate-in fade-in zoom-in-95 duration-150"
        onKeyDown={handleKeyDown}
      >
        {/* Search / Ask AI Header Bar */}
        <div className="flex items-center justify-between border-b border-zinc-800/80 px-4 py-3.5 gap-3">
          <div className="flex items-center gap-3 flex-1">
            <Search className="h-4 w-4 text-zinc-400 shrink-0" />
            <input
              ref={inputRef}
              autoFocus
              className="flex-1 bg-transparent text-sm outline-none placeholder:text-zinc-500 text-zinc-100"
              placeholder={mode === "search" ? "Search..." : "Ask AI a question about CaaS architecture..."}
              value={query}
              onChange={(e) => {
                setQuery(e.target.value)
                setSelectedIndex(0)
              }}
            />
            {query.length > 0 && (
              <button 
                onClick={() => setQuery("")} 
                className="text-zinc-500 hover:text-zinc-300"
                aria-label="Clear query"
              >
                <X className="h-4 w-4" />
              </button>
            )}
          </div>

          {/* Mode Switcher Tabs matching Expo Docs Screenshot 2 */}
          <div className="flex items-center p-1 rounded-full bg-zinc-900/90 border border-zinc-800 shrink-0">
            <button
              type="button"
              onClick={() => { setMode("search"); setAiAnswer(null); }}
              className={cn(
                "px-3 py-1 rounded-full text-xs font-semibold transition-all",
                mode === "search"
                  ? "bg-zinc-200 text-zinc-900 shadow-sm"
                  : "text-zinc-400 hover:text-zinc-200"
              )}
            >
              Search
            </button>
            <button
              type="button"
              onClick={() => setMode("ai")}
              className={cn(
                "px-3 py-1 rounded-full text-xs font-semibold flex items-center gap-1.5 transition-all",
                mode === "ai"
                  ? "bg-blue-600 text-white shadow-sm"
                  : "text-zinc-400 hover:text-zinc-200"
              )}
            >
              <Sparkles className="h-3 w-3" />
              <span>Ask AI</span>
            </button>
          </div>
        </div>

        {/* Modal Body */}
        <div className="max-h-[62vh] overflow-y-auto p-3 scrollbar-thin scrollbar-thumb-zinc-700">
          {mode === "search" ? (
            filteredItems.length === 0 ? (
              <div className="py-12 text-center text-zinc-500 text-sm">
                No matching documentation found for &quot;{query}&quot;
              </div>
            ) : (
              <div className="space-y-4">
                {categories.map((cat) => {
                  const catItems = filteredItems.filter((i) => i.category === cat)
                  return (
                    <div key={cat}>
                      {/* Category Header */}
                      <div className="px-3 py-1 text-[11px] font-bold uppercase tracking-wider text-zinc-400">
                        {cat}
                      </div>

                      {/* Items */}
                      <div className="mt-1 space-y-1">
                        {catItems.map((item) => {
                          const flatIndex = filteredItems.indexOf(item)
                          const isSelected = flatIndex === selectedIndex
                          const IconComponent = item.icon

                          return (
                            <button
                              key={item.href}
                              onClick={() => navigateTo(item.href)}
                              onMouseEnter={() => setSelectedIndex(flatIndex)}
                              className={cn(
                                "flex w-full items-start gap-3 rounded-xl px-3 py-2.5 text-left transition-colors",
                                isSelected
                                  ? "bg-zinc-800/90 text-white"
                                  : "text-zinc-300 hover:bg-zinc-800/50 hover:text-white"
                              )}
                            >
                              <div className={cn(
                                "p-1.5 rounded-lg border mt-0.5 shrink-0",
                                isSelected 
                                  ? "bg-blue-600/20 border-blue-500/40 text-blue-400" 
                                  : "bg-zinc-900 border-zinc-800 text-zinc-400"
                              )}>
                                <IconComponent className="h-4 w-4" />
                              </div>
                              <div className="flex-1 min-w-0">
                                <div className="text-xs font-semibold text-zinc-200 truncate">
                                  {item.title}
                                </div>
                                <div className="text-[11px] text-zinc-400 line-clamp-1 mt-0.5">
                                  {item.subtitle}
                                </div>
                              </div>
                              {isSelected && (
                                <CornerDownLeft className="h-3.5 w-3.5 text-zinc-400 shrink-0 self-center ml-2" />
                              )}
                            </button>
                          )
                        })}
                      </div>
                    </div>
                  )
                })}
              </div>
            )
          ) : (
            /* Ask AI View */
            <div className="py-2 px-2 space-y-4">
              <div className="text-xs font-semibold text-zinc-400 px-2">
                Recommended Questions:
              </div>
              <div className="space-y-2">
                {AI_SUGGESTIONS.map((sug) => (
                  <button
                    key={sug.query}
                    onClick={() => handleAskAI(sug)}
                    className="flex w-full items-center justify-between p-3 rounded-xl border border-zinc-800 bg-zinc-900/60 hover:bg-zinc-800 hover:border-zinc-700 text-left transition-colors group"
                  >
                    <div className="flex items-center gap-2.5 text-xs font-medium text-zinc-200">
                      <Sparkles className="h-3.5 w-3.5 text-blue-400 shrink-0" />
                      <span>{sug.query}</span>
                    </div>
                    <ArrowRight className="h-3.5 w-3.5 text-zinc-500 group-hover:text-zinc-200 group-hover:translate-x-0.5 transition-transform" />
                  </button>
                ))}
              </div>

              {aiAnswer && (
                <div className="mt-4 p-4 rounded-xl border border-blue-500/30 bg-blue-950/20 text-xs text-zinc-200 space-y-3 animate-in fade-in-50">
                  <div className="font-semibold text-blue-300 flex items-center gap-2">
                    <CheckCircle2 className="h-4 w-4 text-emerald-400" />
                    <span>AI Answer: {aiAnswer.query}</span>
                  </div>
                  <p className="leading-relaxed text-zinc-300">
                    {aiAnswer.answer}
                  </p>
                  <div className="pt-2 border-t border-blue-900/50 flex justify-between items-center">
                    <button
                      onClick={() => navigateTo(aiAnswer.link)}
                      className="text-xs text-blue-400 hover:underline flex items-center gap-1 font-semibold"
                    >
                      <span>Read Documentation</span>
                      <ArrowRight className="h-3 w-3" />
                    </button>
                    <span className="text-[10px] text-zinc-500 font-mono">source: Lakebase RLS &amp; ONNX</span>
                  </div>
                </div>
              )}
            </div>
          )}
        </div>

        {/* Footer Bar matching Expo Docs Screenshot 2 */}
        <div className="flex items-center justify-between border-t border-zinc-800 bg-[#0e1115] px-4 py-2.5 text-[11px] text-zinc-400">
          <div className="flex items-center gap-4">
            <div className="flex items-center gap-1.5">
              <kbd className="rounded border border-zinc-700 bg-zinc-800 px-1 py-0.5 text-[10px] font-mono">↵</kbd>
              <span>to select</span>
            </div>
            <div className="flex items-center gap-1.5">
              <kbd className="rounded border border-zinc-700 bg-zinc-800 px-1 py-0.5 text-[10px] font-mono">↑</kbd>
              <kbd className="rounded border border-zinc-700 bg-zinc-800 px-1 py-0.5 text-[10px] font-mono">↓</kbd>
              <span>to navigate</span>
            </div>
            <div className="flex items-center gap-1.5">
              <kbd className="rounded border border-zinc-700 bg-zinc-800 px-1 py-0.5 text-[10px] font-mono">tab</kbd>
              <span>to switch mode</span>
            </div>
            <div className="flex items-center gap-1.5">
              <kbd className="rounded border border-zinc-700 bg-zinc-800 px-1 py-0.5 text-[10px] font-mono">esc</kbd>
              <span>to close</span>
            </div>
          </div>
          <div className="hidden sm:flex items-center gap-1 text-zinc-400 font-mono text-[10px]">
            <span>Search by</span>
            <span className="font-semibold text-zinc-300">algolia</span>
          </div>
        </div>
      </div>
    </div>
  )
}
