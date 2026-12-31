"use client";

import React, { useState } from 'react';
import gsap from 'gsap';
import { useGSAP } from '@gsap/react';
import CatalogShowcaseMockup from './showcase/CatalogShowcaseMockup';
import CheckoutShowcaseMockup from './showcase/CheckoutShowcaseMockup';
import InventoryShowcaseMockup from './showcase/InventoryShowcaseMockup';
import AnalyticsShowcaseMockup from './showcase/AnalyticsShowcaseMockup';

const TABS = [
  { id: 'catalog', label: 'Catalog' },
  { id: 'checkout', label: 'Checkout' },
  { id: 'inventory', label: 'Inventory' },
  { id: 'analytics', label: 'Analytics' }
];

export default function FeatureShowcase() {
  const [activeTab, setActiveTab] = useState('catalog');

  // Autoplay functionality
  React.useEffect(() => {
    const interval = setInterval(() => {
      setActiveTab(current => {
        const currentIndex = TABS.findIndex(t => t.id === current);
        const nextIndex = (currentIndex + 1) % TABS.length;
        return TABS[nextIndex].id;
      });
    }, 4500); // Transition every 4.5 seconds

    return () => clearInterval(interval);
  }, [activeTab]);

  // GSAP animation for tab switching
  useGSAP(() => {
    gsap.fromTo('.tab-content-element', 
      { opacity: 0, y: 10 },
      { opacity: 1, y: 0, duration: 0.4, stagger: 0.05, ease: 'power2.out', clearProps: 'all' }
    );
  }, [activeTab]);

  return (
    <section className="py-32 px-6 max-w-[1200px] mx-auto w-full relative z-10">
      
      {/* Header Section */}
      <div className="flex flex-col items-center text-center mb-16">
        <h2 className="text-[clamp(40px,5vw,64px)] font-bold tracking-tighter text-white mb-10 leading-[1.1]">
          Building blocks for<br />composable commerce
        </h2>

        {/* Segmented Control / Tabs */}
        <div className="inline-flex items-center p-1.5 bg-white/5 border border-white/10 rounded-full mb-10 backdrop-blur-md relative">
          <style dangerouslySetInnerHTML={{__html: `
            @keyframes tab-progress {
              0% { width: 0%; }
              100% { width: 100%; }
            }
          `}} />
          {TABS.map((tab) => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              className={`relative overflow-hidden px-6 py-2.5 rounded-full text-[14px] font-medium transition-all duration-300 ${
                activeTab === tab.id 
                  ? 'bg-white text-black shadow-[0_4px_12px_rgba(255,255,255,0.2)]' 
                  : 'text-[#8c8c9a] hover:text-white'
              }`}
            >
              {/* Playback Progress Indicator */}
              {activeTab === tab.id && (
                <div 
                  className="absolute top-0 left-0 h-full bg-black/[0.08]" 
                  style={{ animation: 'tab-progress 4.5s linear forwards' }}
                />
              )}
              <span className="relative z-10">{tab.label}</span>
            </button>
          ))}
        </div>

        <p className="text-[18px] text-[#8c8c9a] max-w-2xl mx-auto leading-relaxed">
          Effortlessly distribute products to global markets, handle high-velocity checkouts, and sync inventory across every physical and digital channel.
        </p>
      </div>

      {/* Massive Composite Mockup Container */}
      <div className="relative w-full h-[600px] bg-[#0c0c11] border border-white/10 rounded-[2rem] overflow-hidden shadow-2xl flex flex-col group">
        
        {/* Subtle background glow */}
        <div className="absolute top-0 left-1/2 -translate-x-1/2 w-[80%] h-[500px] bg-[radial-gradient(ellipse_at_top,_rgba(255,255,255,0.15)_0%,_transparent_70%)] opacity-50 pointer-events-none transition-colors duration-500"></div>

        {/* Mock Top Bar (OS/Browser Chrome) */}
        <div className="w-full h-12 border-b border-white/5 bg-white/[0.02] flex items-center justify-between px-6 z-20">
          <div className="flex items-center gap-6">
            <div className="flex items-center justify-center w-6 h-6 rounded bg-[#121218] border border-white/10">
              <div className="w-2.5 h-2.5 rounded-sm bg-gradient-to-br from-[#ffffff] to-[#a1a1aa]"></div>
            </div>
            <div className="flex items-center gap-4 text-[12px] text-[#8c8c9a] font-medium hidden sm:flex">
              <span className="hover:text-white cursor-pointer transition-colors">File</span>
              <span className="hover:text-white cursor-pointer transition-colors">Edit</span>
              <span className="hover:text-white cursor-pointer transition-colors">Selection</span>
              <span className="hover:text-white cursor-pointer transition-colors">View</span>
              <span className="hover:text-white cursor-pointer transition-colors">Go</span>
              <span className="hover:text-white cursor-pointer transition-colors">Run</span>
            </div>
          </div>
          <div className="flex items-center gap-4 text-[#8c8c9a]">
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M13 10V3L4 14h7v7l9-11h-7z" /></svg>
            <svg className="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor"><path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M8.111 16.404a5.5 5.5 0 017.778 0M12 20h.01m-7.08-7.071c3.904-3.905 10.236-3.905 14.141 0M1.394 9.393c5.857-5.857 15.355-5.857 21.213 0" /></svg>
            <span className="text-[11px] font-mono">9:41 AM</span>
          </div>
        </div>

        {/* Dynamic Main Content Area based on Tab */}
        <div className="flex-1 relative w-full pt-16 px-12 overflow-hidden">
          {activeTab === 'catalog' && <CatalogShowcaseMockup />}
          {activeTab === 'checkout' && <CheckoutShowcaseMockup />}
          {activeTab === 'inventory' && <InventoryShowcaseMockup />}
          {activeTab === 'analytics' && <AnalyticsShowcaseMockup />}
        </div>
      </div>
    </section>
  );
}
