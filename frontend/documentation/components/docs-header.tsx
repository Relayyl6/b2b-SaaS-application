"use client"

import React, { useState, useRef, useEffect } from "react"
import Link from "next/link"
import { useTheme } from "next-themes"
import { 
  Moon, 
  Sun, 
  Github, 
  BookOpen, 
  Menu, 
  X, 
  ChevronDown, 
  Check, 
  CircleDot,
  Search
} from "lucide-react"
import { cn } from "@/lib/utils"
import { DocsSidebarNav } from "@/components/docs-sidebar-nav"

export function DocsHeader() {
  const { setTheme, theme } = useTheme()
  const [mounted, setMounted] = useState(false)
  const [mobileMenuOpen, setMobileMenuOpen] = useState(false)
  const [themeDropdownOpen, setThemeDropdownOpen] = useState(false)
  const themeRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    setMounted(true)
  }, [])

  // Close dropdown when clicking outside
  useEffect(() => {
    function handleClickOutside(event: MouseEvent) {
      if (themeRef.current && !themeRef.current.contains(event.target as Node)) {
        setThemeDropdownOpen(false)
      }
    }
    document.addEventListener("mousedown", handleClickOutside)
    return () => document.removeEventListener("mousedown", handleClickOutside)
  }, [])

  const openSearch = () => {
    window.dispatchEvent(new CustomEvent("open-caas-search"))
  }

  const currentThemeLabel = !mounted ? "Auto" : theme === "system" ? "Auto" : theme === "light" ? "Light" : "Dark"

  return (
    <>
      <header className="sticky top-0 z-40 w-full border-b border-border bg-background/90 backdrop-blur supports-[backdrop-filter]:bg-background/80">
        <div className="flex h-[60px] items-center px-4 md:px-6 max-w-[1600px] mx-auto justify-between gap-4">
          
          {/* Left Brand & Navigation */}
          <div className="flex items-center gap-3 md:gap-4 shrink-0">
            {/* Mobile Hamburger Menu Toggle */}
            <button
              type="button"
              onClick={() => setMobileMenuOpen(!mobileMenuOpen)}
              className="p-1.5 -ml-1 text-muted-foreground hover:text-foreground md:hidden rounded-lg border border-border bg-accent/40"
              aria-label="Toggle Navigation Menu"
            >
              {mobileMenuOpen ? <X className="h-5 w-5" /> : <Menu className="h-5 w-5" />}
            </button>

            {/* Expo Docs Inspired Logo */}
            <Link href="/" className="flex items-center gap-2 transition-opacity hover:opacity-85">
              <span className="font-extrabold text-lg tracking-tight text-foreground flex items-center gap-1.5">
                <span className="text-blue-500 font-mono text-xl">▲</span>
                <span>CaaS</span>
              </span>
            </Link>
            
            <Link href="/docs" className="flex items-center gap-1.5 px-2.5 py-1 rounded-md text-muted-foreground hover:text-foreground hover:bg-accent/40 transition-colors">
              <BookOpen className="h-4 w-4 text-blue-500" fill="currentColor" />
              <span className="font-semibold text-sm">Docs</span>
            </Link>
          </div>

          {/* Center Search Bar matching Expo Docs Screenshot 1 */}
          <div className="flex-1 max-w-md hidden sm:block">
            <button
              type="button"
              onClick={openSearch}
              className="flex w-full items-center justify-between rounded-xl border border-zinc-800 bg-[#12151a] px-3.5 py-1.5 text-xs text-zinc-400 hover:text-zinc-200 hover:border-zinc-700 transition-colors cursor-pointer group"
            >
              <div className="flex items-center gap-2">
                <Search className="h-3.5 w-3.5 text-zinc-400 group-hover:text-blue-400 transition-colors" />
                <span>Search or Ask AI</span>
              </div>
              <div className="flex items-center gap-1">
                <kbd className="inline-flex h-4 items-center justify-center rounded border border-zinc-700 bg-zinc-800 px-1 font-mono text-[9px] text-zinc-400">
                  ⌘
                </kbd>
                <kbd className="inline-flex h-4 items-center justify-center rounded border border-zinc-700 bg-zinc-800 px-1 font-mono text-[9px] text-zinc-400">
                  K
                </kbd>
              </div>
            </button>
          </div>

          {/* Right Header Navigation & Theme Toggle */}
          <div className="flex items-center space-x-2 sm:space-x-4 text-[13px] font-medium text-muted-foreground shrink-0">
            <nav className="hidden md:flex items-center space-x-4 lg:space-x-6">
              <Link href="/docs/architecture" className="hover:text-foreground transition-colors">Architecture</Link>
              <Link href="/docs/changelog" className="hover:text-foreground transition-colors">Changelog</Link>
              <Link 
                href="https://github.com/caas-platform" 
                target="_blank" 
                rel="noreferrer"
                className="flex items-center gap-1.5 hover:text-foreground transition-colors"
              >
                <Github className="h-4 w-4" />
                <span className="hidden lg:inline">Star us on GitHub</span>
              </Link>
            </nav>

            {/* Expo Docs Inspired Theme Dropdown matching Screenshot 5 */}
            <div className="relative" ref={themeRef}>
              <button 
                type="button"
                onClick={() => setThemeDropdownOpen(!themeDropdownOpen)}
                className="flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium text-muted-foreground hover:text-foreground rounded-lg border border-border bg-accent/30 hover:bg-accent/60 transition-colors"
                aria-label="Theme selector"
              >
                {currentThemeLabel === "Light" ? (
                  <Sun className="h-3.5 w-3.5 text-amber-400" />
                ) : currentThemeLabel === "Dark" ? (
                  <Moon className="h-3.5 w-3.5 text-purple-400" />
                ) : (
                  <CircleDot className="h-3.5 w-3.5 text-blue-400" />
                )}
                <span>{currentThemeLabel}</span>
                <ChevronDown className="h-3 w-3 text-muted-foreground" />
              </button>

              {themeDropdownOpen && (
                <div className="absolute right-0 mt-2 w-36 rounded-xl border border-zinc-800 bg-[#12151a] p-1.5 shadow-2xl z-50 animate-in fade-in zoom-in-95 duration-100">
                  <div className="px-2.5 py-1 text-[11px] font-semibold text-zinc-500 uppercase tracking-wider">
                    Theme
                  </div>
                  
                  {/* Auto option */}
                  <button
                    onClick={() => { setTheme("system"); setThemeDropdownOpen(false) }}
                    className={cn(
                      "flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs text-left transition-colors",
                      theme === "system" ? "bg-zinc-800 text-white font-medium" : "text-zinc-400 hover:bg-zinc-800/50 hover:text-zinc-200"
                    )}
                  >
                    <div className="flex items-center gap-2">
                      <CircleDot className="h-3.5 w-3.5 text-blue-400" />
                      <span>Auto</span>
                    </div>
                    {theme === "system" && <Check className="h-3.5 w-3.5 text-blue-400" />}
                  </button>

                  {/* Light option */}
                  <button
                    onClick={() => { setTheme("light"); setThemeDropdownOpen(false) }}
                    className={cn(
                      "flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs text-left transition-colors",
                      theme === "light" ? "bg-zinc-800 text-white font-medium" : "text-zinc-400 hover:bg-zinc-800/50 hover:text-zinc-200"
                    )}
                  >
                    <div className="flex items-center gap-2">
                      <Sun className="h-3.5 w-3.5 text-amber-400" />
                      <span>Light</span>
                    </div>
                    {theme === "light" && <Check className="h-3.5 w-3.5 text-amber-400" />}
                  </button>

                  {/* Dark option */}
                  <button
                    onClick={() => { setTheme("dark"); setThemeDropdownOpen(false) }}
                    className={cn(
                      "flex w-full items-center justify-between rounded-lg px-2.5 py-1.5 text-xs text-left transition-colors",
                      theme === "dark" ? "bg-zinc-800 text-white font-medium" : "text-zinc-400 hover:bg-zinc-800/50 hover:text-zinc-200"
                    )}
                  >
                    <div className="flex items-center gap-2">
                      <Moon className="h-3.5 w-3.5 text-purple-400" />
                      <span>Dark</span>
                    </div>
                    {theme === "dark" && <Check className="h-3.5 w-3.5 text-purple-400" />}
                  </button>
                </div>
              )}
            </div>
          </div>
        </div>
      </header>

      {/* Mobile Sidebar Slide-Over Drawer */}
      {mobileMenuOpen && (
        <div className="fixed inset-0 z-50 md:hidden">
          {/* Backdrop overlay */}
          <div 
            className="fixed inset-0 bg-black/60 backdrop-blur-sm transition-opacity"
            onClick={() => setMobileMenuOpen(false)}
          />

          {/* Drawer container */}
          <div className="fixed top-0 bottom-0 left-0 w-[300px] max-w-[85vw] bg-background border-r border-border p-4 overflow-y-auto shadow-2xl flex flex-col z-50">
            <div className="flex items-center justify-between pb-4 mb-4 border-b border-border">
              <div className="flex items-center gap-2">
                <span className="font-extrabold text-base tracking-tight text-foreground flex items-center gap-1.5">
                  <span className="text-blue-500 font-mono text-lg">▲</span>
                  <span>CaaS Docs</span>
                </span>
              </div>
              <button 
                onClick={() => setMobileMenuOpen(false)}
                className="p-1.5 rounded-lg text-muted-foreground hover:text-foreground hover:bg-accent"
                aria-label="Close menu"
              >
                <X className="h-5 w-5" />
              </button>
            </div>

            <div className="flex-1 overflow-y-auto -mx-2 px-2 pb-12">
              <DocsSidebarNav onNavigate={() => setMobileMenuOpen(false)} />
            </div>
          </div>
        </div>
      )}
    </>
  )
}
