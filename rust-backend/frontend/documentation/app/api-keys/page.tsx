"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Key, Plus, Copy, Eye, EyeOff, Trash2, RefreshCw, CheckCircle, XCircle } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"
import { useState } from "react"

export default function ApiKeysPage() {
  const { toggle, isOpen } = useSidebar()
  const [showKeys, setShowKeys] = useState<Record<string, boolean>>({})

  const apiKeys = [
    { id: "KEY-001", name: "Production API Key", tenant: "Dropshipper Inc", prefix: "csk_live", scopes: ["orders", "products", "payments"], status: "active", created: "2026-08-01T10:00:00", lastUsed: "2026-08-23T10:30:00" },
    { id: "KEY-002", name: "Test Integration", tenant: "SupplyChain Pro", prefix: "csk_test", scopes: ["inventory", "webhooks"], status: "active", created: "2026-07-28T14:30:00", lastUsed: "2026-08-22T16:45:00" },
    { id: "KEY-003", name: "Analytics Key", tenant: "Global Dropship", prefix: "csk_ana", scopes: ["analytics", "notifications"], status: "pending", created: "2026-07-15T09:00:00", lastUsed: null },
    { id: "KEY-004", name: "Admin Key", tenant: "Eco Essentials", prefix: "csk_adm", scopes: ["admin", "tenants"], status: "revoked", created: "2026-06-20T16:45:00", lastUsed: "2026-07-10T08:30:00" },
    { id: "KEY-005", name: "Webhook Service", tenant: "Tech Retailers", prefix: "csk_web", scopes: ["webhooks", "orders"], status: "active", created: "2026-06-01T11:20:00", lastUsed: "2026-08-22T09:15:00" },
  ]

  const toggleKeyVisibility = (id: string) => {
    setShowKeys(prev => ({ ...prev, [id]: !prev[id] }))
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
              <h1 className="text-xl font-semibold">API Keys</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <Plus className="h-4 w-4" />
                Generate Key
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <div className="grid gap-4 md:grid-cols-4">
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Total Keys</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold">18</div>
                <p className="text-xs text-muted-foreground">Across all tenants</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Active Keys</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-green-600">12</div>
                <p className="text-xs text-muted-foreground">In production</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Expiring Soon</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-yellow-600">3</div>
                <p className="text-xs text-muted-foreground">Within 7 days</p>
              </CardContent>
            </Card>
            <Card>
              <CardHeader className="pb-2">
                <CardTitle className="text-sm font-medium">Revoked</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-2xl font-bold text-red-600">3</div>
                <p className="text-xs text-muted-foreground">Invalidated</p>
              </CardContent>
            </Card>
          </div>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>API Keys Management</CardTitle>
                <CardDescription>
                  Secure access keys with scoped permissions and tenant isolation
                </CardDescription>
              </div>
              <div className="flex gap-2">
                <Button variant="outline" size="sm">
                  <RefreshCw className="h-4 w-4 mr-2" />
                  Rotate All
                </Button>
              </div>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Key ID</TableHead>
                    <TableHead>Name</TableHead>
                    <TableHead>Tenant</TableHead>
                    <TableHead>Prefix</TableHead>
                    <TableHead>Scopes</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Created</TableHead>
                    <TableHead>Last Used</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {apiKeys.map((key) => (
                    <TableRow key={key.id}>
                      <TableCell className="font-medium">{key.id}</TableCell>
                      <TableCell>{key.name}</TableCell>
                      <TableCell>{key.tenant}</TableCell>
                      <TableCell className="font-mono text-xs">{key.prefix}</TableCell>
                      <TableCell>
                        <div className="flex flex-wrap gap-1">
                          {key.scopes.map((scope) => (
                            <Badge key={scope} variant="outline" className="text-xs">
                              {scope}
                            </Badge>
                          ))}
                        </div>
                      </TableCell>
                      <TableCell>
                        <Badge variant={getStatusColor(key.status) as any}>
                          {key.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(key.created)}</TableCell>
                      <TableCell>
                        {key.lastUsed ? formatDate(key.lastUsed) : '-'}
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8" onClick={() => toggleKeyVisibility(key.id)}>
                            {showKeys[key.id] ? <EyeOff className="h-4 w-4" /> : <Eye className="h-4 w-4" />}
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Copy className="h-4 w-4" />
                          </Button>
                          {key.status === 'active' && (
                            <Button variant="ghost" size="icon" className="h-8 w-8 text-destructive">
                              <Trash2 className="h-4 w-4" />
                            </Button>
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