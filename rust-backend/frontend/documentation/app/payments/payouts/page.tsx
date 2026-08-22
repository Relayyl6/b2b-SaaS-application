"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, DollarSign, Wallet, TrendingUp, Clock, CheckCircle, AlertCircle } from "lucide-react"
import { cn, formatCurrency, formatDate, getStatusColor } from "@/lib/utils"

export default function PayoutsPage() {
  const { toggle, isOpen } = useSidebar()

  const payouts = [
    { id: "POT-001", supplier: "AudioTech", amount: 12450.00, period: "2026-08-01 - 2026-08-14", status: "paid", date: "2026-08-15T10:00:00" },
    { id: "POT-002", supplier: "WearableCo", amount: 8760.50, period: "2026-08-01 - 2026-08-14", status: "processing", date: "2026-08-14T16:30:00" },
    { id: "POT-003", supplier: "TechGear", amount: 3450.00, period: "2026-07-16 - 2026-07-31", status: "paid", date: "2026-08-01T09:00:00" },
    { id: "POT-004", supplier: "OfficePlus", amount: 2345.75, period: "2026-07-16 - 2026-07-31", status: "failed", date: "2026-08-01T11:15:00" },
    { id: "POT-005", supplier: "GameOn", amount: 5670.00, period: "2026-08-01 - 2026-08-14", status: "pending", date: "2026-08-14T22:00:00" },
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
              <h1 className="text-xl font-semibold">Supplier Payouts</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <DollarSign className="h-4 w-4" />
                Initiate Payout
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-4">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Payouts</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">{formatCurrency(32676.25)}</div>
                <p className="text-xs text-muted-foreground">This period</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Pending</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-yellow-600">{formatCurrency(5670.00)}</div>
                <p className="text-xs text-muted-foreground">1 payout</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Processing</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-blue-600">{formatCurrency(8760.50)}</div>
                <p className="text-xs text-muted-foreground">In transit</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Failed</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-red-600">{formatCurrency(2345.75)}</div>
                <p className="text-xs text-muted-foreground">Need attention</p>
              </CardContent>
            </Card>
          </div>

          <Card>
            <CardHeader>
              <CardTitle>Payout History</CardTitle>
              <CardDescription>
                Stripe Connect payouts to suppliers
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Payout ID</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Period</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Date</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {payouts.map((payout) => (
                    <TableRow key={payout.id}>
                      <TableCell className="font-medium">{payout.id}</TableCell>
                      <TableCell>{payout.supplier}</TableCell>
                      <TableCell>{formatCurrency(payout.amount)}</TableCell>
                      <TableCell className="text-xs">{payout.period}</TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(payout.status) as any}>
                          {payout.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(payout.date)}</TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="sm">View</Button>
                          {payout.status === 'failed' && (
                            <Button variant="outline" size="sm">Retry</Button>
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