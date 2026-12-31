"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Menu, TrendingUp, TrendingDown, Activity, DollarSign, Users, Package, AlertCircle, CheckCircle, XCircle } from "lucide-react"
import { cn, formatCurrency, formatDate, getStatusColor } from "@/lib/utils"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"

export default function DashboardPage() {
  const { toggle, isOpen } = useSidebar()
  const metrics = [
    { title: "Total Sales", value: ",892", change: "+12.5%", icon: DollarSign, trend: "up" },
    { title: "Active Suppliers", value: "48", change: "+3", icon: Users, trend: "up" },
    { title: "Failed Webhooks", value: "7", change: "-2", icon: Activity, trend: "down" },
    { title: "Pending KYC", value: "12", change: "+5", icon: AlertCircle, trend: "up" },
  ]
  const recentOrders = [
    { id: "ORD-001", customer: "Acme Corp", amount: 1250.00, status: "paid", date: "2026-08-23T10:30:00" },
    { id: "ORD-002", customer: "TechSupply Inc", amount: 3420.50, status: "shipped", date: "2026-08-23T09:15:00" },
    { id: "ORD-003", customer: "Global Dropship", amount: 890.00, status: "pending", date: "2026-08-22T16:45:00" },
    { id: "ORD-004", customer: "Eco Essentials", amount: 2345.75, status: "delivered", date: "2026-08-22T14:20:00" },
    { id: "ORD-005", customer: "Retail Partners", amount: 5670.00, status: "cancelled", date: "2026-08-21T11:00:00" },
  ]
  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}><Menu className="h-5 w-5" /></Button>
              <h1 className="text-xl font-semibold">Dashboard</h1>
            </div>
            <div className="flex items-center gap-4">
              <Badge variant="outline" className="gap-1"><span className="h-2 w-2 rounded-full bg-green-500" />API: Online</Badge>
              <span className="text-sm text-muted-foreground">Tenant: dropshipper-01</span>
            </div>
          </div>
        </header>
        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
            {metrics.map((metric) => (
              <Card key={metric.title}>
                <CardHeader className="flex flex-row items-center justify-between pb-2">
                  <CardTitle className="text-sm font-medium">{metric.title}</CardTitle>
                  <metric.icon className="h-4 w-4 text-muted-foreground" />
                </CardHeader>
                <CardContent>
                  <div className="text-2xl font-bold">{metric.value}</div>
                  <p className="flex items-center gap-1 text-xs">
                    {metric.trend === "up" ? <TrendingUp className="h-3 w-3 text-green-500" /> : <TrendingDown className="h-3 w-3 text-red-500" />}
                    <span className={metric.trend === "up" ? "text-green-500" : "text-red-500"}>{metric.change}</span>
                    <span className="text-muted-foreground">from last week</span>
                  </p>
                </CardContent>
              </Card>
            ))}
          </div>
          <Card>
            <CardHeader>
              <CardTitle>Real-time Event Throughput</CardTitle>
              <CardDescription>Live metrics from /analytics service</CardDescription>
            </CardHeader>
            <CardContent>
              <div className="h-[200px] flex items-center justify-center border-2 border-dashed rounded-lg">
                <div className="text-center text-muted-foreground">
                  <Activity className="h-8 w-8 mx-auto mb-2" />
                  <p>Chart: Events per minute</p>
                  <p className="text-xs">Connected to analytics service (port 3007)</p>
                </div>
              </div>
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle>Recent Orders</CardTitle>
              <CardDescription>Latest orders from your dropshipping store</CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Order ID</TableHead>
                    <TableHead>Customer</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Date</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {recentOrders.map((order) => (
                    <TableRow key={order.id}>
                      <TableCell className="font-medium">{order.id}</TableCell>
                      <TableCell>{order.customer}</TableCell>
                      <TableCell>{formatCurrency(order.amount)}</TableCell>
                      <TableCell><Badge variant={getStatusColor(order.status) as any}>{order.status}</Badge></TableCell>
                      <TableCell>{formatDate(order.date)}</TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </CardContent>
          </Card>
        </main>
      </div>
    </div>
  )
}