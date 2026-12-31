'use client';
import { useEffect, useState } from 'react';
import Link from 'next/link';
import { ArrowUpRight, AlertCircle } from 'lucide-react';
import catalogData from '@/lib/analytics-catalog.json';
import { invokeAnalyticsRoute, loadAuthConfig } from '@/lib/analytics-api';

export default function DashboardPage() {
  const [revenue, setRevenue] = useState<number>(0);
  const [activeOrders, setActiveOrders] = useState<number>(0);
  const [eventsCount, setEventsCount] = useState<number>(0);
  const [loading, setLoading] = useState(true);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    async function loadDashboardData() {
      setLoading(true);
      const auth = loadAuthConfig();
      if (!auth.token.trim()) {
        setNotice('Configure a tenant JWT or API key on the Analytics Command Center to stream live metrics.');
        setLoading(false);
        return;
      }
      const [rev, ord, ev] = await Promise.all([
        invokeAnalyticsRoute<{ data?: { value?: number }[] }>({ method: 'GET', path: '/', query: { metric: 'revenue', window: 'daily', limit: 7 }, auth }),
        invokeAnalyticsRoute<{ data?: { value?: number; count?: number }[] }>({ method: 'GET', path: '/', query: { metric: 'orders', window: 'daily', limit: 7 }, auth }),
        invokeAnalyticsRoute<{ count?: number }>({ method: 'GET', path: '/api/v1/events/store', query: { limit: 1 }, auth }),
      ]);
      if (rev.ok && Array.isArray(rev.data?.data)) {
        setRevenue(rev.data.data.reduce((s, r) => s + (Number(r.value) || 0), 0));
      } else if (!rev.ok) {
        setNotice(`Live metrics unavailable (HTTP ${rev.status || 'ERR'}): ${rev.error}`);
      }
      if (ord.ok && Array.isArray(ord.data?.data)) {
        setActiveOrders(ord.data.data.reduce((s, r) => s + (Number(r.value ?? r.count) || 0), 0));
      }
      if (ev.ok && typeof ev.data?.count === 'number') {
        setEventsCount(ev.data.count);
      }
      setLoading(false);
    }

    void loadDashboardData();
  }, []);

  return (
    <div className="max-w-5xl mx-auto flex flex-col gap-8">
      <div className="flex items-start justify-between gap-4">
        <div className="flex flex-col gap-2">
          <h1 className="text-3xl font-light tracking-tight text-foreground">Welcome back, Admin</h1>
          <p className="text-muted-foreground text-sm">Live multi-tenant telemetry from the CaaS Analytics microservice.</p>
        </div>
        <Link
          href="/analytics"
          className="inline-flex items-center gap-1.5 rounded-md bg-indigo-600 px-4 py-2 text-sm font-medium text-white hover:bg-indigo-700"
        >
          Open Analytics Command Center <ArrowUpRight className="h-4 w-4" />
        </Link>
      </div>

      {notice && (
        <div className="flex items-center gap-2 rounded-lg border border-amber-500/40 bg-amber-500/10 px-4 py-2.5 text-xs text-amber-800 dark:text-amber-200">
          <AlertCircle className="h-4 w-4 shrink-0" />
          <span>{notice}</span>
        </div>
      )}

      {/* Live KPI cards */}
      <div className="grid grid-cols-1 md:grid-cols-3 gap-6">
        <div className="bg-card border border-border rounded-xl p-6 shadow-sm flex flex-col gap-2">
          <span className="text-[10px] font-bold tracking-widest text-muted-foreground uppercase">Revenue (7d Window)</span>
          <div className="text-3xl font-light tracking-tight tabular-nums text-foreground">
            {loading ? '...' : '$' + revenue.toLocaleString(undefined, { minimumFractionDigits: 2 })}
          </div>
          <span className="text-xs text-muted-foreground font-mono">GET /?metric=revenue</span>
        </div>
        <div className="bg-card border border-border rounded-xl p-6 shadow-sm flex flex-col gap-2">
          <span className="text-[10px] font-bold tracking-widest text-muted-foreground uppercase">Orders (7d Window)</span>
          <div className="text-3xl font-light tracking-tight tabular-nums text-foreground">
            {loading ? '...' : activeOrders.toLocaleString()}
          </div>
          <span className="text-xs text-muted-foreground font-mono">GET /?metric=orders</span>
        </div>
        <div className="bg-card border border-border rounded-xl p-6 shadow-sm flex flex-col gap-2">
          <span className="text-[10px] font-bold tracking-widest text-muted-foreground uppercase">Central Event Store</span>
          <div className="text-3xl font-light tracking-tight tabular-nums text-foreground">
            {loading ? '...' : eventsCount.toLocaleString()}
          </div>
          <span className="text-xs text-muted-foreground font-mono">{catalogData.length} wired routes across 14 domains</span>
        </div>
      </div>

      {/* Quick Links */}
      <div className="bg-card border border-border rounded-xl p-6 shadow-sm flex flex-col gap-4">
        <div className="flex justify-between items-center">
          <h2 className="text-lg font-medium text-foreground">Platform Subsystems</h2>
          <Link href="/docs/api-analytics" className="text-primary text-sm font-medium hover:underline">API Docs ↗</Link>
        </div>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-sm">
          {[
            ['Charts & Geo Map', '/analytics'],
            ['Analytics API Docs', '/docs/api-analytics'],
            ['AI & ML API Docs', '/docs/api-ai'],
            ['Commerce & RFQ Docs', '/docs/api-commerce'],
            ['CRM API Docs', '/docs/api-crm'],
            ['Catalog API Docs', '/docs/api-catalog'],
            ['Growth API Docs', '/docs/api-growth'],
            ['Security & Vault Docs', '/docs/api-security'],
          ].map(([label, href]) => (
            <Link key={href} href={href} className="rounded-lg border border-border px-3 py-2 hover:bg-muted/60 transition-colors">
              {label}
            </Link>
          ))}
        </div>
      </div>
    </div>
  );
}
