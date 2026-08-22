"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Plus, Trash2, RefreshCw, Webhook, AlertCircle, CheckCircle, Clock } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"

export default function WebhooksPage() {
  const { toggle, isOpen } = useSidebar()
  const webhooks = [
    { id: "WH-001", url: "https://api.dropshipper.com/webhooks/order", events: ["order.created", "order.status_updated"], status: "active", lastTrigger: "2026-08-23T10:30:00", failures: 0 },
    { id: "WH-002", url: "https://api.dropshipper.com/webhooks/inventory", events: ["supplier.inventory.synced", "inventory.low_stock"], status: "active", lastTrigger: "2026-08-23T09:15:00", failures: 0 },
    { id: "WH-003", url: "https://api.dropshipper.com/webhooks/payments", events: ["payment.success", "payment.failed"], status: "inactive", lastTrigger: "2026-08-22T16:45:00", failures: 3 },
    { id: "WH-004", url: "https://api.dropshipper.com/webhooks/kyc", events: ["kyc.status_updated"], status: "active", lastTrigger: "2026-08-22T14:20:00", failures: 0 },
  ]
  const availableEvents = [
    "supplier.created", "supplier.updated", "supplier.deleted", "kyc.status_updated", "product.created", "product.updated", "supplier.inventory.synced", "inventory.rejected", "inventory.low_stock", "supplier.finance.linked", "payment.success", "payment.failed", "payment.refunded", "order.created", "order.status_updated", "shipment.created", "shipment.dispatched", "shipment.delivered", "shipment.delayed", "supplier.dispute.opened", "supplier.dispute.resolved",
  ]
  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}><Menu className="h-5 w-5" /></Button>
              <h1 className="text-xl font-semibold">Webhook Management</h1>
            </div>
            <Button className="gap-2"><Plus className="h-4 w-4" />Register Endpoint</Button>
          </div>
        </header>
        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Register Webhook Endpoint</CardTitle>
              <CardDescription>Subscribe to events from the global event registry</CardDescription>
            </CardHeader>
            <CardContent>
              <div className="grid gap-4 md:grid-cols-2">
                <div className="space-y-2">
                  <label className="text-sm font-medium">Target URL</label>
                  <Input placeholder="https://api.yourstore.com/webhooks" />
                </div>
                <div className="space-y-2">
                  <label className="text-sm font-medium">Events</label>
                  <select className="w-full rounded-md border border-input bg-background px-3 py-2 text-sm">
                    <option value="">Select events...</option>
                    {availableEvents.map((event) => (<option key={event} value={event}>{event}</option>))}
                  </select>
                </div>
              </div>
              <Button className="mt-4">Create Webhook</Button>
            </CardContent>
          </Card>
          <Card>
            <CardHeader>
              <CardTitle>Registered Webhooks</CardTitle>
              <CardDescription>Manage your webhook endpoints and retry failed deliveries</CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Endpoint</TableHead>
                    <TableHead>Events</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Last Trigger</TableHead>
                    <TableHead>Failures</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {webhooks.map((webhook) => (
                    <TableRow key={webhook.id}>
                      <TableCell className="font-medium max-w-[200px] truncate">{webhook.url}</TableCell>
                      <TableCell>
                        <div className="flex flex-wrap gap-1">
                          {webhook.events.map((event) => (<Badge key={event} variant="outline" className="text-xs">{event}</Badge>))}
                        </div>
                      </TableCell>
                      <TableCell><Badge variant={webhook.status === "active" ? "success" : "destructive"}>{webhook.status}</Badge></TableCell>
                      <TableCell>{formatDate(webhook.lastTrigger)}</TableCell>
                      <TableCell><Badge variant={webhook.failures > 0 ? "destructive" : "success"}>{webhook.failures}</Badge></TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8"><RefreshCw className="h-4 w-4" /></Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8 text-destructive"><Trash2 className="h-4 w-4" /></Button>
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