"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export default function AnalyticsShowcaseMockup() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Stagger animation for tab-content-element
    gsap.fromTo(
      ".tab-content-element",
      { y: 50, opacity: 0, scale: 0.95 },
      { y: 0, opacity: 1, scale: 1, duration: 1, stagger: 0.15, ease: "power3.out" }
    );
    
    // Continuous floating effect for the terminal
    gsap.to(".floating-terminal", {
      y: "-=10",
      duration: 3,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
    });

    // Bar chart animation
    gsap.fromTo(
      ".chart-bar",
      { height: 0 },
      { height: "var(--target-height)", duration: 1.5, stagger: 0.05, ease: "power4.out", delay: 0.5 }
    );
  }, { scope: containerRef });

  return (
    <div ref={containerRef} className="relative w-full h-[500px] overflow-hidden bg-transparent group">
      {/* Main Dashboard Window */}
      <div className="tab-content-element absolute bottom-[-20px] left-0 right-0 mx-auto w-[85%] h-[400px] bg-[#121218] border border-white/10 rounded-t-xl shadow-[0_-20px_60px_rgba(0,0,0,0.5)] flex flex-col group-hover:-translate-y-4 transition-transform duration-500 overflow-hidden">
        {/* Header */}
        <div className="h-12 border-b border-white/10 flex items-center px-4 justify-between bg-white/[0.02]">
          <div className="flex gap-2">
            <div className="w-3 h-3 rounded-full bg-red-500/80"></div>
            <div className="w-3 h-3 rounded-full bg-yellow-500/80"></div>
            <div className="w-3 h-3 rounded-full bg-green-500/80"></div>
          </div>
          <div className="text-[10px] tracking-widest text-white/50 uppercase font-mono">Analytics Dashboard</div>
          <div className="w-16"></div> {/* Spacer for balance */}
        </div>

        {/* Content */}
        <div className="flex-1 p-6 grid grid-cols-3 gap-6 relative">
          {/* Ambient Glow */}
          <div className="absolute top-0 left-0 right-0 mx-auto w-[300px] h-[300px] bg-emerald-500/5 rounded-full blur-[100px] pointer-events-none"></div>

          {/* Main Chart Area */}
          <div className="col-span-2 flex flex-col gap-4 z-10">
            <div className="flex justify-between items-end">
              <div>
                <div className="text-[10px] tracking-widest text-white/50 uppercase mb-1">Total Revenue</div>
                <div className="text-3xl font-light text-white">$12.4M</div>
              </div>
              <div className="text-xs text-emerald-400 font-mono">+14.2% vs last month</div>
            </div>
            
            {/* Fake Bar Chart */}
            <div className="flex-1 border-b border-l border-white/10 flex items-end justify-between px-2 pb-0 pt-4 gap-2 relative">
              {/* Grid lines */}
              <div className="absolute top-0 left-0 w-full h-full flex flex-col justify-between border-t border-white/5 pointer-events-none">
                <div className="w-full border-b border-white/5 h-1/4"></div>
                <div className="w-full border-b border-white/5 h-1/4"></div>
                <div className="w-full border-b border-white/5 h-1/4"></div>
                <div className="w-full h-1/4"></div>
              </div>

              {/* Bars */}
              {[40, 65, 45, 80, 55, 90, 70, 100, 85, 110, 95, 120].map((val, i) => (
                <div key={i} className="w-full relative group/bar flex items-end h-full">
                  <div 
                    className="chart-bar w-full bg-gradient-to-t from-emerald-500/20 to-emerald-400/80 rounded-t-sm" 
                    style={{ '--target-height': `${val}%` } as React.CSSProperties}
                  ></div>
                </div>
              ))}
            </div>
          </div>

          {/* Side Metrics */}
          <div className="col-span-1 flex flex-col gap-4 z-10">
            <div className="bg-white/5 border border-white/10 rounded-lg p-4">
              <div className="text-[10px] tracking-widest text-white/50 uppercase mb-1">Active Users</div>
              <div className="text-xl font-light text-white mb-2">42,891</div>
              {/* Mini sparkline fake */}
              <div className="h-8 flex items-end gap-1">
                 {[2, 4, 3, 5, 4, 6, 8, 7, 9, 8].map((v, i) => (
                    <div key={i} className="flex-1 bg-white/20 rounded-t-sm" style={{ height: `${v * 10}%` }}></div>
                 ))}
              </div>
            </div>
            
            <div className="bg-white/5 border border-white/10 rounded-lg p-4 flex-1">
              <div className="text-[10px] tracking-widest text-white/50 uppercase mb-2">Top Queries</div>
              <div className="flex flex-col gap-2 font-mono text-[10px]">
                <div className="flex justify-between text-white/70">
                  <span className="truncate text-emerald-300">SELECT * FROM users</span>
                  <span className="text-white/40">124ms</span>
                </div>
                <div className="flex justify-between text-white/70">
                  <span className="truncate text-emerald-300">UPDATE orders SET...</span>
                  <span className="text-white/40">89ms</span>
                </div>
                <div className="flex justify-between text-white/70">
                  <span className="truncate text-emerald-300">DELETE FROM cache</span>
                  <span className="text-white/40">12ms</span>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Floating Terminal Window */}
      <div className="tab-content-element floating-terminal absolute top-10 right-[10%] w-[320px] h-[200px] bg-black/90 border border-white/20 rounded-xl shadow-[0_20px_40px_rgba(0,0,0,0.8)] backdrop-blur-md overflow-hidden z-10 flex flex-col">
        {/* Terminal Header */}
        <div className="h-8 bg-white/5 border-b border-white/10 flex items-center px-3 gap-2">
          <div className="w-2.5 h-2.5 rounded-full bg-white/20"></div>
          <div className="w-2.5 h-2.5 rounded-full bg-white/20"></div>
          <div className="w-2.5 h-2.5 rounded-full bg-white/20"></div>
          <div className="ml-2 text-[9px] tracking-widest text-white/40 font-mono uppercase">sql_terminal — bash</div>
        </div>
        {/* Terminal Content */}
        <div className="p-4 font-mono text-[10px] flex flex-col gap-2 text-emerald-400">
          <div className="flex gap-2">
            <span className="text-emerald-500/50">❯</span>
            <span className="text-white">EXPLAIN ANALYZE SELECT * FROM revenue_daily;</span>
          </div>
          <div className="text-white/50 ml-4">
            Seq Scan on revenue_daily (cost=0.00..124.50 rows=1450 width=32)
          </div>
          <div className="text-white/50 ml-4">
            Planning Time: 0.124 ms
          </div>
          <div className="text-white/50 ml-4">
            Execution Time: 1.452 ms
          </div>
          
          <div className="flex gap-2 mt-2">
            <span className="text-emerald-500/50">❯</span>
            <span className="text-white flex items-center">
              tail -f /var/log/query.log
              <span className="w-1.5 h-3 bg-emerald-400 ml-1 animate-pulse"></span>
            </span>
          </div>
        </div>
      </div>
    </div>
  );
}
