"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, FileText, Plus, Edit, Trash2, CheckCircle, XCircle, Clock } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"

export default function RentalPoliciesPage() {
  const { toggle, isOpen } = useSidebar()

  const policies = [
    { id: "POL-001", supplier: "AudioTech", name: "Standard Rental", duration: "7 days", price: 15.00, status: "active", created: "2026-08-01T10:00:00" },
    { id: "POL-002", supplier: "WearableCo", name: "Premium Rental", duration: "14 days", price: 25.00, status: "active", created: "2026-07-28T14:30:00" },
    { id: "POL-003", supplier: "TechGear", name: "Basic Rental", duration: "3 days", price: 8.00, status: "inactive", created: "2026-07-15T09:00:00" },
    { id: "POL-004", supplier: "OfficePlus", name: "Corporate Rental", duration: "30 days", price: 45.00, status: "active", created: "2026-06-20T16:45:00" },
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
              <h1 className="text-xl font-semibold">Rental Policies</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button className="gap-2">
                <Plus className="h-4 w-4" />
                Create Policy
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Supplier Rental Policies</CardTitle>
              <CardDescription>
                Configure rental terms and pricing per supplier
              </CardDescription>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Policy ID</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Name</TableHead>
                    <TableHead>Duration</TableHead>
                    <TableHead>Price</TableHead>
                    <TableHead>Status</TableHead>
                    <TableHead>Created</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {policies.map((policy) => (
                    <TableRow key={policy.id}>
                      <TableCell className="font-medium">{policy.id}</TableCell>
                      <TableCell>{policy.supplier}</TableCell>
                      <TableCell>{policy.name}</TableCell>
                      <TableCell>{policy.duration}</TableCell>
                      <TableCell>${policy.price.toFixed(2)}/day</TableCell>
                      <TableCell>
                        <Badge variant={policy.status === 'active' ? 'success' : 'secondary'}>
                          {policy.status}
                        </Badge>
                      </TableCell>
                      <TableCell>{formatDate(policy.created)}</TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Edit className="h-4 w-4" />
                          </Button>
                          <Button variant="ghost" size="icon" className="h-8 w-8 text-destructive">
                            <Trash2 className="h-4 w-4" />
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