"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";
import { Database } from "lucide-react";

gsap.registerPlugin(useGSAP);

export default function MultiTenancyBentoCard() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(
    () => {
      // Float animation for nodes
      gsap.fromTo(
        ".node",
        { y: -2 },
        { y: 2, duration: 2, yoyo: true, repeat: -1, ease: "sine.inOut", stagger: 0.1 }
      );

      // Packet 1 (Shared Path)
      const p1 = gsap.timeline({ repeat: -1 });
      p1.fromTo(".packet-1", { left: "15%", top: "50%", opacity: 0, scale: 0 }, { opacity: 1, scale: 1, duration: 0.2 })
        .to(".packet-1", { left: "50%", duration: 1.5, ease: "none" }) // To Router
        .to(".packet-1", { top: "25%", duration: 0.5, ease: "none" }) // Up to Shared branch
        .to(".packet-1", { left: "85%", duration: 1.5, ease: "none" }) // To Postgres
        .to(".packet-1", { opacity: 0, scale: 0, duration: 0.2 })
        .to({}, { duration: 0.5 });

      // Packet 2 (Isolated Path)
      const p2 = gsap.timeline({ repeat: -1, delay: 1.5 });
      p2.fromTo(".packet-2", { left: "15%", top: "50%", opacity: 0, scale: 0 }, { opacity: 1, scale: 1, duration: 0.2 })
        .to(".packet-2", { left: "50%", duration: 1.5, ease: "none" }) // To Router
        .to(".packet-2", { top: "75%", duration: 0.5, ease: "none" }) // Down to Isolated branch
        .to(".packet-2", { left: "85%", duration: 1.5, ease: "none" }) // To Postgres
        .to(".packet-2", { opacity: 0, scale: 0, duration: 0.2 })
        .to({}, { duration: 0.5 });
    },
    { scope: containerRef }
  );

  return (
    <div
      ref={containerRef}
      className="relative w-full h-full bg-[#0a0a0f] rounded-2xl border border-white/5 overflow-hidden flex flex-col font-sans"
    >
      {/* Radial glow background */}
      <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_top,_var(--tw-gradient-stops))] from-indigo-900/10 via-[#0a0a0f]/0 to-transparent pointer-events-none" />

      {/* Header */}
      <div className="relative z-10 flex justify-between items-center p-6 pb-0">
        <div className="text-[10px] tracking-[0.2em] text-white/50 font-bold uppercase">
          04 / Multi-Tenancy
        </div>
        <div className="text-[10px] tracking-[0.2em] text-white/50 font-bold uppercase">
          RLS
        </div>
      </div>

      {/* Interactive Diagram Area */}
      <div className="relative flex-1 w-full p-4 mt-4">
        
        {/* SVG Lines Background */}
        <svg className="absolute inset-0 w-full h-full pointer-events-none" preserveAspectRatio="none">
          <path
            d="M 15 50% L 50% 50% M 50% 50% L 50% 25% L 85% 25% M 50% 50% L 50% 75% L 85% 75%"
            stroke="rgba(255,255,255,0.1)"
            strokeWidth="2"
            fill="none"
            strokeDasharray="4 4"
          />
        </svg>

        {/* Animated Packets */}
        <div className="packet-1 absolute w-2 h-2 rounded-full bg-emerald-400 shadow-[0_0_10px_rgba(52,211,153,0.8)] -ml-1 -mt-1 z-20 opacity-0 left-[15%] top-[50%]"></div>
        <div className="packet-2 absolute w-2 h-2 rounded-full bg-indigo-400 shadow-[0_0_10px_rgba(129,140,248,0.8)] -ml-1 -mt-1 z-20 opacity-0 left-[15%] top-[50%]"></div>

        {/* HTML Nodes */}
        <div className="absolute left-[8%] top-[50%] -translate-x-1/2 -translate-y-1/2 z-10 w-[14%]">
          <div className="node w-full h-10 bg-[#121218] border border-white/5 rounded flex items-center justify-center text-[10px] text-white/70 tracking-widest uppercase shadow-xl backdrop-blur-sm">
            Req
          </div>
        </div>

        <div className="absolute left-[28%] top-[50%] -translate-x-1/2 -translate-y-1/2 z-10 w-[16%]">
          <div className="node w-full h-10 bg-[#121218] border border-white/5 rounded flex items-center justify-center text-[10px] text-white/70 tracking-widest uppercase shadow-xl backdrop-blur-sm">
            Gateway
          </div>
        </div>

        <div className="absolute left-[50%] top-[50%] -translate-x-1/2 -translate-y-1/2 z-10 w-[16%]">
          <div className="node w-full h-10 bg-[#121218] border border-white/5 rounded flex items-center justify-center text-[10px] text-indigo-300/80 tracking-widest uppercase shadow-xl backdrop-blur-sm">
            Router
          </div>
        </div>

        {/* Top Branch (Shared) */}
        <div className="absolute left-[70%] top-[25%] -translate-x-1/2 -translate-y-1/2 z-10 w-[20%]">
          <div className="node w-full h-10 bg-[#121218] border border-white/5 rounded flex flex-col items-center justify-center text-[10px] text-white/70 tracking-widest uppercase shadow-xl backdrop-blur-sm">
            <span className="text-emerald-400/80 mb-0.5">Shared</span>
            <span className="text-[8px] text-white/40">(Free/Pro)</span>
          </div>
        </div>

        <div className="absolute left-[90%] top-[10%] -translate-x-1/2 -translate-y-1/2 z-10 w-[16%]">
          <div className="node w-full h-[50px] bg-[#121218] border border-white/5 rounded-lg flex flex-col items-center justify-center p-2 gap-1.5 shadow-xl backdrop-blur-sm">
            <Database className="w-4 h-4 text-emerald-400" />
            <span className="text-[8px] text-white/50 tracking-wider text-center leading-tight">PG RLS</span>
          </div>
        </div>

        {/* Bottom Branch (Isolated) */}
        <div className="absolute left-[70%] top-[75%] -translate-x-1/2 -translate-y-1/2 z-10 w-[20%]">
          <div className="node w-full h-10 bg-[#121218] border border-white/5 rounded flex flex-col items-center justify-center text-[10px] text-white/70 tracking-widest uppercase shadow-xl backdrop-blur-sm">
            <span className="text-indigo-400/80 mb-0.5">Isolated</span>
            <span className="text-[8px] text-white/40">(Enterprise)</span>
          </div>
        </div>

        <div className="absolute left-[90%] top-[90%] -translate-x-1/2 -translate-y-1/2 z-10 w-[16%]">
          <div className="node w-full h-[50px] bg-[#121218] border border-white/5 rounded-lg flex flex-col items-center justify-center p-2 gap-1.5 shadow-xl backdrop-blur-sm">
            <Database className="w-4 h-4 text-indigo-400" />
            <span className="text-[8px] text-white/50 tracking-wider text-center leading-tight">PG RLS</span>
          </div>
        </div>
      </div>

      {/* Footer Meta */}
      <div className="relative z-10 flex gap-4 px-6 pb-6 mt-auto border-t border-white/5 pt-4">
        <div className="flex items-center gap-2">
          <div className="w-1.5 h-1.5 rounded-full bg-emerald-500/50" />
          <span className="text-[9px] text-white/40 font-mono uppercase tracking-wider">
            Mode: row-level-security
          </span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-1.5 h-1.5 rounded-full bg-indigo-500/50" />
          <span className="text-[9px] text-white/40 font-mono uppercase tracking-wider">
            Router: dynamic-pool
          </span>
        </div>
      </div>
    </div>
  );
}
