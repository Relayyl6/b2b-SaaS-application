import Link from 'next/link';

export default function DashboardLayout({ children }: { children: React.ReactNode }) {
  return (
    <div className="flex min-h-screen w-full bg-background">
      {/* Sidebar Navigation */}
      <aside className="w-64 border-r border-border bg-card">
        <div className="flex h-14 items-center px-4 font-semibold text-lg border-b border-border text-foreground">
          CaaS Admin
        </div>
        <nav className="flex flex-col gap-1 p-4">
          <div className="text-[10px] font-bold tracking-widest text-muted-foreground uppercase mb-2">Account</div>
          <Link href="/dashboard" className="px-3 py-2 rounded-md bg-muted text-sm font-medium text-foreground">
            Overview
          </Link>
          <Link href="/dashboard/products" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            Products
          </Link>
          <Link href="/dashboard/orders" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            Orders
          </Link>
          <Link href="/dashboard/customers" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            Customers
          </Link>

          <div className="text-[10px] font-bold tracking-widest text-muted-foreground uppercase mt-6 mb-2">Settings</div>
          <Link href="/dashboard/settings" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            Tenant Configuration
          </Link>
          <Link href="/dashboard/keys" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            API Keys
          </Link>
          <Link href="/dashboard/webhooks" className="px-3 py-2 rounded-md text-sm font-medium text-muted-foreground hover:bg-muted/50 hover:text-foreground">
            Webhooks
          </Link>
        </nav>
      </aside>

      {/* Main Content Canvas */}
      <main className="flex-1 flex flex-col">
        {/* Top Header */}
        <header className="h-14 border-b border-border bg-card flex items-center px-6 justify-between">
          <div className="text-sm font-medium text-muted-foreground flex gap-2 items-center">
            <span>Acme Corp</span>
            <span>/</span>
            <span className="text-foreground bg-muted px-2 py-1 rounded-full text-xs">Production</span>
          </div>
          <button className="bg-primary text-primary-foreground hover:bg-primary/90 px-4 py-1.5 rounded-full text-sm font-medium transition-colors">
            Create Order +
          </button>
        </header>

        {/* Dashboard Content */}
        <div className="p-8 flex-1 overflow-auto">
          {children}
        </div>
      </main>
    </div>
  );
}