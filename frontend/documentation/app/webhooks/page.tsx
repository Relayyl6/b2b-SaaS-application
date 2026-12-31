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
    // Commerce & Sagas
    "order.created", "order.saga.started", "order.saga.step_completed", "order.saga.failed", "order.saga.compensated", "order.confirmed", "order.cancelled", "order.fulfilled", "order.split_shipment", "b2b.po.submitted", "b2b.po.tier_approved", "b2b.po.rejected", "b2b.rfq.created", "b2b.rfq.quote_received",
    // Inventory Ledgers
    "inventory.reserved", "inventory.reservation_released", "inventory.reservation_expired", "inventory.low_stock", "inventory.out_of_stock", "inventory.restocked", "inventory.reconciled", "inventory.lot_expired", "inventory.quarantined",
    // FinTech & Payments
    "payment.intent.created", "payment.succeeded", "payment.failed", "payment.cancelled", "payment.refunded", "payment.disputed", "payment.escrow_held", "payment.escrow_released", "payment.payout_scheduled", "payment.payout_paid", "payment.tax_calculated",
    // Logistics & Tracking
    "shipment.created", "shipment.label_printed", "shipment.in_transit", "shipment.out_for_delivery", "shipment.delivered", "shipment.failed_delivery", "shipment.returned", "shipment.customs_hold",
    // Suppliers & KYC
    "supplier.created", "supplier.kyc_submitted", "supplier.kyc_approved", "supplier.kyc_rejected", "supplier.payout_account_linked", "supplier.suspended", "supplier.contract_signed",
    // Product Catalog
    "product.created", "product.updated", "product.deleted", "product.variant_matrix_created", "product.price_updated", "product.assets_optimized",
    // CRM & Net Terms
    "crm.account.onboarded", "crm.net_terms.adjusted", "crm.credit_line.exceeded", "crm.wallet.credited", "crm.churn.alert_raised",
    // AI & Pricing
    "ai.pricing.recalculated", "ai.pricing.margin_floor_hit", "ai.fraud.anomaly_detected", "ai.lead_score.updated", "ai.ticket_triage.classified", "ai.procurement.order_suggested",
    // Growth & Marketing
    "growth.campaign_launched", "growth.cart_pricing_evaluated", "growth.abm_intent.threshold_hit", "growth.attribution_touchpoint_logged",
    // Tenant & SRE
    "tenant.created", "tenant.provisioned", "tenant.quota_exceeded", "user.created", "user.role_changed", "infra.failover.triggered", "infra.circuit_breaker.opened", "security.key_rotated", "security.audit_log.merkle_anchored"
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