"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Package, TrendingUp, TrendingDown, AlertCircle, RefreshCw, Plus, Filter } from "lucide-react"
import { cn, formatCurrency } from "@/lib/utils"

export default function InventoryPage() {
  const { toggle, isOpen } = useSidebar()

  const inventoryItems = [
    { id: "INV-001", product: "Wireless Headphones", sku: "WH-001", supplier: "AudioTech", quantity: 145, threshold: 50, status: "healthy" },
    { id: "INV-002", product: "Smart Watch Pro", sku: "SWP-002", supplier: "WearableCo", quantity: 32, threshold: 40, status: "low" },
    { id: "INV-003", product: "USB-C Hub", sku: "USB-003", supplier: "TechGear", quantity: 0, threshold: 20, status: "out_of_stock" },
    { id: "INV-004", product: "Laptop Stand", sku: "LPS-004", supplier: "OfficePlus", quantity: 78, threshold: 30, status: "healthy" },
    { id: "INV-005", product: "Bluetooth Speaker", sku: "BTS-005", supplier: "AudioTech", quantity: 23, threshold: 35, status: "low" },
  ]

  const statusColors = {
    healthy: "success",
    low: "warning",
    out_of_stock: "destructive",
  }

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
              <h1 className="text-xl font-semibold">Inventory Management</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <RefreshCw className="h-4 w-4" />
                Sync CRDT
              </Button>
              <Button className="gap-2">
                <Plus className="h-4 w-4" />
                Add Stock
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-4">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total SKUs</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">243</div>
                <p className="text-xs text-muted-foreground">Across 12 suppliers</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Value</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">{formatCurrency(84753.50)}</div>
                <p className="text-xs text-muted-foreground">At cost</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Low Stock Items</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-yellow-600">12</div>
                <p className="text-xs text-muted-foreground">Below threshold</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Out of Stock</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-red-600">3</div>
                <p className="text-xs text-muted-foreground">Need reorder</p>
              </CardContent>
            </Card>
          </div>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>Current Inventory</CardTitle>
                <CardDescription>
                  Real-time CRDT synced inventory across all suppliers
                </CardDescription>
              </div>
              <div className="flex gap-2">
                <Input placeholder="Search SKU or product..." className="w-64" />
                <Button variant="outline" size="icon">
                  <Filter className="h-4 w-4" />
                </Button>
              </div>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Product</TableHead>
                    <TableHead>SKU</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Quantity</TableHead>
                    <TableHead>Threshold</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {inventoryItems.map((item) => (
                    <TableRow key={item.id}>
                      <TableCell className="font-medium">
                        <div className="flex items-center gap-2">
                          <Package className="h-4 w-4 text-muted-foreground" />
                          {item.product}
                        </div>
                      </TableCell>
                      <TableCell className="font-mono text-xs">{item.sku}</TableCell>
                      <TableCell>{item.supplier}</TableCell>
                      <TableCell>
                        <span className={cn(
                          "font-medium",
                          item.quantity === 0 ? "text-red-600" : 
                          item.quantity < item.threshold ? "text-yellow-600" : 
                          "text-green-600"
                        )}>
                          {item.quantity}
                        </span>
                      </TableCell>
                      <TableCell>{item.threshold}</TableCell>
                      <TableCell>
                        <Badge variant={statusColors[item.status as keyof typeof statusColors] as any}>
                          {item.status.replace('_', ' ')}
                        </Badge>
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="sm">Update</Button>
                          <Button variant="outline" size="sm">Adjust</Button>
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