"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, CreditCard, DollarSign, ArrowUp, ArrowDown, RefreshCw, Download } from "lucide-react"
import { cn, formatCurrency, formatDate, getStatusColor } from "@/lib/utils"

export default function PaymentsPage() {
  const { toggle, isOpen } = useSidebar()

  const transactions = [
    { id: "PAY-001", orderId: "ORD-001", amount: 1250.00, type: "charge", status: "succeeded", method: "Stripe", date: "2026-08-23T10:30:00" },
    { id: "PAY-002", orderId: "ORD-002", amount: 3420.50, type: "charge", status: "pending", method: "Stripe", date: "2026-08-23T09:15:00" },
    { id: "PAY-003", orderId: "ORD-003", amount: 890.00, type: "refund", status: "succeeded", method: "Stripe", date: "2026-08-22T16:45:00" },
    { id: "PAY-004", orderId: "ORD-004", amount: 2345.75, type: "payout", status: "processing", method: "Stripe Connect", date: "2026-08-22T14:20:00" },
    { id: "PAY-005", orderId: "ORD-005", amount: 5670.00, type: "charge", status: "failed", method: "Stripe", date: "2026-08-21T11:00:00" },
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
              <h1 className="text-xl font-semibold">Payment Transactions</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <Download className="h-4 w-4" />
                Export
              </Button>
              <Button variant="outline" className="gap-2">
                <RefreshCw className="h-4 w-4" />
                Sync
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-4">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Revenue</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">{formatCurrency(124892.75)}</div>
                <p className="text-xs text-muted-foreground">This month</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Pending</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-yellow-600">{formatCurrency(3420.50)}</div>
                <p className="text-xs text-muted-foreground">2 transactions</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Refunds</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-red-600">{formatCurrency(890.00)}</div>
                <p className="text-xs text-muted-foreground">This month</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Payouts</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-green-600">{formatCurrency(2345.75)}</div>
                <p className="text-xs text-muted-foreground">Processing</p>
              </CardContent>
            </Card>
          </div>

          <Card>
            <CardHeader>
              <CardTitle>All Transactions</CardTitle>
              <CardDescription>
                Stripe Connect integrated payment processing
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Transaction ID</TableHead>
                    <TableHead>Order ID</TableHead>
                    <TableHead>Type</TableHead>
                    <TableHead>Amount</TableHead>
                    <TableHead>Method</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Date</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {transactions.map((tx) => (
                    <TableRow key={tx.id}>
                      <TableCell className="font-medium">{tx.id}</TableCell>
                      <TableCell>{tx.orderId}</TableCell>
                      <TableCell>
                        <Badge variant={tx.type === 'charge' ? 'default' : tx.type === 'refund' ? 'destructive' : 'secondary'}>
                          {tx.type}
                        </Badge>
                      </TableCell>
                      <TableCell>
                        <span className={cn(
                          "font-medium",
                          tx.type === 'refund' ? 'text-red-600' :
                          tx.type === 'payout' ? 'text-green-600' : ''
                        )}>
                          {tx.type === 'refund' ? '-' : ''}{formatCurrency(tx.amount)}
                        </span>
                      </TableCell>
                      <TableCell>{tx.method}</TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(tx.status) as any}>
                          {tx.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(tx.date)}</TableCell>
                      <TableCell className="text-right">
                        <Button variant="ghost" size="sm">View</Button>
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