"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, AlertTriangle, CheckCircle, Clock, MessageSquare, Eye, MoreVertical } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"

export default function DisputesPage() {
  const { toggle, isOpen } = useSidebar()

  const disputes = [
    { id: "DSP-001", supplier: "TechGear", orderId: "ORD-003", reason: "Damaged product", amount: 890.00, status: "open", created: "2026-08-20T15:30:00" },
    { id: "DSP-002", supplier: "OfficePlus", orderId: "ORD-004", reason: "Wrong item received", amount: 2345.75, status: "resolved", created: "2026-08-18T09:00:00" },
    { id: "DSP-003", supplier: "AudioTech", orderId: "ORD-001", reason: "Late delivery", amount: 1250.00, status: "pending", created: "2026-08-15T14:20:00" },
    { id: "DSP-004", supplier: "WearableCo", orderId: "ORD-002", reason: "Defective product", amount: 3420.50, status: "open", created: "2026-08-12T11:45:00" },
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
              <h1 className="text-xl font-semibold">Supplier Disputes</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <MessageSquare className="h-4 w-4" />
                Open Dispute
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-4">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Disputes</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">18</div>
                <p className="text-xs text-muted-foreground">All time</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Open</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-red-600">5</div>
                <p className="text-xs text-muted-foreground">Need resolution</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Resolved</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-green-600">10</div>
                <p className="text-xs text-muted-foreground">Closed</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Amount</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">$12,450.50</div>
                <p className="text-xs text-muted-foreground">In dispute</p>
              </CardContent>
            </Card>
          </div>

          <Card>
            <CardHeader>
              <CardTitle>Dispute Resolution</CardTitle>
              <CardDescription>
                Manage supplier disputes and mediation
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Dispute ID</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Order ID</TableHead>
                    <TableHead>Reason</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Created</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {disputes.map((dispute) => (
                    <TableRow key={dispute.id}>
                      <TableCell className="font-medium">{dispute.id}</TableCell>
                      <TableCell>{dispute.supplier}</TableCell>
                      <TableCell>{dispute.orderId}</TableCell>
                      <TableCell>{dispute.reason}</TableCell>
                      <TableCell>${dispute.amount.toFixed(2)}</TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(dispute.status) as any}>
                          {dispute.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(dispute.created)}</TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Eye className="h-4 w-4" />
                          </Button>
                          {dispute.status === 'open' && (
                            <Button variant="outline" size="sm">Resolve</Button>
                          )}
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