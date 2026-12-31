import WebhooksPanel from './webhooks';
import React from 'react';
import { Activity, CreditCard, ShieldCheck, Box } from 'lucide-react';

export default function DropshipperPortal() {
  return (
    <div className="min-h-screen bg-gray-50 p-8">
      <div className="max-w-6xl mx-auto space-y-8">
        
        {/* Header */}
        <header className="flex justify-between items-center bg-white p-6 rounded-xl shadow-sm">
          <div>
            <h1 className="text-2xl font-bold text-gray-900">Supplier & Dropshipper Portal</h1>
            <p className="text-gray-500">Manage your B2B commerce integrations and webhooks</p>
          </div>
          <div className="flex items-center space-x-3">
            <div className="w-3 h-3 bg-green-500 rounded-full animate-pulse"></div>
            <span className="text-sm font-medium text-gray-700">API Gateway Connected</span>
          </div>
        </header>

        {/* Dashboard Grid */}
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
          <MetricCard title="Inventory Syncs" value="2,841" icon={<Box />} trend="+14% this week" />
          <MetricCard title="Active Disputes" value="3" icon={<ShieldCheck className="text-red-500" />} trend="Needs attention" />
          <MetricCard title="Webhook Reliability" value="99.9%" icon={<Activity />} trend="1 failed retry" />
          <MetricCard title="Pending Payouts" value="$14,230" icon={<CreditCard />} trend="Next transfer tomorrow" />
        </div>

        {/* Configuration Section */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
          <div className="bg-white p-6 rounded-xl shadow-sm border border-gray-100">
            <h2 className="text-lg font-semibold mb-4">Webhook Subscriptions</h2>
            <div className="space-y-4">
              <div className="p-4 bg-gray-50 rounded-lg border border-gray-200">
                <div className="flex justify-between items-center mb-2">
                  <span className="font-mono text-sm text-blue-600">https://your-server.com/webhooks/caas</span>
                  <span className="px-2 py-1 bg-green-100 text-green-700 text-xs rounded-full font-medium">Active</span>
                </div>
                <div className="flex space-x-2">
                  <Badge label="KycStatusChanged" />
                  <Badge label="InventoryUpdated" />
                </div>
              </div>
              <button className="w-full py-2 border-2 border-dashed border-gray-300 rounded-lg text-gray-500 hover:border-gray-400 hover:text-gray-700 transition">
                + Register New Endpoint
              </button>
            </div>
          </div>

          <div className="bg-white p-6 rounded-xl shadow-sm border border-gray-100">
            <h2 className="text-lg font-semibold mb-4">KYC & Financial Onboarding</h2>
            <div className="space-y-4">
              <div className="flex items-center justify-between p-4 bg-gray-50 rounded-lg border border-gray-200">
                <div>
                  <h3 className="font-medium text-gray-900">Stripe Connect</h3>
                  <p className="text-sm text-gray-500">Linked for automated payouts</p>
                </div>
                <span className="text-green-600"><ShieldCheck /></span>
              </div>
              <div className="flex items-center justify-between p-4 bg-yellow-50 rounded-lg border border-yellow-200">
                <div>
                  <h3 className="font-medium text-gray-900">Identity Verification</h3>
                  <p className="text-sm text-yellow-700">Passport uploaded. Pending review.</p>
                </div>
                <button className="px-4 py-2 bg-yellow-100 text-yellow-800 text-sm font-medium rounded-lg hover:bg-yellow-200 transition">
                  Check Status
                </button>
              </div>
            </div>
          </div>
        </div>

      </div>
    </div>
  );
}

function MetricCard({ title, value, icon, trend }: any) {
  return (
    <div className="bg-white p-6 rounded-xl shadow-sm border border-gray-100">
      <div className="flex justify-between items-start mb-4">
        <div className="text-gray-500">{icon}</div>
        <span className="text-xs font-medium text-gray-400">{trend}</span>
      </div>
      <h3 className="text-3xl font-bold text-gray-900 mb-1">{value}</h3>
      <p className="text-sm text-gray-500 font-medium">{title}</p>
    </div>
  );
}

function Badge({ label }: { label: string }) {
  return <span className="px-2 py-1 bg-gray-200 text-gray-700 text-xs rounded font-mono">{label}</span>;
}

