"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Building2, Plus, Search, Eye, Edit, MoreVertical, Star, MapPin } from "lucide-react"
import { cn, formatCurrency } from "@/lib/utils"

export default function SuppliersPage() {
  const { toggle, isOpen } = useSidebar()

  const suppliers = [
    { id: "SUP-001", name: "AudioTech", category: "Electronics", rating: 4.8, location: "San Francisco, CA", products: 145, status: "active", revenue: 12450.00 },
    { id: "SUP-002", name: "WearableCo", category: "Wearables", rating: 4.6, location: "Austin, TX", products: 78, status: "active", revenue: 8760.50 },
    { id: "SUP-003", name: "TechGear", category: "Accessories", rating: 4.2, location: "Seattle, WA", products: 56, status: "pending_kyc", revenue: 3450.00 },
    { id: "SUP-004", name: "OfficePlus", category: "Office Supplies", rating: 3.9, location: "Chicago, IL", products: 32, status: "active", revenue: 2345.75 },
    { id: "SUP-005", name: "GameOn", category: "Gaming", rating: 4.9, location: "Los Angeles, CA", products: 89, status: "suspended", revenue: 5670.00 },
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
              <h1 className="text-xl font-semibold">Supplier Directory</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <Plus className="h-4 w-4" />
                Add Supplier
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Find Suppliers</CardTitle>
              <CardDescription>
                Geospatial search and supplier discovery
              </CardDescription>
            </CardHeader>
            <CardContent>
              <div className="flex gap-4">
                <div className="relative flex-1">
                  <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                  <Input placeholder="Search by name, category, or location..." className="pl-9" />
                </div>
                <Button variant="outline" className="gap-2">
                  <MapPin className="h-4 w-4" />
                  Near Me
                </Button>
                <Button>Search</Button>
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>All Suppliers</CardTitle>
                <CardDescription>
                  Manage supplier relationships and performance
                </CardDescription>
              </div>
              <div className="flex gap-2">
                <Button variant="outline" size="sm">Export</Button>
              </div>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Category</TableHead>
                    <TableHead>Location</TableHead>
                    <TableHead>Rating</TableHead>
                    <TableHead>Products</TableHead>
                    <TableHead>Revenue</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {suppliers.map((supplier) => (
                    <TableRow key={supplier.id}>
                      <TableCell className="font-medium">
                        <div className="flex items-center gap-2">
                          <Building2 className="h-4 w-4 text-muted-foreground" />
                          {supplier.name}
                        </div>
                      </TableCell>
                      <TableCell>{supplier.category}</TableCell>
                      <TableCell>{supplier.location}</TableCell>
                      <TableCell>
                        <span className="flex items-center gap-1">
                          <Star className="h-4 w-4 fill-yellow-400 text-yellow-400" />
                          {supplier.rating}
                        </span>
                      </TableCell>
                      <TableCell>{supplier.products}</TableCell>
                      <TableCell>{formatCurrency(supplier.revenue)}</TableCell>
                      <TableCell>
                        <Badge variant={supplier.status === 'active' ? 'success' : supplier.status === 'pending_kyc' ? 'warning' : 'destructive'}>
                          {supplier.status.replace('_', ' ')}
                        </Badge>
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Eye className="h-4 w-4" />
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Edit className="h-4 w-4" />
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <MoreVertical className="h-4 w-4" />
                          </Button>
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