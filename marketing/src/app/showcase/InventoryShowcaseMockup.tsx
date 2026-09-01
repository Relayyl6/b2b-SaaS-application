"use client";

import React, { useRef } from "react";
import { useGSAP } from "@gsap/react";
import gsap from "gsap";

export default function InventoryShowcaseMockup() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    gsap.fromTo(
      ".tab-content-element",
      { y: 50, opacity: 0 },
      { y: 0, opacity: 1, duration: 0.8, stagger: 0.15, ease: "power3.out" }
    );
    
    gsap.to(".floating-alert", {
      y: -10,
      repeat: -1,
      yoyo: true,
      duration: 3,
      ease: "sine.inOut",
    });
  }, { scope: containerRef });

  return (
    <div ref={containerRef} className="relative w-full h-[500px] overflow-hidden flex items-end justify-center perspective-[1000px] group">
      
      {/* Main Dashboard Window */}
      <div className="tab-content-element absolute bottom-[-20px] left-0 right-0 mx-auto w-[85%] h-[400px] bg-[#121218] border border-white/10 rounded-t-xl shadow-[0_-20px_60px_rgba(0,0,0,0.5)] flex flex-col group-hover:-translate-y-4 transition-transform duration-700 ease-out z-10 overflow-hidden">
        
        {/* Header Bar */}
        <div className="h-10 border-b border-white/5 flex items-center px-4 justify-between bg-[#181820]">
          <div className="flex gap-2">
            <div className="w-2.5 h-2.5 rounded-full bg-[#ff5f56]" />
            <div className="w-2.5 h-2.5 rounded-full bg-[#ffbd2e]" />
            <div className="w-2.5 h-2.5 rounded-full bg-[#27c93f]" />
          </div>
          <div className="text-[10px] tracking-widest text-white/50 uppercase font-mono">
            Inventory / All Warehouses
          </div>
          <div className="w-10"></div>
        </div>

        {/* Dashboard Content */}
        <div className="flex-1 p-6 flex flex-col gap-4 overflow-hidden relative">
          
          {/* Stats Row */}
          <div className="flex gap-4">
            {['Total SKUs: 1,492', 'Low Stock: 34', 'Sync Issues: 0'].map((stat, i) => (
              <div key={i} className="flex-1 bg-white/[0.02] border border-white/5 rounded-lg p-3">
                <div className="text-[10px] text-white/40 uppercase tracking-wider mb-1">{stat.split(':')[0]}</div>
                <div className="text-xl text-white/90 font-medium">{stat.split(':')[1]}</div>
              </div>
            ))}
          </div>

          {/* Table Header */}
          <div className="mt-4 grid grid-cols-5 gap-4 px-3 text-[10px] text-white/40 uppercase tracking-widest">
            <div className="col-span-2">Product / SKU</div>
            <div>Location</div>
            <div>Stock Level</div>
            <div>Status</div>
          </div>

          {/* Table Rows */}
          <div className="flex flex-col gap-2">
            {[
              { name: 'Ergonomic Chair', sku: 'SKU-CHR-001', loc: 'US-East (NY)', stock: 42, status: 'In Sync' },
              { name: 'Standing Desk', sku: 'SKU-DSK-002', loc: 'US-West (CA)', stock: 12, status: 'Syncing...' },
              { name: 'Mechanical Keyboard', sku: 'SKU-KBD-003', loc: 'EU-Central (GER)', stock: 8, status: 'Warning' },
              { name: 'Wireless Mouse', sku: 'SKU-MOU-004', loc: 'US-East (NY)', stock: 156, status: 'In Sync' },
            ].map((item, i) => (
              <div key={i} className="grid grid-cols-5 gap-4 px-3 py-2.5 bg-white/[0.015] border border-white/5 rounded-md items-center group/row hover:bg-white/[0.03] transition-colors">
                <div className="col-span-2 flex flex-col">
                  <span className="text-sm text-white/80">{item.name}</span>
                  <span className="text-[10px] text-white/40 font-mono">{item.sku}</span>
                </div>
                <div className="text-xs text-white/60">{item.loc}</div>
                <div className="text-xs text-white/80 font-mono">{item.stock}</div>
                <div className="flex items-center gap-2">
                  <div className={`w-1.5 h-1.5 rounded-full ${item.status === 'In Sync' ? 'bg-green-500' : item.status === 'Warning' ? 'bg-yellow-500' : 'bg-blue-500 animate-pulse'}`}></div>
                  <span className="text-[10px] text-white/50">{item.status}</span>
                </div>
              </div>
            ))}
          </div>
          
          {/* Faded overlay for depth */}
          <div className="absolute bottom-0 left-0 right-0 h-20 bg-gradient-to-t from-[#121218] to-transparent pointer-events-none"></div>
        </div>
      </div>

      {/* Floating Element: Kafka Event Stream / Low Stock Alert */}
      <div className="tab-content-element floating-alert absolute bottom-[40px] right-[10%] w-[280px] h-[260px] bg-[#1c1c24]/95 backdrop-blur-md border border-red-500/20 rounded-2xl shadow-[0_20px_40px_rgba(0,0,0,0.6)] z-20 flex flex-col overflow-hidden group-hover:-translate-y-8 transition-transform duration-700 delay-75 ease-out">
        <div className="px-4 py-3 border-b border-white/5 flex items-center gap-3">
          <div className="w-2 h-2 rounded-full bg-red-500 animate-ping"></div>
          <span className="text-[11px] font-bold tracking-widest text-red-400 uppercase">Alert Stream</span>
        </div>
        
        <div className="flex-1 p-4 flex flex-col gap-3 font-mono text-[10px]">
          {[
            { time: '14:02:41', msg: 'CRITICAL: SKU-KBD-003 below threshold' },
            { time: '14:02:43', msg: 'AUTO-PO generated: PO-9921' },
            { time: '14:02:45', msg: 'Syncing to SAP ERP...' },
            { time: '14:02:48', msg: 'PO-9921 Approved (System)' },
          ].map((log, i) => (
            <div key={i} className="flex gap-2">
              <span className="text-white/30">[{log.time}]</span>
              <span className={i === 0 ? "text-red-300" : "text-white/70"}>{log.msg}</span>
            </div>
          ))}

          <div className="mt-auto p-3 rounded bg-red-500/10 border border-red-500/20">
            <div className="text-red-400 font-bold mb-1">Action Required</div>
            <div className="text-red-200/60 leading-relaxed">
              EU-Central node reporting unfulfilled demand for Mechanical Keyboard. Replenishment incoming.
            </div>
          </div>
        </div>
      </div>
      
    </div>
  );
}
