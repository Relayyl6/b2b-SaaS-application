"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Package, Truck, CheckCircle, Clock, AlertCircle, Printer, Send, MoreVertical } from "lucide-react"
import { cn, formatCurrency, formatDate, getStatusColor } from "@/lib/utils"

export default function FulfillmentPage() {
  const { toggle, isOpen } = useSidebar()

  const orders = [
    { id: "ORD-001", customer: "Acme Corp", items: 3, amount: 1250.00, status: "processing", date: "2026-08-23T10:30:00", shipping: "UPS", tracking: "1Z999AA10123456784" },
    { id: "ORD-002", customer: "TechSupply Inc", items: 5, amount: 3420.50, status: "picking", date: "2026-08-23T09:15:00", shipping: "FedEx", tracking: null },
    { id: "ORD-003", customer: "Global Dropship", items: 2, amount: 890.00, status: "packing", date: "2026-08-22T16:45:00", shipping: "DHL", tracking: null },
    { id: "ORD-004", customer: "Eco Essentials", items: 4, amount: 2345.75, status: "shipped", date: "2026-08-22T14:20:00", shipping: "UPS", tracking: "1Z999AA10123456785" },
  ]

  const kanbanColumns = [
    { title: "Picking", count: 3, icon: Package },
    { title: "Packing", count: 2, icon: Package },
    { title: "Ready to Ship", count: 4, icon: CheckCircle },
    { title: "Shipped", count: 6, icon: Truck },
    { title: "Delivered", count: 12, icon: CheckCircle },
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
              <h1 className="text-xl font-semibold">Order Fulfillment</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <Printer className="h-4 w-4" />
                Print Labels
              </Button>
              <Button className="gap-2">
                <Send className="h-4 w-4" />
                Bulk Dispatch
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-5">
            {kanbanColumns.map((column) => (
              <Card key={column.title}>
                <CardHeader className="pb-2">
                  <CardTitle className="text-sm font-medium flex items-center gap-2">
                    <column.icon className="h-4 w-4" />
                    {column.title}
                    <Badge variant="secondary" className="ml-auto">{column.count}</Badge>
                  </CardTitle>
                </CardHeader>
                <CardContent>
                  <div className="space-y-2">
                    <div className="text-2xl font-bold">{column.count}</div>
                    <p className="text-xs text-muted-foreground">Orders in queue</p>
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>

          <Card>
            <CardHeader>
              <CardTitle>Fulfillment Queue</CardTitle>
              <CardDescription>
                Orders ready for processing and shipping
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Order ID</TableHead>
                    <TableHead>Customer</TableHead>
                    <TableHead>Items</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Shipping</TableHead>
                    <TableHead>Tracking</TableHead>
                    <TableHead>Date</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {orders.map((order) => (
                    <TableRow key={order.id}>
                      <TableCell className="font-medium">{order.id}</TableCell>
                      <TableCell>{order.customer}</TableCell>
                      <TableCell>{order.items}</TableCell>
                      <TableCell>{formatCurrency(order.amount)}</TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(order.status) as any}>
                          {order.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{order.shipping}</TableCell>
                      <TableCell>
                        {order.tracking ? (
                          <span className="font-mono text-xs">{order.tracking}</span>
                        ) : (
                          <span className="text-muted-foreground">-</span>
                        )}
                      </TableCell>
                      <TableCell>{formatDate(order.date)}</TableCell>
                      <TableCell className="text-right">
                        <Button variant="ghost" size="icon" className="h-8 w-8">
                          <MoreVertical className="h-4 w-4" />
                        </Button>
                      </TableCell>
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