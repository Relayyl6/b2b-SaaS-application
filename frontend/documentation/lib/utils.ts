import { type ClassValue, clsx } from "clsx"
import { twMerge } from "tailwind-merge"

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs))
}

export function formatCurrency(amount: number) {
  return new Intl.NumberFormat('en-US', { style: 'currency', currency: 'USD' }).format(amount)
}

export function formatDate(date: string | Date) {
  return new Intl.DateTimeFormat('en-US', { year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }).format(new Date(date))
}

export function getStatusColor(status: string) {
  const colors: Record<string, string> = {
    'pending': 'warning', 'processing': 'secondary', 'completed': 'success',
    'cancelled': 'destructive', 'failed': 'destructive', 'active': 'success',
    'inactive': 'secondary', 'verified': 'success', 'unverified': 'warning',
    'shipped': 'default', 'delivered': 'success', 'paid': 'success',
    'refunded': 'warning', 'dispatched': 'default', 'delayed': 'destructive',
    'resolved': 'success', 'open': 'warning',
  }
  return colors[status.toLowerCase()] || 'default'
}