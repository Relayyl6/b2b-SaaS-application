"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Badge } from "@/components/ui/badge"
import { Menu, Search, Plus, Edit, Trash2, Eye, Package, MapPin } from "lucide-react"
import { cn, formatCurrency } from "@/lib/utils"

export default function ProductsPage() {
  const { toggle, isOpen } = useSidebar()
  const products = [
    { id: "PRD-001", name: "Wireless Headphones", supplier: "AudioTech", price: 89.99, stock: 145, status: "active" },
    { id: "PRD-002", name: "Smart Watch Pro", supplier: "WearableCo", price: 299.99, stock: 32, status: "active" },
    { id: "PRD-003", name: "USB-C Hub 7-in-1", supplier: "TechGear", price: 45.50, stock: 0, status: "inactive" },
    { id: "PRD-004", name: "Laptop Stand Ergonomic", supplier: "OfficePlus", price: 35.00, stock: 78, status: "active" },
    { id: "PRD-005", name: "Bluetooth Speaker", supplier: "AudioTech", price: 59.99, stock: 23, status: "active" },
  ]
  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}><Menu className="h-5 w-5" /></Button>
              <h1 className="text-xl font-semibold">Product Catalog</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2"><Plus className="h-4 w-4" />Add Product</Button>
            </div>
          </div>
        </header>
        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Product Search</CardTitle>
              <CardDescription>Semantic vector search across product catalog</CardDescription>
            </CardHeader>
            <CardContent>
              <div className="flex gap-4">
                <div className="relative flex-1">
                  <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                  <Input placeholder="Search products... (e.g. 'wireless headphones noise cancelling')" className="pl-9" />
                </div>
                <Button variant="outline">Search</Button>
                <Button variant="outline" className="gap-2"><MapPin className="h-4 w-4" />Vector Search</Button>
              </div>
            </CardContent>
          </Card>
          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>All Products</CardTitle>
                <CardDescription>Manage your product catalog and inventory</CardDescription>
              </div>
              <div className="flex gap-2">
                <Button variant="outline" size="sm">Bulk Import</Button>
                <Button variant="outline" size="sm">Export</Button>
              </div>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Product</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Price</TableHead>
                    <TableHead>Stock</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {products.map((product) => (
                    <TableRow key={product.id}>
                      <TableCell className="font-medium">
                        <div className="flex items-center gap-2"><Package className="h-4 w-4 text-muted-foreground" />{product.name}</div>
                      </TableCell>
                      <TableCell>{product.supplier}</TableCell>
                      <TableCell>{formatCurrency(product.price)}</TableCell>
                      <TableCell><Badge variant={product.stock > 50 ? "success" : product.stock > 0 ? "warning" : "destructive"}>{product.stock}</Badge></TableCell>
                      <TableCell><Badge variant={product.status === "active" ? "success" : "secondary"}>{product.status}</Badge></TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8"><Eye className="h-4 w-4" /></Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8"><Edit className="h-4 w-4" /></Button>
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