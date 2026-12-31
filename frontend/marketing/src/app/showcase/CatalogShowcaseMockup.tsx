"use client";

import React from 'react';

export default function CatalogShowcaseMockup() {
  return (
    <>
      {/* Floating Notification */}
      <div className="tab-content-element absolute top-4 right-12 z-50 bg-[#121218] border border-white/10 p-3 pr-5 rounded-2xl flex items-center gap-3 shadow-2xl backdrop-blur-xl animate-[bounce_3s_infinite_ease-in-out]">
        <div className="w-10 h-10 rounded-xl bg-blue-500/20 flex items-center justify-center">
          <svg className="w-5 h-5 text-blue-400" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M5 13l4 4L19 7" /></svg>
        </div>
        <div>
          <div className="text-[13px] text-white font-medium">Webhook triggered</div>
          <div className="text-[11px] text-[#8c8c9a]">Inventory synced across 3 channels</div>
        </div>
      </div>

      {/* Main Dashboard Window */}
      <div className="tab-content-element absolute bottom-[-20px] left-0 right-0 mx-auto w-[85%] h-[400px] bg-[#121218] border border-white/10 rounded-t-xl shadow-[0_-20px_60px_rgba(0,0,0,0.5)] flex flex-col overflow-hidden transition-transform duration-700 group-hover:-translate-y-4">
        <div className="h-10 border-b border-white/5 flex items-center justify-between px-4 bg-white/[0.02]">
          <div className="flex gap-1.5 w-[60px]">
            <div className="w-2.5 h-2.5 rounded-full bg-red-500/50"></div>
            <div className="w-2.5 h-2.5 rounded-full bg-yellow-500/50"></div>
            <div className="w-2.5 h-2.5 rounded-full bg-green-500/50"></div>
          </div>
          <div className="w-[300px] bg-black/40 h-6 rounded flex items-center justify-center text-[10px] text-[#8c8c9a] font-mono">
            fabric.dev/admin/catalog
          </div>
          <div className="w-[60px]"></div>
        </div>
        
        <div className="flex-1 p-6 flex flex-col gap-4 relative">
          <div className="flex items-center justify-between mb-4">
            <div>
              <h3 className="text-white text-[18px] font-bold">Product Catalog</h3>
              <p className="text-[12px] text-[#8c8c9a]">schema-v2.graphql</p>
            </div>
            <div className="w-8 h-8 rounded bg-white/5 flex items-center justify-center"><span className="text-white">⋮</span></div>
          </div>
          
          <div className="flex items-center justify-between py-3 border-b border-white/5">
            <div className="flex items-center gap-3">
              <div className="w-3 h-3 rounded-full bg-green-500"></div>
              <span className="text-[13px] text-white">Heavyweight Hoodie</span>
            </div>
            <span className="text-[12px] text-[#8c8c9a]">In Stock (1,204)</span>
            <span className="text-[12px] font-mono text-white/50">SKU-992</span>
          </div>
          <div className="flex items-center justify-between py-3 border-b border-white/5">
            <div className="flex items-center gap-3">
              <div className="w-3 h-3 rounded-full bg-yellow-500"></div>
              <span className="text-[13px] text-white">Classic Crewneck</span>
            </div>
            <span className="text-[12px] text-[#8c8c9a]">Low Stock (12)</span>
            <span className="text-[12px] font-mono text-white/50">SKU-884</span>
          </div>
          
          <div className="absolute bottom-0 left-0 w-full h-24 bg-gradient-to-t from-[#121218] to-transparent pointer-events-none"></div>
        </div>
      </div>

      {/* Floating Mobile Phone Mockup */}
      <div className="tab-content-element absolute bottom-[-40px] right-[10%] w-[260px] h-[500px] bg-black border-[6px] border-[#2a2a35] rounded-[36px] shadow-[0_0_80px_rgba(0,0,0,0.8)] flex flex-col overflow-hidden z-30 transition-transform duration-700 group-hover:-translate-y-8 group-hover:-rotate-2">
        <div className="absolute top-2 left-0 right-0 mx-auto w-24 h-6 bg-black rounded-full z-40"></div>
        
        <div className="flex-1 bg-white pt-12 px-4 flex flex-col gap-4 relative">
          <div className="flex items-center justify-between">
            <h4 className="text-black font-bold text-[18px]">Swag Store</h4>
            <div className="w-8 h-8 bg-gray-100 rounded-full flex items-center justify-center">
              <svg className="w-4 h-4 text-black" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M16 11V7a4 4 0 00-8 0v4M5 9h14l1 12H4L5 9z" /></svg>
            </div>
          </div>
          
          <div className="flex gap-2 overflow-hidden">
            <div className="px-3 py-1 bg-black text-white text-[10px] rounded-full font-medium">All</div>
            <div className="px-3 py-1 bg-gray-100 text-gray-500 text-[10px] rounded-full font-medium">Hoodies</div>
            <div className="px-3 py-1 bg-gray-100 text-gray-500 text-[10px] rounded-full font-medium">Tees</div>
          </div>
          
          <div className="grid grid-cols-2 gap-3 mt-2">
            <div className="aspect-square bg-gray-100 rounded-2xl flex items-center justify-center relative overflow-hidden">
               <div className="w-[70%] h-[70%] bg-gray-200 rounded-lg"></div>
               <div className="absolute bottom-2 left-2 right-2 flex justify-between items-center">
                 <span className="text-[8px] font-bold text-black bg-white/80 px-1.5 py-0.5 rounded backdrop-blur-sm">$65</span>
               </div>
            </div>
            <div className="aspect-square bg-gray-100 rounded-2xl flex items-center justify-center relative overflow-hidden">
               <div className="w-[70%] h-[70%] bg-gray-300 rounded-lg"></div>
               <div className="absolute bottom-2 left-2 right-2 flex justify-between items-center">
                 <span className="text-[8px] font-bold text-black bg-white/80 px-1.5 py-0.5 rounded backdrop-blur-sm">$45</span>
               </div>
            </div>
          </div>
        </div>
      </div>
    </>
  );
}
