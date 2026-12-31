"use client";

import React, { useRef } from 'react';
import { useGSAP } from '@gsap/react';
import gsap from 'gsap';

export default function CheckoutShowcaseMockup() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Initial entrance animation
    gsap.fromTo(
      ".tab-content-element",
      { y: 60, opacity: 0 },
      { y: 0, opacity: 1, duration: 1, stagger: 0.2, ease: "power4.out" }
    );
    
    // Continuous floating animation for the mobile phone
    gsap.to(".floating-mobile", {
      y: "-=15",
      duration: 3,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
      delay: 0.5
    });
  }, { scope: containerRef });

  return (
    <div ref={containerRef} className="relative w-full h-full min-h-[550px] overflow-hidden group font-sans">
      
      {/* Main Dashboard Window */}
      <div className="tab-content-element absolute bottom-[-20px] left-0 right-0 mx-auto w-[85%] h-[420px] bg-[#0A0A0F] border border-white/10 rounded-t-2xl shadow-[0_-20px_60px_rgba(0,0,0,0.8)] flex flex-col transition-transform duration-700 ease-out z-10">
        
        {/* Fake Mac Window Controls */}
        <div className="flex items-center gap-2 px-4 py-3 border-b border-white/5 bg-[#121218] rounded-t-2xl">
          <div className="w-3 h-3 rounded-full bg-red-500/80"></div>
          <div className="w-3 h-3 rounded-full bg-yellow-500/80"></div>
          <div className="w-3 h-3 rounded-full bg-green-500/80"></div>
          <div className="ml-4 text-[10px] tracking-widest text-white/40 uppercase font-medium">Checkout Flow / API Dashboard</div>
        </div>

        <div className="flex flex-1 overflow-hidden">
          {/* Sidebar */}
          <div className="w-16 border-r border-white/5 flex flex-col items-center py-6 gap-6 bg-[#121218]/50">
            {[...Array(5)].map((_, i) => (
              <div key={i} className={`w-8 h-8 rounded-lg flex items-center justify-center ${i === 1 ? 'bg-indigo-500/20 text-indigo-400 border border-indigo-500/30' : 'bg-white/5 text-white/40 hover:bg-white/10 transition-colors'}`}>
                <div className={`w-4 h-4 rounded-sm ${i === 1 ? 'bg-indigo-400' : 'bg-white/30'}`}></div>
              </div>
            ))}
          </div>

          {/* Main Content */}
          <div className="flex-1 p-8 flex flex-col gap-6 relative">
             {/* Radial glow */}
             <div className="absolute top-0 left-0 right-0 mx-auto w-[300px] h-[300px] bg-indigo-500/10 rounded-full blur-[80px] pointer-events-none"></div>

             {/* Header */}
             <div className="flex justify-between items-end">
               <div>
                 <h2 className="text-xl font-semibold text-white/90">Payments Overview</h2>
                 <p className="text-[12px] text-white/40 mt-1">Real-time transaction processing</p>
               </div>
               <div className="px-3 py-1.5 rounded-md bg-white/5 border border-white/10 text-xs text-white/70 flex items-center gap-2">
                  <div className="w-2 h-2 rounded-full bg-green-500 shadow-[0_0_8px_rgba(34,197,94,0.6)] animate-pulse"></div>
                  Live API
               </div>
             </div>

             {/* Metrics Cards */}
             <div className="grid grid-cols-3 gap-4">
               {[
                 { label: "Gross Volume", value: "$124,592.00", trend: "+14.2%" },
                 { label: "Successful Payments", value: "8,241", trend: "+5.1%" },
                 { label: "Conversion Rate", value: "94.2%", trend: "+1.2%" }
               ].map((metric, i) => (
                 <div key={i} className="p-4 rounded-xl bg-[#121218] border border-white/5 flex flex-col gap-2 relative overflow-hidden group/card">
                   <div className="absolute inset-0 bg-gradient-to-b from-white/5 to-transparent opacity-0 group-hover/card:opacity-100 transition-opacity"></div>
                   <div className="text-[10px] uppercase tracking-wider text-white/40">{metric.label}</div>
                   <div className="flex items-baseline justify-between relative z-10">
                     <div className="text-lg font-medium text-white/90">{metric.value}</div>
                     <div className="text-xs text-green-400 bg-green-400/10 px-1.5 py-0.5 rounded">{metric.trend}</div>
                   </div>
                 </div>
               ))}
             </div>

             {/* Transactions List */}
             <div className="flex-1 border border-white/5 bg-[#121218]/80 rounded-xl overflow-hidden flex flex-col">
               <div className="grid grid-cols-4 px-4 py-3 border-b border-white/5 text-[10px] uppercase tracking-wider text-white/30 bg-white/[0.02]">
                 <div>Amount</div>
                 <div>Customer</div>
                 <div>Method</div>
                 <div>Status</div>
               </div>
               <div className="flex flex-col flex-1">
                 {[
                   { amount: "$1,024.00", customer: "al***@gmail.com", method: "Apple Pay", status: "Succeeded", color: "green" },
                   { amount: "$49.00", customer: "jo***@company.com", method: "Visa •••• 4242", status: "Succeeded", color: "green" },
                   { amount: "$299.00", customer: "sa***@startup.io", method: "Mastercard •••• 5555", status: "Processing", color: "yellow" },
                 ].map((tx, i) => (
                   <div key={i} className="grid grid-cols-4 px-4 py-3 border-b border-white/5 items-center text-sm text-white/70 hover:bg-white/[0.04] transition-colors cursor-default">
                     <div className="font-medium text-white/90">{tx.amount}</div>
                     <div className="truncate text-xs">{tx.customer}</div>
                     <div className="flex items-center gap-2 text-xs">
                       <div className="w-6 h-4 bg-white/10 rounded-sm"></div>
                       {tx.method}
                     </div>
                     <div>
                       <span className={`text-[10px] px-2 py-1 rounded-full border flex w-fit items-center gap-1.5 ${
                         tx.color === 'green' ? 'bg-green-500/10 text-green-400 border-green-500/20' : 'bg-yellow-500/10 text-yellow-400 border-yellow-500/20'
                       }`}>
                         <div className={`w-1.5 h-1.5 rounded-full ${tx.color === 'green' ? 'bg-green-500' : 'bg-yellow-500 animate-pulse'}`}></div>
                         {tx.status}
                       </span>
                     </div>
                   </div>
                 ))}
               </div>
             </div>
          </div>
        </div>
      </div>

      {/* Floating Element: Mobile phone mockup */}
      <div className="tab-content-element floating-mobile absolute bottom-[40px] right-[12%] w-[260px] h-[520px] bg-[#0A0A0F] border-[8px] border-[#2a2a35] rounded-[40px] shadow-[0_30px_80px_rgba(0,0,0,0.8),inset_0_0_0_1px_rgba(255,255,255,0.1)] flex flex-col overflow-hidden z-20">
        
        {/* Phone Notch/Header */}
        <div className="w-full h-7 flex justify-center pt-2 mb-2 bg-[#0A0A0F]">
          <div className="w-20 h-4 bg-black rounded-full shadow-inner"></div>
        </div>

        {/* Checkout UI */}
        <div className="flex-1 bg-zinc-950 flex flex-col p-5 overflow-hidden relative border-t border-white/5">
          
          {/* Subtle gradient background inside phone */}
          <div className="absolute top-0 left-0 w-full h-1/2 bg-gradient-to-b from-indigo-500/10 to-transparent pointer-events-none"></div>

          <div className="text-center mt-4">
            <div className="w-12 h-12 bg-white/5 rounded-2xl mx-auto mb-3 flex items-center justify-center border border-white/10 shadow-lg">
              <div className="w-6 h-6 bg-white/80 rounded-md rotate-45"></div>
            </div>
            <div className="text-sm font-medium text-white/60">Acme Corp</div>
            <div className="text-3xl font-semibold text-white/95 tracking-tight mt-1">$1,024.00</div>
          </div>

          {/* Fake Apple Pay Button */}
          <div className="mt-8 bg-white text-black h-12 rounded-full flex items-center justify-center gap-2 font-medium text-lg cursor-pointer hover:bg-gray-100 transition-colors shadow-lg shadow-white/5">
             <div className="w-4 h-4 bg-black rounded-full flex items-center justify-center text-[10px] text-white"></div>
             Pay
          </div>

          <div className="flex items-center gap-3 my-6">
            <div className="flex-1 h-px bg-white/10"></div>
            <div className="text-[10px] uppercase tracking-widest text-white/30">Or pay with card</div>
            <div className="flex-1 h-px bg-white/10"></div>
          </div>

          {/* Fake Card Form */}
          <div className="flex flex-col gap-3">
            <div className="w-full h-11 bg-[#121218] border border-white/10 rounded-xl px-3 flex items-center gap-2">
               <div className="w-5 h-4 bg-white/20 rounded-[3px]"></div>
               <div className="flex gap-1 ml-1">
                 <div className="w-1 h-1 rounded-full bg-white/40"></div>
                 <div className="w-1 h-1 rounded-full bg-white/40"></div>
                 <div className="w-1 h-1 rounded-full bg-white/40"></div>
                 <div className="w-1 h-1 rounded-full bg-white/40"></div>
               </div>
               <span className="text-white/30 text-sm ml-2 font-mono tracking-widest">4242</span>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div className="w-full h-11 bg-[#121218] border border-white/10 rounded-xl px-3 flex items-center">
                 <span className="text-white/30 text-sm font-mono">MM / YY</span>
              </div>
              <div className="w-full h-11 bg-[#121218] border border-white/10 rounded-xl px-3 flex items-center">
                 <span className="text-white/30 text-sm font-mono">CVC</span>
              </div>
            </div>
          </div>

          {/* Pay Button */}
          <div className="mt-auto mb-2 w-full h-12 bg-indigo-600 rounded-xl flex items-center justify-center text-white font-medium shadow-[0_0_20px_rgba(79,70,229,0.3)]">
            Pay $1,024.00
          </div>

          {/* Home indicator */}
          <div className="absolute bottom-2 left-0 right-0 mx-auto w-32 h-1 bg-white/20 rounded-full"></div>
        </div>
      </div>
    </div>
  );
}
