"use client"

import React, { useState } from "react"
import { ChevronRight } from "lucide-react"
import { cn } from "@/lib/utils"

export interface AccordionItem {
  id?: string
  title: string
  content?: React.ReactNode
  badge?: string
}

export interface DocsAccordionProps {
  title?: string
  children?: React.ReactNode
  defaultOpen?: boolean
  className?: string
  items?: AccordionItem[]
}

/**
 * DocsAccordion component matching Expo Docs disclosure/collapsible styling (Screenshot 4).
 * Supports single standalone collapsible or multi-item accordion list.
 */
export function DocsAccordion({
  title,
  children,
  defaultOpen = false,
  className,
  items,
}: DocsAccordionProps) {
  // If multiple items are provided, render as a group
  if (items && items.length > 0) {
    return (
      <div className={cn("space-y-2.5 my-4", className)}>
        {items.map((item, idx) => (
          <AccordionRow
            key={item.id || idx}
            title={item.title}
            badge={item.badge}
            defaultOpen={defaultOpen}
          >
            {item.content}
          </AccordionRow>
        ))}
      </div>
    )
  }

  // Standalone collapsible item
  return (
    <div className={cn("my-3", className)}>
      <AccordionRow title={title || ""} defaultOpen={defaultOpen}>
        {children}
      </AccordionRow>
    </div>
  )
}

function AccordionRow({
  title,
  badge,
  defaultOpen = false,
  children,
}: {
  title: string
  badge?: string
  defaultOpen?: boolean
  children?: React.ReactNode
}) {
  const [isOpen, setIsOpen] = useState(defaultOpen)

  return (
    <div className="rounded-xl border border-zinc-800 bg-[#12151a]/60 hover:border-zinc-700/80 transition-colors overflow-hidden">
      <button
        type="button"
        onClick={() => setIsOpen(!isOpen)}
        className="flex w-full items-center justify-between px-4 py-3 text-left text-sm font-medium text-foreground hover:bg-accent/30 transition-colors select-none"
      >
        <div className="flex items-center gap-2.5">
          <ChevronRight
            className={cn(
              "h-4 w-4 text-zinc-400 transition-transform duration-200 shrink-0",
              isOpen && "rotate-90 text-blue-400"
            )}
          />
          <span className="font-semibold text-zinc-200">{title}</span>
        </div>
        {badge && (
          <span className="text-[11px] font-mono px-2 py-0.5 rounded-full bg-zinc-800 border border-zinc-700 text-zinc-300">
            {badge}
          </span>
        )}
      </button>

      {isOpen && (
        <div className="border-t border-zinc-800/80 px-5 py-4 text-sm text-zinc-300 leading-relaxed bg-[#101317]/50 animate-in fade-in-50 duration-150">
          {children}
        </div>
      )}
    </div>
  )
}
