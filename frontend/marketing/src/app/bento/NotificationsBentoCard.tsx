"use client";

import React, { useRef } from "react";
import gsap from "gsap";
import { useGSAP } from "@gsap/react";

gsap.registerPlugin(useGSAP);

export default function NotificationsBentoCard() {
  const container = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const mainTl = gsap.timeline({ repeat: -1, delay: 0.5 });
    
    // Packet 1: Outbox -> Email
    mainTl.set(".packet-1", { x: 0, y: 0, opacity: 0, scale: 0.5 })
      .to(".packet-1", { opacity: 1, scale: 1, duration: 0.3, ease: "power2.out" })
      .to(".packet-1", { y: -80, duration: 0.6, ease: "power1.inOut" })
      .to(".packet-1", { x: 80, duration: 0.6, ease: "power1.inOut" })
      .to(".packet-1", { opacity: 0, scale: 0.5, duration: 0.3 })
      // Packet 2: Outbox -> SMS
      .set(".packet-2", { x: 0, y: 0, opacity: 0, scale: 0.5 }, "-=0.5")
      .to(".packet-2", { opacity: 1, scale: 1, duration: 0.3, ease: "power2.out" }, "-=0.5")
      .to(".packet-2", { y: -20, duration: 0.5, ease: "power1.inOut" }, "-=0.2")
      .to(".packet-2", { x: 120, duration: 0.7, ease: "power1.inOut" }, "-=0.1")
      .to(".packet-2", { opacity: 0, scale: 0.5, duration: 0.3 })
      // Packet 3: Outbox -> Push -> Fail (DLQ)
      .set(".packet-3", { x: 0, y: 0, opacity: 0, scale: 0.5, backgroundColor: "#ef4444" }, "-=0.6")
      .to(".packet-3", { opacity: 1, scale: 1, duration: 0.3, ease: "power2.out" }, "-=0.6")
      .to(".packet-3", { y: 40, duration: 0.5, ease: "power1.inOut" }, "-=0.3")
      .to(".packet-3", { x: 60, duration: 0.4, ease: "power1.inOut" }, "-=0.1")
      // Fail node flash
      .to(".node-fail", { borderColor: "#ef4444", backgroundColor: "rgba(239, 68, 68, 0.2)", duration: 0.2, yoyo: true, repeat: 1 })
      // Route to DLQ
      .to(".packet-3", { x: 180, duration: 0.6, ease: "power1.inOut" })
      .to(".packet-3", { y: 120, duration: 0.6, ease: "power1.inOut" })
      .to(".packet-3", { opacity: 0, scale: 0.5, duration: 0.3 })
      // DLQ node pulse
      .to(".dlq-pulse", { scale: 1.5, opacity: 0, duration: 0.8, ease: "power2.out" }, "-=0.3")
      .set(".dlq-pulse", { scale: 1, opacity: 0.5 });

    // Subtle floating animation for nodes
    gsap.to(".float-node", {
      y: "-=4",
      duration: 2,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
      stagger: {
        each: 0.2,
        from: "random"
      }
    });

  }, { scope: container });

  return (
    <div ref={container} className="w-full h-full bg-[#121218] border border-white/5 rounded-[2rem] relative overflow-hidden group font-sans text-white">
      {/* The Cutout - This visually removes the top-right quadrant on desktop */}
      <div className="hidden md:block absolute -top-[2px] -right-[2px] w-[calc(50%+12px)] h-[304px] bg-[#0c0c11] border-b border-l border-white/5 rounded-bl-[2rem] z-30 pointer-events-none shadow-[-10px_10px_30px_rgba(0,0,0,0.5)]"></div>
      
      {/* Gradient glow */}
      <div className="absolute -left-32 -bottom-32 w-96 h-96 bg-emerald-500/10 blur-[100px] rounded-full pointer-events-none"></div>

      {/* Grid Background */}
      <div className="absolute inset-0 z-0 opacity-20" style={{ backgroundImage: 'radial-gradient(circle at 2px 2px, rgba(255,255,255,0.15) 1px, transparent 0)', backgroundSize: '24px 24px' }}></div>

      {/* Top Left Title */}
      <div className="absolute top-8 left-8 z-20 flex items-center gap-2">
        <div className="w-2 h-2 rounded-full bg-emerald-400 animate-pulse"></div>
        <div className="text-[10px] tracking-widest text-white/50 uppercase font-medium">07 / Notifications</div>
      </div>
      
      {/* Bottom Right Title */}
      <div className="absolute bottom-8 right-8 z-20">
        <div className="text-[10px] tracking-widest text-rose-500/80 uppercase font-medium text-right mb-1">DLQ</div>
        <div className="text-[10px] tracking-wider text-white/30 uppercase">Dead Letter Queue</div>
      </div>

      {/* Architecture Diagram */}
      <div className="absolute inset-0 z-10 flex flex-col justify-center px-6 pt-8">
        
        {/* Container for the graph to keep it in the L-shape bounds */}
        <div className="relative w-full h-[60%] flex mt-auto mb-24">
          
          {/* SVG Lines */}
          <svg className="absolute inset-0 w-full h-full pointer-events-none" style={{ zIndex: -1 }}>
            {/* Outbox to Channels */}
            <path d="M 60 120 L 60 40 L 140 40" fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="1" strokeDasharray="4 4" />
            <path d="M 60 120 L 60 100 L 180 100" fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="1" strokeDasharray="4 4" />
            <path d="M 60 120 L 60 160 L 120 160" fill="none" stroke="rgba(255,255,255,0.1)" strokeWidth="1" strokeDasharray="4 4" />
            
            {/* Fail to DLQ */}
            <path d="M 120 160 L 240 160 L 240 240" fill="none" stroke="rgba(239,68,68,0.2)" strokeWidth="1" strokeDasharray="2 2" />
          </svg>

          {/* Packets */}
          <div className="absolute left-[56px] top-[116px] w-2 h-2 rounded-full bg-emerald-400 packet-1 shadow-[0_0_10px_rgba(52,211,153,0.8)] z-20"></div>
          <div className="absolute left-[56px] top-[116px] w-2 h-2 rounded-full bg-sky-400 packet-2 shadow-[0_0_10px_rgba(56,189,248,0.8)] z-20"></div>
          <div className="absolute left-[56px] top-[116px] w-2 h-2 rounded-full bg-white packet-3 shadow-[0_0_10px_rgba(255,255,255,0.8)] z-20"></div>

          {/* Nodes */}
          {/* Outbox Worker (Left) */}
          <div className="absolute left-8 top-[100px] float-node">
            <div className="bg-[#1a1a24] border border-white/10 rounded-lg p-3 flex flex-col items-center justify-center min-w-[80px] shadow-lg backdrop-blur-sm">
              <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-emerald-400 mb-2">
                <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z"></path>
              </svg>
              <span className="text-[9px] text-white/70 uppercase tracking-wider font-semibold">Outbox</span>
              <span className="text-[8px] text-white/40 uppercase tracking-widest">Worker</span>
            </div>
          </div>

          {/* Channels (Middle-ish) */}
          <div className="absolute left-[140px] top-[24px] float-node">
            <div className="bg-[#1a1a24] border border-white/10 rounded-full px-4 py-2 flex items-center gap-2 shadow-lg">
              <div className="w-1.5 h-1.5 rounded-full bg-emerald-400"></div>
              <span className="text-[10px] text-white/70 tracking-wider">Email (SendGrid)</span>
            </div>
          </div>

          <div className="absolute left-[180px] top-[84px] float-node">
            <div className="bg-[#1a1a24] border border-white/10 rounded-full px-4 py-2 flex items-center gap-2 shadow-lg">
              <div className="w-1.5 h-1.5 rounded-full bg-sky-400"></div>
              <span className="text-[10px] text-white/70 tracking-wider">SMS (Twilio)</span>
            </div>
          </div>

          <div className="absolute left-[120px] top-[144px] float-node node-fail">
            <div className="bg-[#1a1a24] border border-white/10 rounded-full px-4 py-2 flex items-center gap-2 shadow-lg">
              <div className="w-1.5 h-1.5 rounded-full bg-rose-500"></div>
              <span className="text-[10px] text-white/70 tracking-wider">Push (FCM)</span>
            </div>
          </div>

          {/* DLQ (Bottom Right area) */}
          <div className="absolute left-[220px] top-[240px] float-node">
            <div className="relative">
              <div className="absolute inset-0 rounded-lg bg-rose-500/20 dlq-pulse"></div>
              <div className="bg-[#1a1a24]/80 border border-rose-500/30 rounded-lg p-3 flex flex-col items-center justify-center min-w-[80px] shadow-[0_0_15px_rgba(225,29,72,0.15)] backdrop-blur-md relative z-10">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" className="text-rose-500 mb-1">
                  <path d="M10.29 3.86L1.82 18a2 2 0 0 0 1.71 3h16.94a2 2 0 0 0 1.71-3L13.71 3.86a2 2 0 0 0-3.42 0z"></path>
                  <line x1="12" y1="9" x2="12" y2="13"></line>
                  <line x1="12" y1="17" x2="12.01" y2="17"></line>
                </svg>
                <span className="text-[10px] text-rose-400 font-bold uppercase tracking-widest mt-1">DLQ</span>
              </div>
            </div>
          </div>

        </div>
      </div>
    </div>
  );
}
