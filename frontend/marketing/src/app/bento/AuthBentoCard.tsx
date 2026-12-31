"use client";

import React, { useRef } from "react";
import { useGSAP } from "@gsap/react";
import gsap from "gsap";
import { Lock, Unlock, Database, Key, ShieldCheck, ArrowRight, Server } from "lucide-react";

export default function AuthBentoCard() {
  const container = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    const tl = gsap.timeline({ repeat: -1, repeatDelay: 1, defaults: { ease: "power2.inOut" } });

    // Request comes in (top right)
    tl.fromTo(".req-node", 
      { y: -30, opacity: 0, scale: 0.8 }, 
      { y: 0, opacity: 1, scale: 1, duration: 0.6, stagger: 0.2 }
    )
    // Flow travels down to gateway
    .to(".flow-line-1", { scaleY: 1, transformOrigin: "top center", duration: 0.4 })
    // Gateway processing
    .to(".gateway-node", { 
      borderColor: "rgba(255,255,255,0.3)", 
      boxShadow: "0 0 20px rgba(74,222,128,0.1)", 
      color: "#fff",
      duration: 0.4 
    })
    // Splitting paths horizontally to Redis and API Key
    .to(".flow-line-split", { scaleX: 1, transformOrigin: "left center", duration: 0.4 })
    .to(".flow-line-down", { scaleY: 1, transformOrigin: "top center", duration: 0.3 })
    
    // Nodes lighting up
    .to(".db-node, .key-node", { 
      borderColor: "rgba(255,255,255,0.2)",
      scale: 1.05,
      duration: 0.3,
      stagger: 0.1
    })

    // Animation to bottom left (JWT)
    .to(".flow-line-jwt", { strokeDashoffset: 0, duration: 0.6 })
    
    // Locks unlocking
    .to(".lock-icon", { rotation: -15, scale: 1.1, color: "#4ade80", duration: 0.3 })
    .to(".lock-icon-svg", { attr: { d: "M7 10V7a5 5 0 0110 0v3m-5 4v2m-5-2v2m10-2v2m-7-2a2 2 0 114 0 2 2 0 01-4 0z" }, duration: 0 }, "<") // Morphish trick
    
    // Final check success
    .to(".auth-success", { opacity: 1, x: 5, duration: 0.4, stagger: 0.1 })
    
    // Fade out to loop
    .to(".req-node, .flow-line-1, .gateway-node, .flow-line-split, .flow-line-down, .db-node, .key-node, .lock-icon, .auth-success", { 
      opacity: 0, 
      delay: 1.5, 
      duration: 0.5, 
      clearProps: "all" 
    })
    .set(".flow-line-jwt", { strokeDashoffset: 100 });

  }, { scope: container });

  return (
    <div ref={container} className="w-full h-full bg-[#121218] border border-white/5 rounded-[2rem] relative overflow-hidden group font-sans">
      {/* The Cutout - This visually removes the top-left quadrant on desktop */}
      <div className="hidden md:block absolute -top-[2px] -left-[2px] w-[calc(50%+12px)] h-[304px] bg-[#0c0c11] border-b border-r border-white/5 rounded-br-[2rem] z-10 pointer-events-none"></div>
      
      {/* Subtle background glow */}
      <div className="absolute top-[30%] right-[30%] w-64 h-64 bg-emerald-500/5 rounded-full blur-[80px] pointer-events-none"></div>

      {/* TOP RIGHT: API Gateway & Incoming Flow */}
      <div className="absolute top-8 right-8 z-20 flex flex-col items-end">
        <div className="text-[10px] tracking-widest text-white/50 font-bold mb-10">08 / AUTH</div>
      </div>

      <div className="absolute top-20 right-8 w-[calc(50%-2rem)] h-[calc(50%-5rem)] z-20 flex flex-col items-center">
        {/* Incoming Requests */}
        <div className="flex gap-2 mb-4">
          <div className="req-node w-6 h-6 rounded-full bg-white/5 border border-white/10 flex items-center justify-center">
            <ArrowRight className="w-3 h-3 text-white/40 rotate-90" />
          </div>
          <div className="req-node w-6 h-6 rounded-full bg-white/5 border border-white/10 flex items-center justify-center">
            <ArrowRight className="w-3 h-3 text-white/40 rotate-90" />
          </div>
        </div>

        <div className="w-[1px] h-8 bg-white/20 flow-line-1 scale-y-0"></div>

        {/* API Gateway */}
        <div className="gateway-node w-32 py-2.5 bg-black/40 border border-white/5 rounded-lg flex items-center justify-center gap-2 backdrop-blur-sm text-white/50 transition-colors">
          <Server className="w-3.5 h-3.5" />
          <span className="text-[9px] tracking-widest uppercase font-semibold">Gateway</span>
        </div>
        
        {/* Split paths */}
        <div className="relative w-full h-12 flex justify-center mt-2">
          <div className="absolute top-0 w-[1px] h-4 bg-white/10 flow-line-down scale-y-0 origin-top"></div>
          <div className="absolute top-4 w-24 border-t border-white/10 flow-line-split scale-x-0"></div>
          
          <div className="absolute top-4 left-[calc(50%-3rem)] w-[1px] h-8 bg-white/10 flow-line-down scale-y-0 origin-top"></div>
          <div className="absolute top-4 right-[calc(50%-3rem)] w-[1px] h-8 bg-white/10 flow-line-down scale-y-0 origin-top"></div>
        </div>
      </div>

      {/* BOTTOM RIGHT: Caching & API Key DB */}
      <div className="absolute bottom-8 right-8 w-[calc(50%-2rem)] z-20 flex justify-center gap-6">
        <div className="flex flex-col items-center gap-3">
          <div className="db-node w-10 h-10 rounded-xl bg-indigo-500/10 border border-indigo-500/20 flex items-center justify-center">
            <Database className="w-4 h-4 text-indigo-400" />
          </div>
          <span className="text-[8px] tracking-widest text-white/40 uppercase">Redis</span>
        </div>
        
        <div className="flex flex-col items-center gap-3">
          <div className="key-node w-10 h-10 rounded-xl bg-amber-500/10 border border-amber-500/20 flex items-center justify-center">
            <Key className="w-4 h-4 text-amber-400" />
          </div>
          <span className="text-[8px] tracking-widest text-white/40 uppercase">Hash</span>
        </div>
      </div>

      {/* BOTTOM LEFT: JWT Final Result */}
      <div className="absolute bottom-8 left-8 w-[calc(50%-2rem)] z-20">
        <div className="text-[10px] tracking-widest text-white/50 font-bold mb-6">JWT</div>
        
        <div className="flex items-center gap-4 mt-6">
          <div className="lock-icon text-white/20">
            <Lock className="w-5 h-5 lock-icon-svg" />
          </div>
          <div className="flex flex-col gap-1 auth-success opacity-0 -translate-x-2">
            <div className="text-[10px] text-emerald-400 tracking-wider font-mono font-semibold">200 VALID</div>
            <div className="text-[8.5px] text-white/40 uppercase tracking-wide">Bearer JWT OK</div>
          </div>
        </div>
      </div>

      {/* SVG Flow Lines across Quadrants */}
      <svg className="absolute inset-0 w-full h-full pointer-events-none z-15" style={{ zIndex: 15 }}>
        <path 
          className="flow-line-jwt"
          d="M 65% 50% C 65% 70%, 35% 70%, 25% 82%" 
          fill="none" 
          stroke="rgba(74, 222, 128, 0.4)" 
          strokeWidth="1.5" 
          strokeDasharray="4 4"
          strokeDashoffset="100"
          style={{ transition: 'stroke-dashoffset 0.1s' }}
        />
      </svg>
    </div>
  );
}
