"use client"

import { useState } from "react"
import { Check, Copy, Terminal, FileCode, Braces, MoreVertical, ChevronDown, ChevronUp } from "lucide-react"
import { cn } from "@/lib/utils"

export interface CodeTab {
  label: string
  lang: string
  code: string
}

export interface DocsCodeBlockProps {
  code?: string
  language?: string
  className?: string
  filename?: string
  tabs?: CodeTab[]
  collapsible?: boolean
  maxLines?: number
}

// Lightweight syntax highlighting for key tokens
function highlight(code: string, lang: string) {
  const escaped = code
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#039;");

  if (lang === "json") {
    return escaped
      // JSON keys
      .replace(/(&quot;[\w_-]+&quot;)(?=\s*:)/g, '<span class="text-sky-300 font-medium">$1</span>')
      // Strings values
      .replace(/(:\s*)(&quot;.*?&quot;)/g, '$1<span class="text-emerald-300">$2</span>')
      // Numbers and booleans
      .replace(/(:\s*)(-?\d+(\.\d+)?|true|false|null)/g, '$1<span class="text-amber-300 font-semibold">$2</span>')
  }

  if (lang === "typescript" || lang === "javascript" || lang === "ts" || lang === "js") {
    return escaped
      // Keywords
      .replace(/\b(import|export|from|const|let|var|await|async|function|return|if|else|new|interface|type)\b/g, '<span class="text-purple-400 font-semibold">$1</span>')
      // Strings
      .replace(/(&quot;.*?&quot;|&#039;.*?&#039;|`.*?`)/g, '<span class="text-emerald-300">$1</span>')
      // Method calls
      .replace(/\.([a-zA-Z_]\w*)\(/g, '.<span class="text-blue-300">$1</span>(')
      // Comments
      .replace(/(\/\/.*$)/gm, '<span class="text-zinc-500 italic">$1</span>')
  }

  if (lang === "bash" || lang === "shell" || lang === "curl") {
    return escaped
      // Comments
      .replace(/(#.*$)/gm, '<span class="text-emerald-400/90 font-medium">$1</span>')
      // Flags
      .replace(/(-[a-zA-Z]|--[a-zA-Z_-]+)/g, '<span class="text-amber-300">$1</span>')
      // Headers & URLs
      .replace(/(https?:\/\/[^\s\\]+)/g, '<span class="text-sky-300 underline underline-offset-2">$1</span>')
      .replace(/(Authorization|x-tenant-id|Content-Type):/g, '<span class="text-purple-300 font-semibold">$1:</span>')
  }

  return escaped;
}

function getHeaderIcon(filename?: string, lang?: string) {
  if (filename === "Terminal" || lang === "bash" || lang === "shell") {
    return <Terminal className="h-3.5 w-3.5 mr-2 text-zinc-400" />
  }
  if (lang === "json" || filename?.endsWith(".json")) {
    return <Braces className="h-3.5 w-3.5 mr-2 text-sky-400" />
  }
  return <FileCode className="h-3.5 w-3.5 mr-2 text-blue-400" />
}

export function DocsCodeBlock({ 
  code, 
  language = "bash", 
  className, 
  filename, 
  tabs,
  collapsible = true,
  maxLines = 14
}: DocsCodeBlockProps) {
  const isTabbed = tabs && tabs.length > 0
  const [activeTabIdx, setActiveTabIdx] = useState(0)
  const [copied, setCopied] = useState(false)
  const [isExpanded, setIsExpanded] = useState(false)

  const activeLang = isTabbed ? tabs[activeTabIdx].lang : language
  const activeCode = isTabbed ? tabs[activeTabIdx].code : (code || "")
  const activeLabel = isTabbed ? tabs[activeTabIdx].label : (filename || language)

  const lineCount = activeCode.split("\n").length
  const shouldCollapse = collapsible && lineCount > maxLines

  const copyToClipboard = async () => {
    await navigator.clipboard.writeText(activeCode)
    setCopied(true)
    setTimeout(() => setCopied(false), 2000)
  }

  return (
    <div className={cn("relative my-6 overflow-hidden rounded-xl border border-zinc-800/80 bg-[#0d0f12] shadow-xl", className)}>
      
      {/* Top Header Bar */}
      <div className="flex items-center justify-between border-b border-zinc-800/70 bg-[#12151a] px-3 py-1.5 sm:px-4">
        
        {isTabbed ? (
          <div className="flex items-center gap-1 overflow-x-auto py-1 scrollbar-none">
            {tabs.map((tab, idx) => {
              const isActive = activeTabIdx === idx
              return (
                <button
                  key={tab.label + idx}
                  onClick={() => setActiveTabIdx(idx)}
                  className={cn(
                    "flex items-center shrink-0 px-3 py-1.5 text-xs font-medium rounded-md transition-all",
                    isActive
                      ? "bg-zinc-800 text-white shadow-sm border border-zinc-700/60"
                      : "text-zinc-400 hover:text-zinc-200 hover:bg-zinc-800/40"
                  )}
                >
                  {getHeaderIcon(tab.label, tab.lang)}
                  {tab.label}
                </button>
              )
            })}
          </div>
        ) : (
          <div className="flex items-center py-1">
            {getHeaderIcon(filename, language)}
            <span className="text-xs font-mono font-medium text-zinc-300">
              {filename || language}
            </span>
          </div>
        )}

        {/* Action Buttons on Right */}
        <div className="flex items-center gap-1.5 pl-2">
          <button
            onClick={copyToClipboard}
            className="flex items-center gap-1.5 px-2.5 py-1 text-xs font-medium text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800 rounded-md transition-colors border border-transparent hover:border-zinc-700"
            aria-label="Copy code to clipboard"
          >
            {copied ? (
              <>
                <Check className="h-3.5 w-3.5 text-emerald-400" />
                <span className="text-emerald-400 text-[11px] font-sans">Copied!</span>
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" />
                <span className="text-[11px] font-sans hidden sm:inline">Copy</span>
              </>
            )}
          </button>
          
          <div className="hidden sm:flex text-zinc-600 hover:text-zinc-400 p-1 cursor-pointer">
            <MoreVertical className="h-3.5 w-3.5" />
          </div>
        </div>
      </div>
      
      {/* Code Content Area */}
      <div className={cn(
        "relative overflow-x-auto bg-[#0d0f12] transition-all",
        shouldCollapse && !isExpanded ? "max-h-[300px] overflow-hidden" : "max-h-none"
      )}>
        <pre className="p-4 sm:p-5 text-[13px] leading-relaxed font-mono min-h-[60px] text-zinc-100 selection:bg-blue-500/30">
          <code
            dangerouslySetInnerHTML={{ __html: highlight(activeCode, activeLang) }}
          />
        </pre>

        {/* Bottom Fade Mask & Floating Expand Button when Collapsed */}
        {shouldCollapse && !isExpanded && (
          <div className="pointer-events-none absolute inset-x-0 bottom-0 flex h-24 items-end justify-center bg-gradient-to-t from-[#0d0f12] via-[#0d0f12]/90 to-transparent pb-3">
            <button
              type="button"
              onClick={() => setIsExpanded(true)}
              className="pointer-events-auto flex items-center gap-1.5 rounded-full border border-zinc-700 bg-zinc-800/90 px-4 py-1.5 text-xs font-medium text-zinc-200 shadow-lg backdrop-blur-sm hover:bg-zinc-700 hover:text-white transition-all"
            >
              <span>Show more</span>
              <ChevronDown className="h-3.5 w-3.5" />
            </button>
          </div>
        )}
      </div>

      {/* Show Less Button when Expanded */}
      {shouldCollapse && isExpanded && (
        <div className="flex justify-center border-t border-zinc-800/60 bg-[#101317] py-2">
          <button
            type="button"
            onClick={() => setIsExpanded(false)}
            className="flex items-center gap-1.5 rounded-full border border-zinc-700/80 bg-zinc-800/60 px-3.5 py-1 text-xs font-medium text-zinc-400 hover:bg-zinc-700 hover:text-zinc-200 transition-all"
          >
            <span>Show less</span>
            <ChevronUp className="h-3.5 w-3.5" />
          </button>
        </div>
      )}
    </div>
  )
}
