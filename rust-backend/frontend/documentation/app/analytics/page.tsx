"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Menu, TrendingUp, TrendingDown, DollarSign, Users, Package, Activity, BarChart3, Download, Calendar } from "lucide-react"
import { cn, formatCurrency } from "@/lib/utils"

export default function AnalyticsPage() {
  const { toggle, isOpen } = useSidebar()

  const metrics = [
    { title: "Total Revenue", value: "$124,892", change: "+12.5%", trend: "up" },
    { title: "Orders", value: "1,247", change: "+8.3%", trend: "up" },
    { title: "Avg Order Value", value: "$99.87", change: "+3.2%", trend: "up" },
    { title: "Conversion Rate", value: "2.4%", change: "-0.3%", trend: "down" },
    { title: "Active Suppliers", value: "48", change: "+3", trend: "up" },
    { title: "Customer Retention", value: "78.5%", change: "+5.2%", trend: "up" },
  ]

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}>
                <Menu className="h-5 w-5" />
              </Button>
              <h1 className="text-xl font-semibold">Analytics Dashboard</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <Calendar className="h-4 w-4" />
                Last 30 Days
              </Button>
              <Button variant="outline" className="gap-2">
                <Download className="h-4 w-4" />
                Export Report
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-3 lg:grid-cols-6">
            {metrics.map((metric) => (
              <Card key={metric.title}>
                <CardHeader className="pb-2">
                  <CardTitle className="text-sm font-medium">{metric.title}</CardTitle>
                </CardHeader>
                <CardContent>
                  <div className="text-2xl font-bold">{metric.value}</div>
                  <p className="flex items-center gap-1 text-xs">
                    {metric.trend === "up" ? (
                      <TrendingUp className="h-3 w-3 text-green-500" />
                    ) : (
                      <TrendingDown className="h-3 w-3 text-red-500" />
                    )}
                    <span className={metric.trend === "up" ? "text-green-500" : "text-red-500"}>
                      {metric.change}
                    </span>
                    <span className="text-muted-foreground">vs last period</span>
                  </p>
                </CardContent>
              </Card>
            ))}
          </div>

          <div className="grid gap-6 md:grid-cols-2">
            <Card>
              <CardHeader>
                <CardTitle>Revenue Over Time</CardTitle>
                <CardDescription>
                  Daily revenue from orders and subscriptions
                </CardDescription>
              </CardHeader>
              <CardContent>
                <div className="h-[300px] flex items-center justify-center border-2 border-dashed rounded-lg">
                  <div className="text-center text-muted-foreground">
                    <BarChart3 className="h-8 w-8 mx-auto mb-2" />
                    <p>Revenue Chart</p>
                    <p className="text-xs">Connected to /analytics/sales endpoint</p>
                  </div>
                </div>
              </CardContent>
            </Card>

            <Card>
              <CardHeader>
                <CardTitle>Top Performing Suppliers</CardTitle>
                <CardDescription>
                  Revenue and performance metrics
                </CardDescription>
              </CardHeader>
              <CardContent>
                <div className="space-y-4">
                  {[
                    { name: "AudioTech", revenue: 12450, growth: 15.2 },
                    { name: "WearableCo", revenue: 8760, growth: 8.7 },
                    { name: "GameOn", revenue: 5670, growth: 22.1 },
                    { name: "TechGear", revenue: 3450, growth: -3.4 },
                    { name: "OfficePlus", revenue: 2345, growth: 4.5 },
                  ].map((supplier) => (
                    <div key={supplier.name} className="flex items-center gap-4">
                      <div className="flex-1">
                        <div className="flex items-center justify-between">
                          <span className="text-sm font-medium">{supplier.name}</span>
                          <span className="text-sm">{formatCurrency(supplier.revenue)}</span>
                        </div>
                        <div className="mt-1 h-2 w-full bg-muted rounded-full">
                          <div 
                            className="h-2 bg-primary rounded-full" 
                            style={{ width: `${(supplier.revenue / 12450) * 100}%` }}
                          />
                        </div>
                      </div>
                      <Badge variant={supplier.growth > 0 ? "success" : "destructive"}>
                        {supplier.growth > 0 ? '+' : ''}{supplier.growth}%
                      </Badge>
                    </div>
                  ))}
                </div>
              </CardContent>
            </Card>
          </div>
        </main>
      </div>
    </div>
  )
}