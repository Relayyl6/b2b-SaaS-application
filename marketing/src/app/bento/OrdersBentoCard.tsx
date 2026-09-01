"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

export default function OrdersBentoCard() {
  const containerRef = useRef<HTMLDivElement>(null);
  const activeDotRef = useRef<HTMLDivElement>(null);

  useGSAP(
    () => {
      // Stagger in nodes
      gsap.fromTo(
        ".timeline-node",
        { opacity: 0, y: 15 },
        { opacity: 1, y: 0, duration: 0.8, stagger: 0.15, ease: "power3.out" }
      );

      // Pulse active dot
      if (activeDotRef.current) {
        gsap.to(activeDotRef.current, {
          scale: 2,
          opacity: 0,
          duration: 1.5,
          repeat: -1,
          ease: "power2.out",
        });
      }
    },
    { scope: containerRef }
  );

  return (
    <div
      ref={containerRef}
      className="relative flex flex-col h-full w-full rounded-3xl bg-[#0a0a0f] border border-white/5 overflow-hidden p-8 hover:bg-[#0c0c12] transition-colors duration-500 group"
    >
      {/* Background Glow */}
      <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_top_right,_var(--tw-gradient-stops))] from-white/[0.03] via-transparent to-transparent pointer-events-none" />

      {/* Header */}
      <div className="flex justify-between items-center mb-10 w-full z-10">
        <span className="text-[10px] tracking-widest text-white/50 uppercase font-medium">
          01 / Orders
        </span>
        <span className="text-[10px] tracking-widest text-white/50 uppercase font-medium">
          State
        </span>
      </div>

      {/* Content - Timeline */}
      <div className="relative flex-1 flex flex-col pl-4 z-10">
        {/* Vertical Connecting Line */}
        <div className="absolute left-[21px] top-2 bottom-3 w-px bg-white/10" />

        <div className="flex flex-col gap-7 relative">
          {/* Pending */}
          <div className="timeline-node flex items-center gap-6">
            <div className="w-2.5 h-2.5 rounded-full bg-white/20 z-10 ring-4 ring-[#0a0a0f]" />
            <span className="text-xs font-medium text-white/40 tracking-wider uppercase">
              Pending
            </span>
          </div>

          {/* Confirmed */}
          <div className="timeline-node flex items-center gap-6">
            <div className="w-2.5 h-2.5 rounded-full bg-white/20 z-10 ring-4 ring-[#0a0a0f]" />
            <span className="text-xs font-medium text-white/40 tracking-wider uppercase">
              Confirmed
            </span>
          </div>

          {/* Processing (Active) */}
          <div className="timeline-node flex items-center gap-6 relative">
            <div className="relative z-10 flex items-center justify-center w-2.5 h-2.5">
              {/* Pulsing ring */}
              <div
                ref={activeDotRef}
                className="absolute inset-0 rounded-full bg-emerald-500"
              />
              <div className="w-2.5 h-2.5 rounded-full bg-emerald-400 ring-4 ring-[#0a0a0f] relative z-20 shadow-[0_0_12px_rgba(52,211,153,0.6)]" />
            </div>
            <div className="flex flex-col">
              <span className="text-xs font-bold text-emerald-400 tracking-wider uppercase drop-shadow-[0_0_8px_rgba(52,211,153,0.3)]">
                Processing
              </span>
              <span className="text-[9px] text-emerald-400/60 tracking-wider mt-0.5">
                ALLOCATING_STOCK
              </span>
            </div>
          </div>

          {/* Shipped */}
          <div className="timeline-node flex items-center gap-6 opacity-60">
            <div className="w-2.5 h-2.5 rounded-full border border-white/20 bg-transparent z-10 ring-4 ring-[#0a0a0f]" />
            <span className="text-xs font-medium text-white/30 tracking-wider uppercase">
              Shipped
            </span>
          </div>

          {/* Delivered */}
          <div className="timeline-node flex items-center gap-6 opacity-60">
            <div className="w-2.5 h-2.5 rounded-full border border-white/20 bg-transparent z-10 ring-4 ring-[#0a0a0f]" />
            <span className="text-xs font-medium text-white/30 tracking-wider uppercase">
              Delivered
            </span>
          </div>
        </div>
      </div>

      {/* Footer / Micro-text */}
      <div className="mt-8 flex flex-col gap-1.5 pt-5 border-t border-white/5 z-10">
        <div className="flex items-center gap-2">
          <div className="w-1 h-1 rounded-full bg-white/20" />
          <span className="text-[10px] text-white/40 font-mono tracking-wide">
            IN: payment.success
          </span>
        </div>
        <div className="flex items-center gap-2">
          <div className="w-1 h-1 rounded-full bg-emerald-500/50" />
          <span className="text-[10px] text-white/40 font-mono tracking-wide">
            OUT: evt.shipped
          </span>
        </div>
      </div>
    </div>
  );
}
