"use client";

import React, { useEffect, useRef, useState } from 'react';
import gsap from 'gsap';
import { ScrollTrigger } from 'gsap/ScrollTrigger';

gsap.registerPlugin(ScrollTrigger);

// Custom Mouse-Tracking Card Component
const BentoCard = ({ children, className, index, setRef }: { children: React.ReactNode, className: string, index: number, setRef: (el: HTMLDivElement | null) => void }) => {
  const [mousePosition, setMousePosition] = useState({ x: 0, y: 0 });
  const [isHovering, setIsHovering] = useState(false);

  const handleMouseMove = (e: React.MouseEvent<HTMLDivElement>) => {
    const rect = e.currentTarget.getBoundingClientRect();
    setMousePosition({
      x: e.clientX - rect.left,
      y: e.clientY - rect.top,
    });
  };

  return (
    <div
      ref={setRef}
      onMouseMove={handleMouseMove}
      onMouseEnter={() => setIsHovering(true)}
      onMouseLeave={() => setIsHovering(false)}
      className={`relative rounded-[2rem] bg-[#0c0c11] border border-white/[0.05] overflow-hidden group transition-transform duration-500 hover:-translate-y-1 hover:shadow-[0_20px_60px_rgba(255,255,255,0.1)] ${className}`}
    >
      {/* Reactive Spotlight Border / Glow */}
      <div 
        className="pointer-events-none absolute -inset-px rounded-[2rem] opacity-0 transition-opacity duration-300 group-hover:opacity-100 z-50"
        style={{
          background: `radial-gradient(400px circle at ${mousePosition.x}px ${mousePosition.y}px, rgba(255,255,255,0.1), transparent 40%)`
        }}
      />
      
      {/* Base subtle glow inside */}
      <div className="absolute inset-0 bg-gradient-to-b from-white/[0.02] to-transparent pointer-events-none"></div>

      {children}
    </div>
  );
};

export default function BentoGrid() {
  const containerRef = useRef<HTMLDivElement>(null);
  const cardsRef = useRef<(HTMLDivElement | null)[]>([]);

  useEffect(() => {
    if (!containerRef.current) return;
    const ctx = gsap.context(() => {
      // 1. Staggered Card Entrance
      gsap.fromTo(cardsRef.current, 
        { y: 50, opacity: 0, scale: 0.95 },
        { 
          y: 0, opacity: 1, scale: 1, 
          duration: 0.8, 
          stagger: 0.15,
          ease: "power3.out",
          scrollTrigger: {
            trigger: containerRef.current,
            start: "top 75%",
            toggleActions: "play none none reverse"
          }
        }
      );

      // 2. Integration Icons Floating Animation (Continuous)
      gsap.to(".integration-icon", {
        y: -8,
        rotation: "+=5",
        duration: 2,
        yoyo: true,
        repeat: -1,
        ease: "sine.inOut",
        stagger: 0.2
      });

      // 3. Framework Badges Floating Animation (Continuous)
      gsap.to(".framework-badge-1", { y: -10, rotation: -10, duration: 2.5, yoyo: true, repeat: -1, ease: "sine.inOut" });
      gsap.to(".framework-badge-2", { y: -8, duration: 2.2, yoyo: true, repeat: -1, ease: "sine.inOut", delay: 0.5 });
      gsap.to(".framework-badge-3", { y: -12, rotation: 10, duration: 2.8, yoyo: true, repeat: -1, ease: "sine.inOut", delay: 1 });
      
      // 4. API Grid Rows sequential light-up on scroll
      gsap.fromTo(".api-row", 
        { opacity: 0.2, scale: 0.95 },
        { 
          opacity: 0.8, scale: 1, 
          duration: 0.5, 
          stagger: 0.1,
          scrollTrigger: {
            trigger: ".api-card",
            start: "top 80%",
            toggleActions: "play none none reverse"
          }
        }
      );
    }, containerRef);
    
    return () => ctx.revert();
  }, []);

  return (
    <section className="py-32 px-6 lg:px-12 max-w-[1200px] mx-auto w-full" ref={containerRef}>
      <div className="text-center mb-20">
        <h2 className="text-[clamp(32px,4vw,48px)] font-bold tracking-tighter text-white mb-6">
          Everything you need.<br />Nothing you don't.
        </h2>
        <p className="text-[16px] text-[#8c8c9a] max-w-[500px] mx-auto leading-relaxed">
          A truly composable commerce engine designed for speed, flexibility, and absolute control over your data.
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-3 gap-6 auto-rows-[300px]">
        
        {/* Card 1: Left Vertical */}
        <BentoCard index={0} setRef={(el) => (cardsRef.current[0] = el)} className="md:col-span-1 md:row-span-2 flex flex-col items-center text-center p-10">
          <div className="flex-1 w-full flex items-center justify-center relative">
            <div className="w-40 h-40 relative flex items-center justify-center">
              <div className="absolute w-full h-full border-[2px] border-[#ffffff]/20 rounded-full animate-[spin_10s_linear_infinite]"></div>
              <div className="absolute w-[80%] h-[80%] border-[2px] border-[#5fd58a]/20 rounded-full animate-[spin_15s_linear_infinite_reverse]"></div>
              <div className="absolute w-[60%] h-[60%] border-[2px] border-[#a996ff]/20 rounded-full animate-[spin_8s_linear_infinite]"></div>
              <div className="w-14 h-14 bg-gradient-to-br from-[#ffffff] to-[#a1a1aa] rounded-2xl shadow-[0_0_40px_rgba(255,255,255,0.6)] z-10 flex items-center justify-center group-hover:scale-110 transition-transform duration-500">
                <svg className="w-7 h-7 text-[#121218]" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>
              </div>
            </div>
          </div>
          
          <div className="mt-auto relative z-10">
            <h3 className="text-[26px] font-bold text-white mb-3 tracking-tight">The Core Engine</h3>
            <p className="text-[15px] text-[#8c8c9a] mb-8 leading-relaxed">
              1+ years of commerce architecture distilled into a single, unified graph API.
            </p>
            <button className="px-6 py-3 bg-white/5 hover:bg-white/10 border border-white/10 text-white text-[13px] font-semibold rounded-full transition-all flex items-center gap-2 mx-auto backdrop-blur-md">
              <svg className="w-4 h-4" viewBox="0 0 24 24" fill="currentColor"><path fillRule="evenodd" d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.531 1.032 1.531 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0112 6.844c.85.004 1.705.115 2.504.337 1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.019 10.019 0 0022 12.017C22 6.484 17.522 2 12 2z" clipRule="evenodd" /></svg>
              View on GitHub
            </button>
          </div>
        </BentoCard>

        {/* Card 2: Top Right Wide */}
        <BentoCard index={1} setRef={(el) => (cardsRef.current[1] = el)} className="md:col-span-2 flex flex-col md:flex-row items-center p-8 md:p-12 relative overflow-hidden">
          <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[150%] h-[150%] bg-[radial-gradient(ellipse_at_center,_rgba(255,255,255,0.08)_0%,_transparent_70%)] pointer-events-none opacity-50 group-hover:opacity-100 transition-opacity duration-700"></div>
          
          <div className="flex-1 flex justify-center mb-8 md:mb-0 relative z-10 w-full">
            <div className="flex items-center justify-center -space-x-4">
               <div className="integration-icon w-16 h-16 rounded-2xl bg-[#0a0a0e] border border-white/10 flex items-center justify-center shadow-xl rotate-[-10deg] z-10 backdrop-blur-sm">
                 <div className="w-8 h-8 rounded-full bg-orange-500/20 border border-orange-500/50 flex items-center justify-center"><div className="w-3 h-3 bg-orange-500 rounded-sm"></div></div>
               </div>
               <div className="integration-icon w-20 h-20 rounded-2xl bg-[#121218] border border-[#ffffff]/40 flex items-center justify-center shadow-[0_0_40px_rgba(255,255,255,0.3)] z-20 backdrop-blur-md">
                 <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-[#ffffff] to-[#a1a1aa] flex items-center justify-center">
                   <svg className="w-5 h-5 text-[#121218]" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2.5} d="M4 7v10c0 2.21 3.582 4 8 4s8-1.79 8-4V7M4 7c0 2.21 3.582 4 8 4s8-1.79 8-4M4 7c0-2.21 3.582-4 8-4s8 1.79 8 4m0 5c0 2.21-3.582 4-8 4s-8-1.79-8-4" /></svg>
                 </div>
               </div>
               <div className="integration-icon w-16 h-16 rounded-2xl bg-[#0a0a0e] border border-white/10 flex items-center justify-center shadow-xl rotate-[10deg] z-10 backdrop-blur-sm">
                 <div className="w-8 h-8 rounded-full bg-blue-500/20 border border-blue-500/50 flex items-center justify-center"><div className="w-3 h-3 bg-blue-500 rounded-full"></div></div>
               </div>
            </div>
          </div>

          <div className="flex-1 md:pl-12 text-center md:text-left relative z-10">
            <h3 className="text-[26px] font-bold text-white mb-3 tracking-tight">Powering AI-native workflows</h3>
            <p className="text-[15px] text-[#8c8c9a] mb-6 leading-relaxed">
              Seamlessly connect to Stripe, Shippo, and your internal AI agents via our secure MCP server.
            </p>
            <div className="inline-flex items-center gap-2 px-5 py-2.5 rounded-full bg-white/10 hover:bg-white/20 border border-white/10 text-[13px] text-white font-medium cursor-pointer transition-colors backdrop-blur-md">
              Try the Claude Code connector
            </div>
          </div>
        </BentoCard>

        {/* Card 3: Bottom Right Square 1 */}
        <div className="api-card md:col-span-1 md:row-span-1 relative h-full w-full">
          <BentoCard index={2} setRef={(el) => (cardsRef.current[2] = el)} className="flex flex-col p-8 h-full">
            <div className="flex-1 relative flex items-end justify-center mb-6">
              <div className="w-full h-32 bg-[#050508] rounded-t-xl border border-white/10 border-b-0 overflow-hidden relative shadow-2xl translate-y-4 group-hover:translate-y-0 transition-transform duration-500 ease-out">
                 <div className="absolute top-0 left-0 w-full h-6 border-b border-white/5 flex items-center px-3 gap-1.5 bg-white/[0.02]">
                   <div className="w-2 h-2 rounded-full bg-[#ff5f56]"></div>
                   <div className="w-2 h-2 rounded-full bg-[#ffbd2e]"></div>
                   <div className="w-2 h-2 rounded-full bg-[#27c93f]"></div>
                 </div>
                 <div className="p-4 pt-10 grid grid-cols-3 gap-2">
                   <div className="api-row h-8 bg-white/[0.03] rounded-md"></div>
                   <div className="api-row h-8 bg-white/[0.03] rounded-md"></div>
                   <div className="api-row h-8 bg-white/[0.03] rounded-md"></div>
                   <div className="api-row col-span-2 h-8 bg-[#ffffff]/20 rounded-md border border-[#ffffff]/30 shadow-[0_0_15px_rgba(255,255,255,0.2)]"></div>
                   <div className="api-row h-8 bg-white/[0.03] rounded-md"></div>
                 </div>
              </div>
            </div>
            <div className="text-center relative z-10">
              <h3 className="text-[20px] font-bold text-white mb-2 tracking-tight">100+ production APIs</h3>
              <p className="text-[14px] text-[#8c8c9a]">One <code className="bg-white/10 px-1.5 py-0.5 rounded text-white font-mono text-[12px] border border-white/10">install</code> away</p>
            </div>
          </BentoCard>
        </div>

        {/* Card 4: Bottom Right Square 2 */}
        <div className="md:col-span-1 md:row-span-1 relative h-full w-full">
          <BentoCard index={3} setRef={(el) => (cardsRef.current[3] = el)} className="flex flex-col p-8 h-full">
            <div className="flex-1 relative flex items-center justify-center mb-6">
              <div className="relative w-full h-32 flex items-center justify-center">
                <div className="framework-badge-1 absolute w-14 h-14 rounded-xl bg-blue-600/10 border border-blue-500/20 -translate-x-12 -translate-y-4 rotate-[-15deg] flex items-center justify-center text-blue-400 font-bold font-mono shadow-lg backdrop-blur-md">TS</div>
                <div className="framework-badge-2 absolute w-16 h-16 rounded-2xl bg-white text-black font-bold flex items-center justify-center z-10 shadow-[0_0_40px_rgba(255,255,255,0.2)]">React</div>
                <div className="framework-badge-3 absolute w-14 h-14 rounded-xl bg-green-600/10 border border-green-500/20 translate-x-12 translate-y-6 rotate-[15deg] flex items-center justify-center text-green-400 font-bold font-mono shadow-lg backdrop-blur-md">Vue</div>
              </div>
            </div>
            <div className="text-center relative z-10">
              <h3 className="text-[20px] font-bold text-white mb-2 tracking-tight">Any framework</h3>
              <p className="text-[14px] text-[#8c8c9a]">All frontend code welcome</p>
            </div>
          </BentoCard>
        </div>

      </div>
    </section>
  );
}
