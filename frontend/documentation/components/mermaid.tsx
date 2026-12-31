"use client"

import React, { useEffect, useRef, useState } from "react"
import mermaid from "mermaid"
import { useTheme } from "next-themes"
import { cn } from "@/lib/utils"

export interface MermaidProps {
  chart: string
  caption?: string
  className?: string
}

export function Mermaid({ chart, caption, className }: MermaidProps) {
  const containerRef = useRef<HTMLDivElement>(null)
  const [svg, setSvg] = useState<string>("")
  const { resolvedTheme } = useTheme()

  useEffect(() => {
    mermaid.initialize({
      startOnLoad: false,
      theme: resolvedTheme === "dark" ? "dark" : "default",
      fontFamily: "Inter, sans-serif",
      themeVariables: {
        darkMode: resolvedTheme === "dark",
        background: resolvedTheme === "dark" ? "#12151a" : "#ffffff",
        primaryColor: "#3b82f6",
        primaryTextColor: resolvedTheme === "dark" ? "#e4e4e7" : "#18181b",
        primaryBorderColor: "#27272a",
        lineColor: resolvedTheme === "dark" ? "#71717a" : "#a1a1aa",
        secondaryColor: "#1e1e24",
        tertiaryColor: "#18181b",
      },
    })

    let isMounted = true

    const renderChart = async () => {
      try {
        if (containerRef.current) {
          const id = `mermaid-svg-\${Math.random().toString(36).substring(2, 9)}`
          const { svg } = await mermaid.render(id, chart)
          if (isMounted) {
            setSvg(svg)
          }
        }
      } catch (error) {
        console.error("Mermaid parsing failed", error)
        if (isMounted) {
          setSvg("<div class='text-red-400 text-xs font-mono p-4'>Mermaid diagram failed to render.</div>")
        }
      }
    }

    renderChart()

    return () => {
      isMounted = false
    }
  }, [chart, resolvedTheme])

  return (
    <div className={cn("my-6 overflow-hidden rounded-2xl border border-zinc-800 bg-[#12151a] shadow-xl", className)}>
      {/* Diagram Canvas */}
      <div
        className="flex justify-center p-6 sm:p-8 overflow-x-auto min-h-[160px] items-center text-zinc-100"
        ref={containerRef}
        dangerouslySetInnerHTML={{ __html: svg }}
      />

      {/* Explanatory Caption matching Expo Docs Screenshot 6 */}
      {caption && (
        <div className="border-t border-zinc-800/80 bg-[#0d0f12] px-6 py-3.5 text-xs text-zinc-400 italic leading-relaxed">
          {caption}
        </div>
      )}
    </div>
  )
}
