# AI Design Brief

```
DESIGN SYSTEM SETUP
Run this once from the project root, before any UI work begins:

    npx getdesign@latest add apple

This fetches DESIGN.md — a structured spec of Apple's actual design tokens: 
color roles, type scale, spacing/grid system, component patterns in prose, 
motion durations/easings, and responsive collapse rules. Treat it as the 
source of truth for whitespace and typographic restraint on the marketing 
site specifically. It is a style anchor, not an official Apple system.

Layer the commerce-admin-specific patterns from Section 7 of this brief 
(financial tabular data, status banners, bulk-action tables, contextual 
save bars) on top of it for the actual product UI — that surface should 
read like Stripe/Shopify-admin, not like apple.com.
```

`getdesign` is a real, current package (the `getdesign.md` / `awesome-design-md` ecosystem — DESIGN.md files for Stripe, Notion, Vercel, Apple, Linear and 60+ others). It's legitimate. Same runtime-`npx` hygiene note as before: know what you're running, keep it scoped to the project directory.

**One addition worth making given the product is now commerce, not infra:** consider also running `npx getdesign@latest add stripe` alongside the Apple one. Stripe's own DESIGN.md (confirmed to exist in the same catalog) would give your AI assistant a second, more directly relevant anchor — Stripe's actual documented restraint rules around financial typography (tabular figures, Söhne for product UI) are closer to what a commerce dashboard needs than Apple's consumer-hardware register. Use Apple for the marketing site's cinematic restraint, Stripe for the product's financial-data discipline.
