"use client";

import React, { useRef, useState, useEffect } from 'react';

export default function CtaSection() {
  const containerRef = useRef<HTMLDivElement>(null);
  const [mousePosition, setMousePosition] = useState({ x: 0, y: 0 });
  const [isHovering, setIsHovering] = useState(false);

  useEffect(() => {
    const container = containerRef.current;
    if (!container) return;

    const handleMouseMove = (e: MouseEvent) => {
      const rect = container.getBoundingClientRect();
      const x = e.clientX - rect.left;
      const y = e.clientY - rect.top;
      setMousePosition({ x, y });
    };

    container.addEventListener('mousemove', handleMouseMove);
    container.addEventListener('mouseenter', () => setIsHovering(true));
    container.addEventListener('mouseleave', () => setIsHovering(false));

    return () => {
      container.removeEventListener('mousemove', handleMouseMove);
      container.removeEventListener('mouseenter', () => setIsHovering(true));
      container.removeEventListener('mouseleave', () => setIsHovering(false));
    };
  }, []);

  return (
    <section className="py-12 px-6 max-w-[1200px] mx-auto w-full relative z-10 mb-20">
      <div 
        ref={containerRef}
        className="relative overflow-hidden rounded-[2rem] border border-white/10 bg-[#0a0a0e] px-12 py-16 text-center shadow-2xl flex flex-col items-center justify-center transition-colors duration-500 hover:border-white/20 group w-full"
      >
        {/* Ambient base glow */}
        <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_bottom,_rgba(124,92,255,0.15)_0%,_transparent_70%)] opacity-50"></div>
        
        {/* Reactive Spotlight */}
        <div 
          className="pointer-events-none absolute -inset-px rounded-[2rem] opacity-0 transition-opacity duration-300 group-hover:opacity-100"
          style={{
            background: `radial-gradient(600px circle at ${mousePosition.x}px ${mousePosition.y}px, rgba(124, 92, 255, 0.15), transparent 40%)`
          }}
        />

        <div className="relative z-10 max-w-2xl mx-auto flex flex-col items-center">
          <div className="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-white/5 border border-white/10 text-[11px] text-[#8c8c9a] font-medium mb-8">
            <span className="w-1.5 h-1.5 rounded-full bg-[#5fd58a] animate-pulse"></span>
            Ready for production
          </div>
          
          <h2 className="text-[clamp(40px,5vw,64px)] font-bold mb-8 tracking-tighter text-transparent bg-clip-text bg-gradient-to-b from-white to-white/60 leading-[1.1]">
            See you in the dashboard.
          </h2>
          
          <p className="text-[16px] text-[#8c8c9a] mb-10 max-w-md">
            Join thousands of forward-thinking teams building the next generation of headless commerce on Fabric.
          </p>

          <button className="relative overflow-hidden group/btn px-8 py-4 bg-white text-black font-semibold rounded-full text-[15px] transition-transform hover:scale-105 active:scale-95 shadow-[0_0_40px_rgba(255,255,255,0.3)]">
            <span className="relative z-10 flex items-center gap-2">
              Start building for free
              <svg className="w-4 h-4 transition-transform group-hover/btn:translate-x-1" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M14 5l7 7m0 0l-7 7m7-7H3" />
              </svg>
            </span>
            <div className="absolute inset-0 bg-gradient-to-r from-white via-[#f0f0f0] to-white opacity-0 group-hover/btn:opacity-100 transition-opacity"></div>
          </button>
        </div>

        {/* Decorative Grid Background */}
        <div className="absolute inset-0 bg-[url('data:image/svg+xml;base64,PHN2ZyB3aWR0aD0iNDAiIGhlaWdodD0iNDAiIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyI+PGNpcmNsZSBjeD0iMSIgY3k9IjEiIHI9IjEiIGZpbGw9InJnYmEoMjU1LDI1NSwyNTUsMC4wNSkiLz48L3N2Zz4=')] [mask-image:radial-gradient(ellipse_at_center,black_10%,transparent_80%)] opacity-30 pointer-events-none"></div>
      </div>
    </section>
  );
}
