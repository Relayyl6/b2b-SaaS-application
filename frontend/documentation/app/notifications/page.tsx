"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Badge } from "@/components/ui/badge"
import { Menu, Bell, Check, X, AlertCircle, Info, Clock, Filter, CheckCircle2, XCircle } from "lucide-react"
import { cn, formatDate, getStatusColor } from "@/lib/utils"

export default function NotificationsPage() {
  const { toggle, isOpen } = useSidebar()

  const notifications = [
    { id: "NOT-001", type: "kyc", title: "KYC Status Updated", message: "TechGear's KYC verification has been approved", supplier: "TechGear", read: false, date: "2026-08-23T10:30:00" },
    { id: "NOT-002", type: "inventory", title: "Low Stock Alert", message: "Wireless Headphones (SKU: WH-001) is below threshold", supplier: "AudioTech", read: false, date: "2026-08-23T09:15:00" },
    { id: "NOT-003", type: "order", title: "New Order Received", message: "Order ORD-003 has been placed by Global Dropship", supplier: "TechGear", read: true, date: "2026-08-22T16:45:00" },
    { id: "NOT-004", type: "payment", title: "Payment Succeeded", message: "Payment PAY-001 for order ORD-001 was successful", supplier: "AudioTech", read: true, date: "2026-08-22T14:20:00" },
    { id: "NOT-005", type: "shipment", title: "Shipment Delayed", message: "Shipment SHP-004 to Houston, TX is delayed", supplier: "OfficePlus", read: false, date: "2026-08-21T11:00:00" },
  ]

  const notificationTypes = {
    kyc: { label: "KYC", icon: CheckCircle2, color: "success" },
    inventory: { label: "Inventory", icon: AlertCircle, color: "warning" },
    order: { label: "Order", icon: Info, color: "default" },
    payment: { label: "Payment", icon: CheckCircle2, color: "success" },
    shipment: { label: "Shipment", icon: Clock, color: "warning" },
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
              <h1 className="text-xl font-semibold">Notifications</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <Filter className="h-4 w-4" />
                Filter
              </Button>
              <Button variant="outline" className="gap-2">
                <Check className="h-4 w-4" />
                Mark All Read
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>All Notifications</CardTitle>
              <CardDescription>
                Real-time events from the global event registry
              </CardDescription>
            </CardHeader>
            <CardContent>
              <div className="space-y-4">
                {notifications.map((notification) => {
                  const type = notificationTypes[notification.type as keyof typeof notificationTypes]
                  const Icon = type?.icon || Info
                  
                  return (
                    <div 
                      key={notification.id}
                      className={cn(
                        "flex items-start gap-4 p-4 rounded-lg border transition-colors",
                        !notification.read ? "bg-muted/50 border-primary/20" : "bg-background"
                      )}
                    >
                      <div className={cn(
                        "p-2 rounded-full",
                        !notification.read ? "bg-primary/10" : "bg-muted"
                      )}>
                        <Icon className={cn(
                          "h-5 w-5",
                          !notification.read ? "text-primary" : "text-muted-foreground"
                        )} />
                      </div>
                      <div className="flex-1">
                        <div className="flex items-center gap-2">
                          <h4 className="font-medium">{notification.title}</h4>
                          {!notification.read && (
                            <Badge variant="default" className="h-5 px-1 text-xs">New</Badge>
                          )}
                          <Badge variant="outline" className="ml-auto">
                            {type?.label || notification.type}
                          </Badge>
                        </div>
                        <p className="text-sm text-muted-foreground mt-1">
                          {notification.message}
                        </p>
                        <div className="flex items-center gap-4 mt-2 text-xs text-muted-foreground">
                          <span>{notification.supplier}</span>
                          <span>•</span>
                          <span>{formatDate(notification.date)}</span>
                        </div>
                      </div>
                      <div className="flex items-center gap-2">
                        {!notification.read && (
                          <Button variant="ghost" size="icon" className="h-8 w-8">
                            <Check className="h-4 w-4" />
                          </Button>
                        )}
                        <Button variant="ghost" size="icon" className="h-8 w-8 text-destructive">
                          <X className="h-4 w-4" />
                        </Button>
                      </div>
                    </div>
                  )
                })}
              </div>
            </CardContent>
          </Card>
        </main>
      </div>
    </div>
  )
}