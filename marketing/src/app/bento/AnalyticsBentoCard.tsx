"use client";

import React, { useRef } from "react";
import { gsap } from "gsap";
import { useGSAP } from "@gsap/react";

export default function AnalyticsBentoCard() {
  const container = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Continuous flowing line effect using strokeDashoffset
    gsap.to(".flow-line", {
      strokeDashoffset: -40,
      duration: 1,
      ease: "none",
      repeat: -1,
    });

    // Node pulsing
    gsap.to(".node-glow", {
      opacity: 0.8,
      scale: 1.1,
      duration: 1.5,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut",
      stagger: 0.2,
    });
    
    // Database cylinder scan line
    gsap.to(".db-scan", {
      y: 70,
      opacity: 0,
      duration: 2,
      repeat: -1,
      ease: "power1.inOut"
    });

  }, { scope: container });

  return (
    <div
      ref={container}
      className="relative overflow-hidden w-full h-full bg-[#0a0a0f] rounded-3xl border border-white/5 p-6 flex flex-col justify-between group"
    >
      {/* Background radial gradient */}
      <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[150%] h-[150%] bg-[radial-gradient(ellipse_at_center,rgba(25,25,35,0.4)_0%,rgba(10,10,15,0)_50%)] pointer-events-none" />

      {/* Header */}
      <div className="flex justify-between items-center z-10 relative">
        <span className="text-[10px] tracking-widest text-white/50 font-mono uppercase">05 / ANALYTICS</span>
        <span className="text-[10px] tracking-widest text-white/50 font-mono uppercase">TIMESCALEDB</span>
      </div>

      {/* Visualization */}
      <div className="flex-1 w-full flex items-center justify-center relative my-8 min-h-full">
        {/* Nodes and SVG connections */}
        <div className="relative w-full max-w-sm flex items-center justify-between z-10 px-4">
            
            {/* SVG Lines */}
            <svg className="absolute inset-0 w-full h-full pointer-events-none" style={{ zIndex: -1 }}>
                {/* Line 1 */}
                <path d="M 60 75 L 150 75" stroke="rgba(255,255,255,0.1)" strokeWidth="2" fill="none" />
                <path d="M 60 75 L 150 75" className="flow-line" stroke="#f97316" strokeWidth="2" fill="none" strokeDasharray="10 30" />
                
                {/* Line 2 */}
                <path d="M 230 75 L 320 75" stroke="rgba(255,255,255,0.1)" strokeWidth="2" fill="none" />
                <path d="M 230 75 L 320 75" className="flow-line" stroke="#eab308" strokeWidth="2" fill="none" strokeDasharray="10 30" />
            </svg>

            {/* RabbitMQ Node */}
            <div className="relative flex flex-col items-center">
                <div className="absolute inset-0 bg-orange-500/20 rounded-full blur-xl node-glow" />
                <div className="w-14 h-14 rounded-xl bg-[#121218] border border-white/10 flex items-center justify-center shadow-lg relative z-10 overflow-hidden group-hover:border-orange-500/30 transition-colors duration-500">
                    <div className="w-8 h-8 rounded-full border-2 border-orange-500/50 flex items-center justify-center">
                        <div className="w-4 h-4 bg-orange-500/80 rounded-sm" />
                    </div>
                </div>
                <span className="mt-3 text-[9px] text-white/40 font-mono tracking-wider">EXCHANGE</span>
            </div>

            {/* Analytics Worker */}
            <div className="relative flex flex-col items-center">
                <div className="absolute inset-0 bg-blue-500/20 rounded-full blur-xl node-glow" />
                <div className="w-14 h-14 rounded-xl bg-[#121218] border border-white/10 flex items-center justify-center shadow-lg relative z-10 overflow-hidden group-hover:border-blue-500/30 transition-colors duration-500">
                     <svg className="w-6 h-6 text-blue-400" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                        <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M19.428 15.428a2 2 0 00-1.022-.547l-2.387-.477a6 6 0 00-3.86.517l-.318.158a6 6 0 01-3.86.517L6.05 15.21a2 2 0 00-1.806.547M8 4h8l-1 1v5.172a2 2 0 00.586 1.414l5 5c1.26 1.26.367 3.414-1.415 3.414H4.828c-1.782 0-2.674-2.154-1.414-3.414l5-5A2 2 0 009 10.172V5L8 4z" />
                    </svg>
                </div>
                <span className="mt-3 text-[9px] text-white/40 font-mono tracking-wider">WORKER</span>
            </div>

            {/* TimescaleDB Node */}
            <div className="relative flex flex-col items-center">
                <div className="absolute inset-0 bg-yellow-500/20 rounded-full blur-xl node-glow" />
                <div className="w-16 h-20 rounded-lg bg-[#121218] border border-white/10 flex flex-col items-center justify-center shadow-lg relative z-10 overflow-hidden group-hover:border-yellow-500/30 transition-colors duration-500">
                    <div className="absolute top-0 left-0 w-full h-full bg-yellow-400/80 db-scan blur-[1px]" />
                    {/* Database disks */}
                    <div className="space-y-1">
                        <div className="w-10 h-3 border border-yellow-500/30 rounded-[50%] bg-yellow-500/10 shadow-[0_0_8px_rgba(234,179,8,0.2)]" />
                        <div className="w-10 h-3 border border-yellow-500/30 rounded-[50%] bg-yellow-500/10 shadow-[0_0_8px_rgba(234,179,8,0.2)]" />
                        <div className="w-10 h-3 border border-yellow-500/30 rounded-[50%] bg-yellow-500/10 shadow-[0_0_8px_rgba(234,179,8,0.2)]" />
                    </div>
                </div>
                <span className="mt-3 text-[9px] text-white/40 font-mono tracking-wider">HYPERTABLE</span>
            </div>
        </div>
      </div>

      {/* Footer */}
      <div className="flex justify-between items-center z-10 relative mt-4 border-t border-white/5 pt-4">
        <span className="text-[10px] tracking-widest text-white/30 font-mono uppercase">WORKER: rabbitmq</span>
        <span className="text-[10px] tracking-widest text-white/30 font-mono uppercase">ENGINE: timescaledb</span>
      </div>
    </div>
  );
}
