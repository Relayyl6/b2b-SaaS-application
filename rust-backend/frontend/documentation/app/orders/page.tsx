"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Truck, Package, CheckCircle, XCircle, Clock, Eye, RefreshCw } from "lucide-react"
import { cn, formatCurrency, formatDate, getStatusColor } from "@/lib/utils"

export default function OrdersPage() {
  const { toggle, isOpen } = useSidebar()
  const orders = [
    { id: "ORD-001", customer: "Acme Corp", amount: 1250.00, status: "paid", date: "2026-08-23T10:30:00", items: 3, shipping: "UPS" },
    { id: "ORD-002", customer: "TechSupply Inc", amount: 3420.50, status: "shipped", date: "2026-08-23T09:15:00", items: 5, shipping: "FedEx" },
    { id: "ORD-003", customer: "Global Dropship", amount: 890.00, status: "pending", date: "2026-08-22T16:45:00", items: 2, shipping: "-" },
    { id: "ORD-004", customer: "Eco Essentials", amount: 2345.75, status: "delivered", date: "2026-08-22T14:20:00", items: 4, shipping: "DHL" },
    { id: "ORD-005", customer: "Retail Partners", amount: 5670.00, status: "cancelled", date: "2026-08-21T11:00:00", items: 8, shipping: "-" },
    { id: "ORD-006", customer: "Smart Solutions", amount: 1780.25, status: "processing", date: "2026-08-21T09:30:00", items: 3, shipping: "UPS" },
  ]
  const statusCounts = { pending: 1, processing: 1, paid: 1, shipped: 1, delivered: 1, cancelled: 1 }

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}><Menu className="h-5 w-5" /></Button>
              <h1 className="text-xl font-semibold">Order Management</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2"><RefreshCw className="h-4 w-4" />Sync Orders</Button>
            </div>
          </div>
        </header>
        <main className="p-6 space-y-6">
          <div className="grid gap-4 grid-cols-2 md:grid-cols-3 lg:grid-cols-6">
            {Object.entries(statusCounts).map(([status, count]) => (
              <Card key={status} className="text-center">
                <CardContent className="p-4">
                  <div className="text-2xl font-bold">{count}</div>
                  <p className="text-xs capitalize text-muted-foreground">{status}</p>
                </CardContent>
              </Card>
            ))}
          </div>
          <Card>
            <CardHeader>
              <CardTitle>All Orders</CardTitle>
              <CardDescription>Full order lifecycle from pending to delivered</CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Order ID</TableHead>
                    <TableHead>Customer</TableHead>
                    <TableHead>Items</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Shipping</TableHead>
                    <TableHead>Status</TableHead>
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
                      <TableCell>{order.shipping}</TableCell>
                      <TableCell><Badge variant={getStatusColor(order.status) as any}>{order.status}</Badge></TableCell>
                      <TableCell>{formatDate(order.date)}</TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8"><Eye className="h-4 w-4" /></Button>
                          {order.status === "pending" && <Button variant="ghost" size="icon" className="h-8 w-8"><Truck className="h-4 w-4" /></Button>}
                        </div>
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