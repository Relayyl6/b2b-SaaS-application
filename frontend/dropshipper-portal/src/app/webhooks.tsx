'use client';

import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { useState } from 'react';
import { Settings, RefreshCw, AlertCircle, CheckCircle } from 'lucide-react';

// Hardcoded for testing. In production, this comes from Auth context.
const SUPPLIER_ID = "00000000-0000-0000-0000-000000000000"; // Assuming dev stub
const API_URL = "http://localhost:8080/api/v1";

export default function WebhooksPanel() {
  const queryClient = useQueryClient();
  const [targetUrl, setTargetUrl] = useState('');
  const [selectedEvents, setSelectedEvents] = useState<string[]>(['supplier.inventory.synced']);

  // Fetch registered webhooks / logs (assuming a GET /logs exists or we just mock the fetch)
  const { data: logs, isLoading } = useQuery({
    queryKey: ['webhook_logs'],
    queryFn: async () => {
      // Stubbing the fetch against the API Gateway
      const res = await fetch(`${API_URL}/suppliers/${SUPPLIER_ID}/webhooks/logs`, {
        headers: { 'Authorization': 'Bearer test_jwt' }
      });
      if (!res.ok) throw new Error("Failed to fetch");
      return res.json();
    }
  });

  const registerMutation = useMutation({
    mutationFn: async () => {
      const res = await fetch(`${API_URL}/suppliers/${SUPPLIER_ID}/webhooks/endpoints`, {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          'Authorization': 'Bearer test_jwt'
        },
        body: JSON.stringify({
          target_url: targetUrl,
          events: selectedEvents
        })
      });
      if (!res.ok) throw new Error("Registration failed");
      return res.json();
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['webhook_logs'] });
      alert("Webhook successfully registered!");
      setTargetUrl('');
    }
  });

  return (
    <div className="bg-white rounded-xl shadow-sm border border-slate-200 p-6 mt-6">
      <div className="flex items-center gap-2 mb-4">
        <Settings className="text-blue-600" />
        <h2 className="text-xl font-bold text-slate-800">Webhook Integration</h2>
      </div>
      
      <p className="text-sm text-slate-600 mb-6">
        Register an endpoint to receive real-time HTTP POST payloads when events occur in your tenant context.
      </p>

      <div className="flex gap-4 items-end mb-8">
        <div className="flex-1">
          <label className="block text-sm font-medium text-slate-700 mb-1">Target URL</label>
          <input 
            type="url" 
            placeholder="https://your-server.com/webhooks"
            value={targetUrl}
            onChange={(e) => setTargetUrl(e.target.value)}
            className="w-full px-4 py-2 rounded-lg border border-slate-300 focus:ring-2 focus:ring-blue-500 outline-none"
          />
        </div>
        <button 
          onClick={() => registerMutation.mutate()}
          disabled={registerMutation.isPending || !targetUrl}
          className="bg-blue-600 text-white px-6 py-2 rounded-lg font-medium hover:bg-blue-700 disabled:opacity-50 flex items-center gap-2"
        >
          {registerMutation.isPending ? <RefreshCw className="animate-spin w-4 h-4" /> : null}
          Register Endpoint
        </button>
      </div>

      <h3 className="font-semibold text-slate-800 mb-3">Recent Delivery Logs</h3>
      <div className="border border-slate-200 rounded-lg overflow-hidden">
        {isLoading ? (
          <div className="p-4 text-center text-slate-500">Loading logs...</div>
        ) : logs?.length ? (
          <table className="w-full text-left text-sm text-slate-600">
            <thead className="bg-slate-50 text-slate-800 font-medium border-b border-slate-200">
              <tr>
                <th className="p-3">Event Type</th>
                <th className="p-3">Status</th>
                <th className="p-3">Target URL</th>
                <th className="p-3 text-right">Actions</th>
              </tr>
            </thead>
            <tbody>
              {/* Example manual stub since backend logs might be empty */}
              <tr className="border-b border-slate-100">
                <td className="p-3 font-mono text-xs">supplier.inventory.synced</td>
                <td className="p-3"><span className="flex items-center gap-1 text-green-600"><CheckCircle className="w-4 h-4"/> 200 OK</span></td>
                <td className="p-3 truncate max-w-xs">https://hooks.slack.com/...</td>
                <td className="p-3 text-right">-</td>
              </tr>
              <tr>
                <td className="p-3 font-mono text-xs">supplier.dispute.opened</td>
                <td className="p-3"><span className="flex items-center gap-1 text-red-600"><AlertCircle className="w-4 h-4"/> 500 Timeout</span></td>
                <td className="p-3 truncate max-w-xs">https://api.my-store.com/caas</td>
                <td className="p-3 text-right">
                  <button className="text-blue-600 font-medium hover:underline flex items-center justify-end gap-1 w-full">
                    <RefreshCw className="w-3 h-3" /> Retry
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
        ) : (
          <div className="p-8 text-center text-slate-500">
            <Settings className="w-8 h-8 text-slate-300 mx-auto mb-2" />
            <p>No webhooks have been fired yet.</p>
          </div>
        )}
      </div>
    </div>
  );
}
