"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Building2, Plus, Search, Eye, Edit, MoreVertical, Key, Users } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"

export default function TenantsPage() {
  const { toggle, isOpen } = useSidebar()

  const tenants = [
    { id: "TNT-001", name: "Dropshipper Inc", slug: "dropshipper-inc", status: "active", users: 12, apiKeys: 5, created: "2026-08-01T10:00:00" },
    { id: "TNT-002", name: "SupplyChain Pro", slug: "supplychain-pro", status: "active", users: 8, apiKeys: 3, created: "2026-07-28T14:30:00" },
    { id: "TNT-003", name: "Global Dropship", slug: "global-dropship", status: "pending", users: 3, apiKeys: 1, created: "2026-07-15T09:00:00" },
    { id: "TNT-004", name: "Eco Essentials", slug: "eco-essentials", status: "suspended", users: 0, apiKeys: 0, created: "2026-06-20T16:45:00" },
    { id: "TNT-005", name: "Tech Retailers", slug: "tech-retailers", status: "active", users: 6, apiKeys: 2, created: "2026-06-01T11:20:00" },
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
              <h1 className="text-xl font-semibold">Tenant Management</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <Plus className="h-4 w-4" />
                Create Tenant
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Multi-Tenant Management</CardTitle>
              <CardDescription>
                Isolated tenants with RLS and separate PostgreSQL schemas
              </CardDescription>
            </CardHeader>
            <CardContent>
              <div className="flex gap-4">
                <div className="relative flex-1">
                  <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                  <Input placeholder="Search tenants by name or slug..." className="pl-9" />
                </div>
                <Button>Search</Button>
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>All Tenants</CardTitle>
                <CardDescription>
                  Control plane tenant management with RLS isolation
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
                    <TableHead>Tenant ID</TableHead>
                    <TableHead>Name</TableHead>
                    <TableHead>Slug</TableHead>
                    <TableHead>Users</TableHead>
                    <TableHead>API Keys</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Created</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {tenants.map((tenant) => (
                    <TableRow key={tenant.id}>
                      <TableCell className="font-medium">{tenant.id}</TableCell>
                      <TableCell>
                        <div className="flex items-center gap-2">
                          <Building2 className="h-4 w-4 text-muted-foreground" />
                          {tenant.name}
                        </div>
                      </TableCell>
                      <TableCell className="font-mono text-xs">{tenant.slug}</TableCell>
                      <TableCell>
                        <span className="flex items-center gap-1">
                          <Users className="h-4 w-4" />
                          {tenant.users}
                        </span>
                      </TableCell>
                      <TableCell>
                        <span className="flex items-center gap-1">
                          <Key className="h-4 w-4" />
                          {tenant.apiKeys}
                        </span>
                      </TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(tenant.status) as any}>
                          {tenant.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(tenant.created)}</TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Eye className="h-4 w-4" />
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Edit className="h-4 w-4" />
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Key className="h-4 w-4" />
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