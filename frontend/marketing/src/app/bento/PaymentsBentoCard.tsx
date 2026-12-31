"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

gsap.registerPlugin(useGSAP);

const timelineData = [
  { id: "req_method", label: "Requires Method", status: "past" },
  { id: "processing", label: "Processing", status: "past" },
  { id: "succeeded", label: "Succeeded", status: "active" },
  { id: "transferred", label: "Transferred", status: "future" },
];

export default function PaymentsBentoCard() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(
    () => {
      // Stagger timeline nodes
      gsap.from(".timeline-node", {
        y: 15,
        opacity: 0,
        duration: 0.8,
        stagger: 0.15,
        ease: "power3.out",
        delay: 0.2,
      });

      // Animate the connecting line drawing down
      gsap.fromTo(
        ".timeline-line",
        { scaleY: 0, transformOrigin: "top" },
        { scaleY: 1, duration: 1.5, ease: "power3.inOut", delay: 0.2 }
      );

      // Pulse animation for active node ring
      gsap.to(".pulse-ring", {
        scale: 1.8,
        opacity: 0,
        duration: 1.5,
        repeat: -1,
        ease: "power1.inOut",
      });

      // Pulse animation for active node dot
      gsap.to(".pulse-dot", {
        boxShadow: "0 0 15px 2px rgba(250, 204, 21, 0.6)",
        duration: 1.5,
        repeat: -1,
        yoyo: true,
        ease: "power1.inOut",
      });
    },
    { scope: containerRef }
  );

  return (
    <div
      ref={containerRef}
      className="relative flex flex-col w-full h-full bg-[#0a0a0f] rounded-3xl border border-white/5 overflow-hidden p-6 font-sans group"
    >
      {/* Subtle background glow */}
      <div className="absolute top-0 right-0 w-64 h-64 bg-yellow-500/5 rounded-full blur-[80px] -translate-y-1/2 translate-x-1/3 pointer-events-none transition-opacity duration-1000 group-hover:opacity-75 opacity-30" />

      {/* Header */}
      <div className="flex items-center justify-between z-10">
        <span className="text-[10px] tracking-widest text-white/50 font-semibold uppercase">
          02 / Payments
        </span>
        <span className="text-[10px] tracking-widest text-white/30 uppercase">
          Intents
        </span>
      </div>

      {/* Flowchart / Timeline */}
      <div className="flex-1 mt-4 relative z-10 flex flex-col max-w-[200px] mx-auto w-full">
        {/* Vertical Line */}
        <div className="absolute left-[11px] top-3 bottom-3 w-[1px] bg-white/10 timeline-line" />

        <div className="flex flex-col gap-6">
          {timelineData.map((node) => {
            const isActive = node.status === "active";
            const isPast = node.status === "past";

            return (
              <div
                key={node.id}
                className="timeline-node flex items-center gap-4 relative"
              >
                {/* Node Dot Container */}
                <div className="relative flex items-center justify-center w-6 h-6 shrink-0">
                  {isActive && (
                    <div className="absolute inset-0 rounded-full border border-yellow-400 pulse-ring" />
                  )}
                  <div
                    className={`w-2 h-2 rounded-full z-10 ${
                      isActive
                        ? "bg-yellow-400 pulse-dot"
                        : isPast
                        ? "bg-white/40"
                        : "bg-[#0a0a0f] border border-white/20"
                    }`}
                  />
                </div>

                {/* Node Label */}
                <span
                  className={`text-xs font-medium tracking-wide ${
                    isActive
                      ? "text-yellow-400"
                      : isPast
                      ? "text-white/70"
                      : "text-white/30"
                  }`}
                >
                  {node.label}
                </span>
              </div>
            );
          })}
        </div>
      </div>

      {/* Footer Micro-text */}
      <div className="mt-auto pt-5 border-t border-white/5 flex items-center justify-between z-10">
        <span className="text-[9px] font-mono tracking-widest text-white/20 uppercase">
          Webhook: stripe.evt
        </span>
        <span className="text-[9px] font-mono tracking-widest text-white/20 uppercase">
          Idempotency: 24h
        </span>
      </div>
    </div>
  );
}
