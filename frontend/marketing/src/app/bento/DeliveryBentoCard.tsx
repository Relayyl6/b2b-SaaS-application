"use client";

import React, { useRef } from "react";
import { useGSAP } from "@gsap/react";
import gsap from "gsap";

const DeliveryBentoCard = () => {
  const containerRef = useRef<HTMLDivElement>(null);
  const nodesRef = useRef<(HTMLDivElement | null)[]>([]);
  const lineRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Animate the vertical line height
    gsap.fromTo(
      lineRef.current,
      { height: 0 },
      { height: "100%", duration: 1.5, ease: "power3.inOut" }
    );

    // Stagger in the nodes
    gsap.fromTo(
      nodesRef.current,
      { opacity: 0, x: -10 },
      { opacity: 1, x: 0, duration: 0.8, stagger: 0.2, ease: "power2.out", delay: 0.5 }
    );

    // Pulse the active node
    const activeNode = nodesRef.current[3]; // OutForDelivery
    if (activeNode) {
      const dot = activeNode.querySelector(".pulse-dot");
      if (dot) {
        gsap.to(dot, {
          scale: 1.5,
          opacity: 0.4,
          duration: 1.5,
          repeat: -1,
          yoyo: true,
          ease: "sine.inOut"
        });
      }
    }
  }, { scope: containerRef });

  const states = [
    { label: "Pending", active: false },
    { label: "PickedUp", active: false },
    { label: "InTransit", active: false },
    { label: "OutForDelivery", active: true },
    { label: "Delivered", active: false },
  ];

  return (
    <div
      ref={containerRef}
      className="relative w-full h-full bg-[#0a0a0f] rounded-2xl border border-white/5 overflow-hidden flex flex-col p-6"
    >
      {/* Radial Gradient Glow */}
      <div className="absolute top-0 left-1/2 -translate-x-1/2 w-[80%] h-[40%] bg-blue-500/10 blur-[60px] rounded-full pointer-events-none" />

      {/* Header */}
      <div className="flex justify-between items-center mb-8 relative z-10">
        <span className="text-[10px] tracking-[0.2em] text-white/50 font-medium uppercase">06 / Delivery</span>
        <span className="text-[10px] tracking-[0.2em] text-white/30 font-medium uppercase">Logistics</span>
      </div>

      {/* Content - State Machine */}
      <div className="flex-1 relative flex flex-col justify-center pl-4 z-10 my-4">
        <div className="absolute left-[23px] top-[10%] bottom-[10%] w-[1px] bg-white/5">
          <div ref={lineRef} className="w-full bg-gradient-to-b from-transparent via-blue-500/50 to-transparent" />
        </div>

        <div className="flex flex-col gap-6 relative">
          {states.map((state, i) => (
            <div
              key={state.label}
              ref={(el) => { nodesRef.current[i] = el; }}
              className="flex items-center gap-6 group"
            >
              {/* Node Dot */}
              <div className="relative flex items-center justify-center w-[18px] h-full">
                {state.active ? (
                  <>
                    <div className="absolute w-[8px] h-full bg-blue-400 rounded-full z-10" />
                    <div className="pulse-dot absolute w-[16px] h-full bg-blue-500 rounded-full blur-[4px] z-0" />
                    <div className="absolute w-[24px] h-full border border-blue-500/30 rounded-full" />
                  </>
                ) : (
                  <div className="w-[6px] h-full bg-white/20 rounded-full group-hover:bg-white/40 transition-colors" />
                )}
              </div>
              
              {/* Node Label */}
              <span className={`text-[11px] tracking-widest uppercase font-semibold ${state.active ? 'text-blue-100 drop-shadow-[0_0_8px_rgba(59,130,246,0.8)]' : 'text-white/40 group-hover:text-white/60 transition-colors'}`}>
                {state.label}
              </span>
            </div>
          ))}
        </div>
      </div>

      {/* Footer Micro-text */}
      <div className="mt-auto flex justify-between items-center pt-6 border-t border-white/5 relative z-10">
        <span className="text-[9px] tracking-widest text-white/30 font-mono">EMIT: shipment_created</span>
        <span className="text-[9px] tracking-widest text-white/30 font-mono">ACK: delivery</span>
      </div>
    </div>
  );
};

export default DeliveryBentoCard;
