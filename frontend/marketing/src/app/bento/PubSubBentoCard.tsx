"use client";

import React, { useRef } from "react";
import { useGSAP } from "@gsap/react";
import gsap from "gsap";

export default function PubSubBentoCard() {
  const containerRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Bus core glow animation
    gsap.to(".bus-core", {
      boxShadow: "0 0 40px 10px rgba(168, 85, 247, 0.15)",
      backgroundColor: "rgba(168, 85, 247, 0.15)",
      duration: 2,
      yoyo: true,
      repeat: -1,
      ease: "sine.inOut"
    });

    // Stagger block appearances
    gsap.from(".svc-block", {
      y: 20,
      opacity: 0,
      stagger: 0.15,
      duration: 1,
      ease: "power3.out"
    });

    // Dash offset animation for the connecting lines
    gsap.to(".flow-line", {
      strokeDashoffset: -20,
      duration: 1,
      repeat: -1,
      ease: "none"
    });

    // Animate packets flowing
    const createFlow = (
      selector: string,
      xStart: string,
      yStart: string,
      xEnd: string,
      yEnd: string,
      delayOffset: number
    ) => {
      const dots = gsap.utils.toArray(selector) as HTMLElement[];
      dots.forEach((dot, i) => {
        const tl = gsap.timeline({ repeat: -1, delay: i * 0.8 + delayOffset });
        tl.fromTo(
          dot,
          { left: xStart, top: yStart, opacity: 0, scale: 0 },
          { left: xStart, top: yStart, opacity: 1, scale: 1, duration: 0.2 }
        )
          .to(dot, {
            left: xEnd,
            top: yEnd,
            duration: 1.5,
            ease: "none"
          })
          .to(
            dot,
            {
              opacity: 0,
              scale: 0,
              duration: 0.2
            },
            "-=0.2"
          );
      });
    };

    // Flow from Top nodes to Center
    createFlow(".packet-tl", "25%", "25%", "50%", "50%", 0);
    createFlow(".packet-tr", "75%", "25%", "50%", "50%", 0.4);

    // Flow from Center to Bottom nodes
    createFlow(".packet-bl", "50%", "50%", "25%", "75%", 0.2);
    createFlow(".packet-br", "50%", "50%", "75%", "75%", 0.6);

  }, { scope: containerRef });

  return (
    <div
      ref={containerRef}
      className="relative w-full h-full min-h-full bg-[#121218] border border-white/5 rounded-3xl p-6 overflow-hidden flex flex-col font-sans"
    >
      {/* Background gradients */}
      <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(168,85,247,0.06)_0%,transparent_70%)] pointer-events-none" />

      {/* Header */}
      <div className="flex justify-between items-center w-full relative z-20">
        <span className="text-[10px] tracking-widest text-white/50 uppercase">03 / PUB-SUB</span>
        <span className="text-[10px] tracking-widest text-white/50 uppercase">REDIS</span>
      </div>

      {/* Diagram Area */}
      <div className="absolute inset-0 w-full h-full pointer-events-none">
        
        {/* Connection Lines */}
        <svg className="absolute inset-0 w-full h-full" preserveAspectRatio="none">
          <line
            x1="25%"
            y1="25%"
            x2="50%"
            y2="50%"
            stroke="rgba(168, 85, 247, 0.2)"
            strokeWidth="1.5"
            strokeDasharray="4 4"
            className="flow-line"
          />
          <line
            x1="75%"
            y1="25%"
            x2="50%"
            y2="50%"
            stroke="rgba(168, 85, 247, 0.2)"
            strokeWidth="1.5"
            strokeDasharray="4 4"
            className="flow-line"
          />
          <line
            x1="50%"
            y1="50%"
            x2="25%"
            y2="75%"
            stroke="rgba(168, 85, 247, 0.2)"
            strokeWidth="1.5"
            strokeDasharray="4 4"
            className="flow-line"
          />
          <line
            x1="50%"
            y1="50%"
            x2="75%"
            y2="75%"
            stroke="rgba(168, 85, 247, 0.2)"
            strokeWidth="1.5"
            strokeDasharray="4 4"
            className="flow-line"
          />
        </svg>

        {/* Top Nodes */}
        <div className="absolute top-[25%] left-[25%] -translate-x-1/2 -translate-y-1/2 z-20">
          <ServiceBlock name="order-service" />
        </div>
        <div className="absolute top-[25%] left-[75%] -translate-x-1/2 -translate-y-1/2 z-20">
          <ServiceBlock name="inventory-management" />
        </div>

        {/* Bottom Nodes */}
        <div className="absolute top-[75%] left-[25%] -translate-x-1/2 -translate-y-1/2 z-20">
          <ServiceBlock name="analytics" />
        </div>
        <div className="absolute top-[75%] left-[75%] -translate-x-1/2 -translate-y-1/2 z-20">
          <ServiceBlock name="webhooks" />
        </div>

        {/* Center Redis Event Bus */}
        <div className="bus-core absolute top-[50%] left-[50%] -translate-x-1/2 -translate-y-1/2 w-48 h-12 rounded-full border border-purple-500/30 bg-purple-500/10 flex items-center justify-center shadow-[0_0_20px_rgba(168,85,247,0.1)] backdrop-blur-md z-20">
          <div className="absolute inset-0 rounded-full border border-purple-400/20 animate-[ping_3s_ease-in-out_infinite]" />
          <span className="text-[10px] font-mono tracking-widest text-purple-300">EVENT_BUS</span>
        </div>

        {/* Animated Packets */}
        {[0, 1, 2].map((i) => <Packet key={`tl-${i}`} className="packet-tl" />)}
        {[0, 1, 2].map((i) => <Packet key={`tr-${i}`} className="packet-tr" />)}
        {[0, 1, 2].map((i) => <Packet key={`bl-${i}`} className="packet-bl" />)}
        {[0, 1, 2].map((i) => <Packet key={`br-${i}`} className="packet-br" />)}
      </div>

      {/* Footer */}
      <div className="flex justify-between items-center w-full mt-auto relative z-20">
        <span className="text-[10px] tracking-widest text-white/40 font-mono uppercase">Mode: Append-only</span>
        <span className="text-[10px] tracking-widest text-white/40 font-mono uppercase">Ack: consumer_grp</span>
      </div>
    </div>
  );
}

function ServiceBlock({ name }: { name: string }) {
  return (
    <div className="svc-block px-3 py-1.5 rounded-md bg-[#181820] border border-white/10 shadow-lg backdrop-blur-sm">
      <span className="text-[11px] font-mono text-white/70 tracking-wide whitespace-nowrap">
        {name}
      </span>
    </div>
  );
}

function Packet({ className }: { className: string }) {
  return (
    <div
      className={`absolute w-1.5 h-1.5 rounded-full bg-purple-400 shadow-[0_0_10px_2px_rgba(168,85,247,0.9)] -translate-x-1/2 -translate-y-1/2 z-30 ${className}`}
    />
  );
}
