"use client";

import React, { useRef } from 'react';
import gsap from 'gsap';
import { useGSAP } from '@gsap/react';

export default function CommandPaletteSection() {
  const containerRef = useRef<HTMLDivElement>(null);
  const paletteRef = useRef<HTMLDivElement>(null);
  const itemsRef = useRef<HTMLDivElement>(null);

  useGSAP(() => {
    // Container breathing effect
    gsap.to(paletteRef.current, {
      boxShadow: "0 0 40px rgba(255,255,255,0.05)",
      duration: 3,
      repeat: -1,
      yoyo: true,
      ease: "sine.inOut"
    });

    // Stagger items in
    const items = itemsRef.current?.children;
    if (items) {
      gsap.fromTo(items, 
        { opacity: 0, y: 10 },
        { 
          opacity: 1, 
          y: 0, 
          stagger: 0.05, 
          duration: 0.6, 
          ease: "power2.out",
          scrollTrigger: {
            trigger: paletteRef.current,
            start: "top 80%",
          }
        }
      );
    }
  }, { scope: containerRef });

  return (
    <section ref={containerRef} className="relative w-full py-24 flex flex-col items-center justify-center bg-transparent z-10 overflow-hidden text-white font-sans">
      
      {/* Background Glow */}
      <div className="absolute top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2 w-[800px] h-[600px] bg-indigo-500/10 blur-[120px] rounded-full pointer-events-none" />

      {/* Trusted By Row */}
      <div className="mb-20 flex flex-col items-center w-full max-w-4xl px-6">
        <p className="text-[10px] tracking-[0.2em] text-white/40 font-bold uppercase mb-8">Trusted by operators shipping real volume</p>
        <div className="flex flex-wrap justify-center items-center gap-8 md:gap-16 opacity-50 grayscale">
          {[1, 2, 3, 4, 5].map((i) => (
            <div key={i} className="h-8 w-28 bg-white/10 rounded-md" />
          ))}
        </div>
      </div>

      {/* Main Heading */}
      <div className="text-center mb-16 px-6">
        <h2 className="text-4xl md:text-5xl font-semibold tracking-tight mb-4">
          Do anything in two keystrokes.
        </h2>
        <p className="text-white/50 text-lg md:text-xl max-w-2xl mx-auto">
          Navigate your entire workspace, run complex workflows, and access data at the speed of thought.
        </p>
      </div>

      {/* Command Palette Mockup */}
      <div 
        ref={paletteRef}
        className="w-full max-w-2xl bg-[#121218]/90 backdrop-blur-2xl border border-white/10 shadow-2xl rounded-2xl overflow-hidden flex flex-col mb-24"
      >
        {/* Search Input */}
        <div className="h-14 border-b border-white/10 flex items-center px-4 gap-3 bg-white/[0.02]">
          <svg className="w-5 h-5 text-white/40" fill="none" viewBox="0 0 24 24" stroke="currentColor">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
          <input 
            type="text" 
            placeholder="Type a command or search..." 
            className="flex-1 bg-transparent border-none outline-none text-white placeholder:text-white/40 font-medium text-[15px]"
            readOnly
          />
          <div className="flex gap-1">
            <kbd className="px-1.5 py-0.5 bg-white/10 rounded text-[10px] font-mono text-white/60">ESC</kbd>
          </div>
        </div>

        {/* Palette Content */}
        <div className="p-2 flex flex-col gap-1 max-h-[400px] overflow-y-auto" ref={itemsRef}>
          
          {/* Category: Recent */}
          <div className="px-3 pt-3 pb-1">
            <span className="text-[10px] tracking-widest text-white/40 font-semibold uppercase">Recent</span>
          </div>
          <PaletteItem 
            icon={<path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />}
            title="Create new invoice"
            subtitle="Acme Corp - $4,500.00"
            shortcut={["C", "I"]}
          />
          <PaletteItem 
            icon={<path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z" />}
            title="View team directory"
            subtitle="Engineering & Design"
            shortcut={["V", "T"]}
          />

          {/* Category: Actions */}
          <div className="px-3 pt-3 pb-1 mt-2 border-t border-white/5">
            <span className="text-[10px] tracking-widest text-white/40 font-semibold uppercase">Actions</span>
          </div>
          <PaletteItem 
            active
            icon={<path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />}
            title="Invite team member"
            subtitle="Send email invitation"
            shortcut={["I", "M"]}
          />
          <PaletteItem 
            icon={<path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />}
            title="Open workspace settings"
            subtitle="Manage billing and preferences"
            shortcut={["⌘", ","]}
          />
          <PaletteItem 
            icon={<path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />}
            title="Export data"
            subtitle="Download CSV report"
            shortcut={["E", "D"]}
          />
        </div>
        
        {/* Footer */}
        <div className="h-9 border-t border-white/5 bg-white/[0.01] flex items-center justify-between px-4">
          <div className="flex gap-3 text-[11px] text-white/40">
            <span className="flex items-center gap-1"><kbd className="bg-white/10 px-1 rounded">↑</kbd><kbd className="bg-white/10 px-1 rounded">↓</kbd> to navigate</span>
            <span className="flex items-center gap-1"><kbd className="bg-white/10 px-1 rounded">↵</kbd> to select</span>
          </div>
          <span className="text-[10px] text-white/30">Raycast-inspired</span>
        </div>
      </div>

      {/* Alternative To Row */}
      <div className="flex flex-col items-center w-full max-w-4xl px-6">
        <p className="text-[10px] tracking-[0.2em] text-white/40 font-bold uppercase mb-8">A faster alternative to</p>
        <div className="flex flex-wrap justify-center items-center gap-8 md:gap-16 opacity-30 grayscale">
          {[1, 2, 3].map((i) => (
            <div key={i} className="h-6 w-24 bg-white/20 rounded-md" />
          ))}
        </div>
      </div>

    </section>
  );
}

function PaletteItem({ 
  icon, 
  title, 
  subtitle, 
  shortcut, 
  active = false 
}: { 
  icon: React.ReactNode; 
  title: string; 
  subtitle: string; 
  shortcut: string[];
  active?: boolean;
}) {
  return (
    <div className={`
      flex items-center gap-3 px-3 py-2 rounded-lg cursor-pointer transition-colors
      ${active ? 'bg-indigo-500/20 shadow-[inset_0_0_0_1px_rgba(99,102,241,0.2)]' : 'hover:bg-white/5'}
    `}>
      <div className={`flex-shrink-0 w-8 h-8 rounded-md flex items-center justify-center ${active ? 'bg-indigo-500/20 text-indigo-400' : 'bg-white/5 text-white/40'}`}>
        <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor">
          {icon}
        </svg>
      </div>
      <div className="flex-1 min-w-0 flex flex-col">
        <span className={`text-[14px] font-medium truncate ${active ? 'text-white' : 'text-white/90'}`}>{title}</span>
        <span className="text-[12px] text-white/40 truncate">{subtitle}</span>
      </div>
      <div className="flex items-center gap-1 flex-shrink-0 pl-3">
        {shortcut.map((key, i) => (
          <kbd key={i} className={`
            px-1.5 py-0.5 rounded text-[11px] font-mono
            ${active ? 'bg-indigo-500/30 text-indigo-200' : 'bg-white/10 text-white/50'}
          `}>
            {key}
          </kbd>
        ))}
      </div>
    </div>
  );
}
