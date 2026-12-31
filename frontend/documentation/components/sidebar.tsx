"use client"

import Link from "next/link"
import { usePathname } from "next/navigation"
import { useSidebar } from "@/components/sidebar-provider"
import { Button } from "@/components/ui/button"
import { Badge } from "@/components/ui/badge"
import {
  Activity,
  BarChart3,
  Bell,
  Box,
  Building2,
  ChevronDown,
  ChevronRight,
  CreditCard,
  Database,
  FileText,
  HelpCircle,
  Key,
  LayoutDashboard,
  LogOut,
  Moon,
  Package,
  Search,
  Server,
  ShieldCheck,
  ShoppingCart,
  Sparkles,
  Sun,
  Terminal,
  TrendingUp,
  Truck,
  Users,
  Webhook,
} from "lucide-react"
import { useTheme } from "next-themes"
import { useEffect, useState } from "react"
import { cn } from "@/lib/utils"

interface NavItem {
  title: string
  href?: string
  icon: React.ReactNode
  children?: NavItem[]
  badge?: string
}

const navItems: NavItem[] = [
  { title: "Dashboard", href: "/", icon: <LayoutDashboard className="h-5 w-5" /> },
  {
    title: "Products",
    icon: <Package className="h-5 w-5" />,
    children: [
      { title: "Catalog", href: "/products", icon: <Package className="h-4 w-4" /> },
      { title: "Search", href: "/products/search", icon: <Search className="h-4 w-4" /> },
      { title: "Inventory", href: "/inventory", icon: <Package className="h-4 w-4" /> },
    ],
  },
  {
    title: "Orders",
    icon: <ShoppingCart className="h-5 w-5" />,
    children: [
      { title: "All Orders", href: "/orders", icon: <ShoppingCart className="h-4 w-4" /> },
      { title: "Fulfillment", href: "/orders/fulfillment", icon: <Truck className="h-4 w-4" /> },
      { title: "Shipments", href: "/shipments", icon: <Truck className="h-4 w-4" /> },
    ],
  },
  {
    title: "Payments",
    icon: <CreditCard className="h-5 w-5" />,
    children: [
      { title: "Transactions", href: "/payments", icon: <CreditCard className="h-4 w-4" /> },
      { title: "Payouts", href: "/payments/payouts", icon: <CreditCard className="h-4 w-4" /> },
    ],
  },
  {
    title: "Suppliers",
    icon: <Building2 className="h-5 w-5" />,
    children: [
      { title: "Directory", href: "/suppliers", icon: <Building2 className="h-4 w-4" /> },
      { title: "KYC Status", href: "/suppliers/kyc", icon: <FileText className="h-4 w-4" /> },
      { title: "Rental Policies", href: "/suppliers/policies", icon: <FileText className="h-4 w-4" /> },
      { title: "Disputes", href: "/suppliers/disputes", icon: <FileText className="h-4 w-4" /> },
    ],
  },
  { title: "Webhooks", href: "/webhooks", icon: <Webhook className="h-5 w-5" />, badge: "3" },
  {
    title: "Analytics",
    icon: <BarChart3 className="h-5 w-5" />,
    badge: "661",
    children: [
      { title: "Overview & Maps", href: "/analytics", icon: <BarChart3 className="h-4 w-4" /> },
      { title: "Core BI & Reports", href: "/analytics/bi", icon: <Activity className="h-4 w-4" />, badge: "111" },
      { title: "CRM", href: "/analytics/crm", icon: <Users className="h-4 w-4" />, badge: "78" },
      { title: "Growth & Campaigns", href: "/analytics/growth", icon: <TrendingUp className="h-4 w-4" />, badge: "88" },
      { title: "AI & Automation", href: "/analytics/ai", icon: <Sparkles className="h-4 w-4" />, badge: "82" },
      { title: "Data & ETL", href: "/analytics/data", icon: <Database className="h-4 w-4" />, badge: "72" },
      { title: "Commerce & RFQs", href: "/analytics/commerce", icon: <ShoppingCart className="h-4 w-4" />, badge: "68" },
      { title: "Infrastructure", href: "/analytics/infrastructure", icon: <Server className="h-4 w-4" />, badge: "56" },
      { title: "Catalog & 3D", href: "/analytics/catalog", icon: <Box className="h-4 w-4" />, badge: "55" },
      { title: "Security & Compliance", href: "/analytics/security", icon: <ShieldCheck className="h-4 w-4" />, badge: "36" },
      { title: "Events & Webhooks", href: "/analytics/events", icon: <Webhook className="h-4 w-4" />, badge: "15" },
      { title: "All 661 Handlers", href: "/analytics/handlers", icon: <Terminal className="h-4 w-4" />, badge: "661" },
    ],
  },
  { title: "Notifications", href: "/notifications", icon: <Bell className="h-5 w-5" />, badge: "12" },
  { title: "Tenant Management", href: "/tenants", icon: <Building2 className="h-5 w-5" /> },
  { title: "API Keys", href: "/api-keys", icon: <Key className="h-5 w-5" /> },
]

export function Sidebar() {
  const pathname = usePathname()
  const { isOpen } = useSidebar()
  const { theme, setTheme } = useTheme()
  const [expandedItems, setExpandedItems] = useState<string[]>(["Products", "Orders", "Suppliers", "Analytics"])

  useEffect(() => {
    if (pathname?.startsWith("/analytics")) {
      setExpandedItems((prev) => (prev.includes("Analytics") ? prev : [...prev, "Analytics"]))
    }
  }, [pathname])

  const toggleExpanded = (title: string) => {
    setExpandedItems((prev) => (prev.includes(title) ? prev.filter((item) => item !== title) : [...prev, title]))
  }

  return (
    <aside className={cn("fixed left-0 top-0 z-40 h-screen transition-all duration-300 border-r bg-background", isOpen ? "w-64" : "w-16")}>
      <div className="flex h-16 items-center border-b px-4">
        <div className="flex items-center gap-2">
          <div className="h-8 w-8 rounded-lg bg-primary" />
          {isOpen && (
            <span className="text-lg font-bold">
              CaaS <span className="text-primary">Platform</span>
            </span>
          )}
        </div>
      </div>
      <div className="flex h-[calc(100vh-4rem)] flex-col overflow-y-auto">
        <nav className="flex-1 space-y-1 p-2">
          {navItems.map((item) => (
            <div key={item.title}>
              {item.children ? (
                <div>
                  <button
                    onClick={() => toggleExpanded(item.title)}
                    className={cn(
                      "flex w-full items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors hover:bg-accent hover:text-accent-foreground",
                      !isOpen && "justify-center"
                    )}
                  >
                    <span className="shrink-0">{item.icon}</span>
                    {isOpen && (
                      <>
                        <span className="flex-1 text-left">{item.title}</span>
                        {item.badge && (
                          <Badge variant="default" className="h-5 px-1.5 text-[10px] font-mono">
                            {item.badge}
                          </Badge>
                        )}
                        {expandedItems.includes(item.title) ? (
                          <ChevronDown className="h-4 w-4" />
                        ) : (
                          <ChevronRight className="h-4 w-4" />
                        )}
                      </>
                    )}
                  </button>
                  {isOpen && expandedItems.includes(item.title) && (
                    <div className="ml-5 mt-1 space-y-0.5 border-l pl-2">
                      {item.children.map((child) => (
                        <Link
                          key={child.href}
                          href={child.href || "#"}
                          className={cn(
                            "flex items-center gap-2 rounded-md px-2.5 py-1.5 text-sm transition-colors",
                            pathname === child.href
                              ? "bg-accent text-accent-foreground font-medium"
                              : "hover:bg-accent/50 text-muted-foreground hover:text-foreground"
                          )}
                        >
                          <span className="shrink-0">{child.icon}</span>
                          <span className="flex-1 truncate text-[13px]">{child.title}</span>
                          {child.badge && (
                            <span className="font-mono text-[10px] text-muted-foreground">{child.badge}</span>
                          )}
                        </Link>
                      ))}
                    </div>
                  )}
                </div>
              ) : (
                <Link
                  href={item.href || "#"}
                  className={cn(
                    "flex items-center gap-2 rounded-md px-3 py-2 text-sm font-medium transition-colors",
                    pathname === item.href
                      ? "bg-accent text-accent-foreground"
                      : "hover:bg-accent hover:text-accent-foreground",
                    !isOpen && "justify-center"
                  )}
                >
                  <span className="shrink-0">{item.icon}</span>
                  {isOpen && (
                    <>
                      <span className="flex-1 text-left">{item.title}</span>
                      {item.badge && (
                        <Badge variant="default" className="h-5 px-1 text-xs">
                          {item.badge}
                        </Badge>
                      )}
                    </>
                  )}
                </Link>
              )}
            </div>
          ))}
        </nav>
        <div className="border-t p-2">
          <div className="flex flex-col gap-1">
            <Button
              variant="ghost"
              size={isOpen ? "default" : "icon"}
              className="justify-start"
              onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            >
              {theme === "dark" ? <Sun className="h-5 w-5" /> : <Moon className="h-5 w-5" />}
              {isOpen && <span className="ml-2">Toggle Theme</span>}
            </Button>
            <Button variant="ghost" size={isOpen ? "default" : "icon"} className="justify-start" asChild>
              <Link href="/docs">
                <HelpCircle className="h-5 w-5" />
                {isOpen && <span className="ml-2">Help & Docs</span>}
              </Link>
            </Button>
            <Button variant="ghost" size={isOpen ? "default" : "icon"} className="justify-start text-destructive hover:text-destructive">
              <LogOut className="h-5 w-5" />
              {isOpen && <span className="ml-2">Logout</span>}
            </Button>
          </div>
        </div>
      </div>
    </aside>
  )
}
