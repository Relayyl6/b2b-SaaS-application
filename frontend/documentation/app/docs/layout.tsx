"use client"

import React, { useState } from "react"
import { DocsSidebarNav } from "@/components/docs-sidebar-nav"
import { DocsHeader } from "@/components/docs-header"
import { cn } from "@/lib/utils"

export default function DocsLayout({
  children,
}: {
  children: React.ReactNode
}) {
  const [isSidebarCollapsed, setIsSidebarCollapsed] = useState(false)

  return (
    <div className="flex flex-col min-h-screen bg-background text-foreground">
      <DocsHeader />
      <div className="flex flex-1 max-w-[1600px] w-full mx-auto">
        <aside 
          className={cn(
            "sticky top-[60px] z-30 hidden h-[calc(100vh-60px)] shrink-0 overflow-y-auto border-r border-border bg-background pt-5 pb-8 pr-2 transition-all duration-300 md:block",
            isSidebarCollapsed ? "w-0 p-0 border-r-0 overflow-hidden" : "w-[290px]"
          )}
        >
          <DocsSidebarNav 
            isCollapsed={isSidebarCollapsed}
            onToggleCollapse={() => setIsSidebarCollapsed(!isSidebarCollapsed)}
          />
        </aside>

        {/* Floating reopen button if sidebar is collapsed */}
        {isSidebarCollapsed && (
          <button
            type="button"
            onClick={() => setIsSidebarCollapsed(false)}
            title="Expand sidebar"
            className="hidden md:flex fixed left-3 bottom-6 z-40 h-8 w-8 items-center justify-center rounded-full border border-zinc-700 bg-zinc-900 text-zinc-300 shadow-xl hover:bg-zinc-800 hover:text-white transition-all"
          >
            <span className="text-xs font-mono">▶</span>
          </button>
        )}

        <main className="flex-1 w-full min-w-0">
          <div className="mx-auto w-full min-w-0">
            {children}
          </div>
        </main>
      </div>
    </div>
  )
}
