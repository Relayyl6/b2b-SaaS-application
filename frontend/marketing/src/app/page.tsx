import React from 'react';
import Hero3D from './Hero3D';
import BentoGrid from './BentoGrid';
import TetrisSection from './TetrisSection';
import FeatureShowcase from './FeatureShowcase';
import ArchitectureBento from './ArchitectureBento';
import CommandPaletteSection from './CommandPaletteSection';
import Footer from './Footer';
import CtaSection from './CtaSection';

import GalaxyBackground from './GalaxyBackground';

export default function MarketingPage() {
  return (
    <div className="min-h-screen text-white selection:bg-indigo-500/30 [overflow-x:clip] relative">
      <GalaxyBackground />

      {/* GLASSMORPHISM FLOATING NAV */}
      <nav className="fixed top-6 inset-x-0 z-50 flex items-center justify-between px-6 max-w-[1200px] mx-auto pointer-events-none">
        
        {/* Left Cluster: Logo & Nav Items */}
        <div className="flex items-center gap-4">
          {/* Logo Pill */}
          <div className="pointer-events-auto flex items-center h-12 px-5 bg-[#1e1e28]/60 backdrop-blur-xl border border-white/10 rounded-2xl shadow-[0_8px_32px_rgba(0,0,0,0.3)] hover:bg-[#1e1e28]/80 transition-colors cursor-pointer group">
            <span className="text-[15px] font-bold tracking-tight text-white flex items-center gap-2.5">
              <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" className="w-5 h-5 transform group-hover:scale-105 transition-transform duration-300">
                <rect x="4" y="3" width="5" height="18" rx="2.5" fill="url(#logo-grad-1)" />
                <rect x="11" y="3" width="10" height="5" rx="2.5" fill="url(#logo-grad-2)" />
                <rect x="11" y="10" width="6" height="5" rx="2.5" fill="url(#logo-grad-3)" />
                <defs>
                  <linearGradient id="logo-grad-1" x1="4" y1="3" x2="9" y2="21" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#ffffff" />
                    <stop offset="1" stopColor="#a1a1aa" />
                  </linearGradient>
                  <linearGradient id="logo-grad-2" x1="11" y1="3" x2="21" y2="8" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#a996ff" />
                    <stop offset="1" stopColor="#8c75ff" />
                  </linearGradient>
                  <linearGradient id="logo-grad-3" x1="11" y1="10" x2="17" y2="15" gradientUnits="userSpaceOnUse">
                    <stop stopColor="#5fd58a" />
                    <stop offset="1" stopColor="#3eb46b" />
                  </linearGradient>
                </defs>
              </svg>
              Fabric
            </span>
          </div>
          
          {/* Nav Items Pill */}
          <div className="pointer-events-auto hidden md:flex items-center h-12 px-8 gap-8 bg-[#1e1e28]/60 backdrop-blur-xl border border-white/10 rounded-full shadow-[0_8px_32px_rgba(0,0,0,0.3)]">
            {/* Nav Items - Platform (Active) */}
            <div className="relative group flex items-center gap-1.5 text-[13px] font-semibold text-[var(--color-accent)] cursor-pointer h-full transition-colors">
              <span className="relative">
                Platform
                <span className="absolute -bottom-[14px] inset-x-0 h-[2px] bg-[var(--color-accent)] rounded-t-full"></span>
              </span>
              <svg viewBox="0 0 10 10" className="w-2 h-2 opacity-80 transition-transform group-hover:rotate-180">
                <path d="M1 3l4 4 4-4" stroke="currentColor" fill="none" strokeWidth="1.4"/>
              </svg>
              <div className="absolute top-[calc(100%+8px)] left-1/2 -translate-x-1/2 bg-[#1e1e28]/95 backdrop-blur-xl border border-white/10 rounded-xl p-2 min-w-[200px] opacity-0 invisible translate-y-[-4px] group-hover:opacity-100 group-hover:visible group-hover:translate-y-0 transition-all shadow-[0_12px_28px_rgba(0,0,0,0.4)] before:absolute before:inset-x-0 before:-top-3 before:h-3">
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">
                  Orders & Fulfillment
                  <span className="block text-[10px] text-[var(--color-muted)] mt-0.5">Track every saga end to end</span>
                </a>
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">
                  Catalog & Schema
                  <span className="block text-[10px] text-[var(--color-muted)] mt-0.5">Your own product data model</span>
                </a>
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">
                  Payments & Payouts
                  <span className="block text-[10px] text-[var(--color-muted)] mt-0.5">Know when your money lands</span>
                </a>
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">
                  Integrations
                  <span className="block text-[10px] text-[var(--color-muted)] mt-0.5">Stripe, shipping, tax, CRM</span>
                </a>
              </div>
            </div>

            {/* Nav Items - Docs */}
            <div className="relative group flex items-center gap-1.5 text-[13px] font-medium text-[var(--color-secondary)] cursor-pointer h-full hover:text-white transition-colors">
              Docs
              <svg viewBox="0 0 10 10" className="w-2 h-2 opacity-60 transition-transform group-hover:rotate-180">
                <path d="M1 3l4 4 4-4" stroke="currentColor" fill="none" strokeWidth="1.4"/>
              </svg>
              <div className="absolute top-[calc(100%+8px)] left-1/2 -translate-x-1/2 bg-[#1e1e28]/95 backdrop-blur-xl border border-white/10 rounded-xl p-2 min-w-[160px] opacity-0 invisible translate-y-[-4px] group-hover:opacity-100 group-hover:visible group-hover:translate-y-0 transition-all shadow-[0_12px_28px_rgba(0,0,0,0.4)] before:absolute before:inset-x-0 before:-top-3 before:h-3">
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">API Reference</a>
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">Quickstart</a>
                <a href="#" className="block px-3 py-2 rounded-lg text-[12.5px] text-[var(--color-secondary)] hover:bg-[#ffffff]/15 hover:text-white transition-colors">Store-as-Code</a>
              </div>
            </div>

            {/* Nav Items - Pricing */}
            <div className="text-[13px] font-medium text-[var(--color-secondary)] cursor-pointer h-full flex items-center hover:text-white transition-colors">
              Pricing
            </div>

            <div className="text-[13px] font-medium text-[var(--color-secondary)] cursor-pointer h-full flex items-center hover:text-white transition-colors">
              Blog
            </div>
          </div>
        </div>

        {/* Middle: Search Pill */}
        <div className="pointer-events-auto hidden lg:flex flex-1 max-w-[280px] mx-4 items-center h-12 px-4 bg-[#1e1e28]/40 hover:bg-[#1e1e28]/60 backdrop-blur-xl border border-white/10 rounded-2xl shadow-[0_8px_32px_rgba(0,0,0,0.3)] text-[13px] text-[var(--color-secondary)] cursor-text transition-all group">
          <svg viewBox="0 0 20 20" fill="currentColor" className="w-4 h-4 mr-2 opacity-60 group-hover:opacity-100 transition-opacity">
            <path fillRule="evenodd" d="M9 3.5a5.5 5.5 0 100 11 5.5 5.5 0 000-11zM2 9a7 7 0 1112.452 4.391l3.328 3.329a.75.75 0 11-1.06 1.06l-3.329-3.328A7 7 0 012 9z" clipRule="evenodd" />
          </svg>
          Search documentation...
          <kbd className="ml-auto px-1.5 py-0.5 rounded bg-white/5 border border-white/10 text-[10px] font-sans text-white/60">⌘K</kbd>
        </div>

        {/* Right: Actions Pill */}
        <div className="pointer-events-auto flex items-center h-12 px-1.5 gap-1.5 bg-[#1e1e28]/60 backdrop-blur-xl border border-white/10 rounded-2xl shadow-[0_8px_32px_rgba(0,0,0,0.3)]">
          <button className="btn btn-ghost px-4 h-9 flex items-center justify-center text-[12px] font-semibold border-transparent hover:bg-white/[0.05] rounded-xl text-white">Sign in</button>
          <button className="btn btn-primary px-4 h-9 flex items-center justify-center text-[12px] font-semibold rounded-xl text-black bg-[var(--color-accent)] hover:bg-[#8c6dff]">Start building</button>
        </div>
      </nav>

      {/* 340vh SCROLL WRAPPER — globe stays sticky while story (Sell → Fulfill → Get Paid) plays out */}
      <div id="globe-wrapper" className="h-[340vh] w-full relative">
        <div id="globe-sticky" className="sticky top-0 w-full h-screen">
          <Hero3D />
        </div>
      </div>

      {/* BENTO GRID FEATURES */}
      <BentoGrid />

      {/* TETRIS TRANSITION — falling blocks bridge between sections */}
      {/* <TetrisSection /> */}

      {/* FEATURE SHOWCASE COMPOSITE */}
      <FeatureShowcase />

      {/* ARCHITECTURE BENTO GRID */}
      <ArchitectureBento />

      {/* COMMAND PALETTE & SOCIAL PROOF */}
      <CommandPaletteSection />

      <CtaSection />

      <Footer />
    </div>
  );
}
