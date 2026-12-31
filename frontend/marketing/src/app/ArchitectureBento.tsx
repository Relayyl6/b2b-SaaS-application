"use client";

import React from 'react';
import OrdersBentoCard from './bento/OrdersBentoCard';
import PaymentsBentoCard from './bento/PaymentsBentoCard';
import PubSubBentoCard from './bento/PubSubBentoCard';

import MultiTenancyBentoCard from './bento/MultiTenancyBentoCard';
import AnalyticsBentoCard from './bento/AnalyticsBentoCard';
import DeliveryBentoCard from './bento/DeliveryBentoCard';
import NotificationsBentoCard from './bento/NotificationsBentoCard';
import AuthBentoCard from './bento/AuthBentoCard';

export default function ArchitectureBento() {
  return (
    <section className="py-24 px-4 lg:px-8 max-w-[1800px] mx-auto w-full relative z-10">
      <div className="text-center mb-20 flex flex-col items-center justify-center">
        <h2 className="text-[clamp(32px,4vw,64px)] font-bold tracking-tighter text-white mb-2">
          Symphony of Microservices.
        </h2>
        <p className="text-[18px] text-[#8c8c9a] max-w-[600px] text-center">
          An orchestrated architecture built for infinite scale. Explore the exact Rust, Kafka, and PostgreSQL mechanics powering the engine.
        </p>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-4 gap-6 auto-rows-[450px] md:auto-rows-auto md:grid-rows-[280px_200px_280px_200px]">
        {/* ROW 1 & 2 */}
        
        {/* Orders (C1, R1-R2) */}
        <div className="md:col-start-1 md:col-span-1 md:row-start-1 md:row-span-2 h-full z-10 relative min-w-0">
          <OrdersBentoCard />
        </div>
        
        {/* Auth L-Shape (C2-C3, R1-R2) - Cutout is Top-Left (C2, R1) */}
        <div className="md:col-start-2 md:col-span-2 md:row-start-1 md:row-span-2 h-full z-0 relative min-w-0">
          <AuthBentoCard />
        </div>

        {/* Payments (Square, placed in the Auth cutout at C2, R1) */}
        <div className="md:col-start-2 md:col-span-1 md:row-start-1 md:row-span-1 h-full z-10 relative min-w-0">
          <PaymentsBentoCard />
        </div>

        {/* Delivery (C4, R1-R2) */}
        <div className="md:col-start-4 md:col-span-1 md:row-start-1 md:row-span-2 h-full z-10 relative min-w-0">
          <DeliveryBentoCard />
        </div>

        {/* ROW 3 & 4 */}

        {/* PubSub (C1-C2, R3) */}
        <div className="md:col-start-1 md:col-span-2 md:row-start-3 md:row-span-1 h-full z-10 relative min-w-0">
          <PubSubBentoCard />
        </div>

        {/* Notifications L-Shape (C3-C4, R3-R4) - Cutout is Top-Right (C4, R3) */}
        <div className="md:col-start-3 md:col-span-2 md:row-start-3 md:row-span-2 h-full z-0 relative min-w-0">
          <NotificationsBentoCard />
        </div>

        {/* Analytics (Square, placed in the Notif cutout at C4, R3) */}
        <div className="md:col-start-4 md:col-span-1 md:row-start-3 md:row-span-1 h-full z-10 relative min-w-0">
          <AnalyticsBentoCard />
        </div>

        {/* MultiTenancy (C1-C2, R4) */}
        <div className="md:col-start-1 md:col-span-2 md:row-start-4 md:row-span-1 h-full z-10 relative min-w-0">
          <MultiTenancyBentoCard />
        </div>
      </div>
    </section>
  );
}
