# Commerce-as-a-Service Platform — Full Design & Architecture Brief

## 0. What changed from the first draft

Confirmed: this is **Commerce-as-a-Service** — a platform that lets merchants/developers provision and run storefronts, catalog, orders, payments, and fulfillment as a service, not a container-hosting platform. Eraser and Railway were referenced purely for their **UI craft** (dark-mode density, canvas visualization, command palette, observability patterns), not because the product itself is infrastructure. That distinction changes almost everything below: the entities, the flagship screens, the metrics that matter, and which additional reference products actually apply. I've also pulled in two references you didn't paste but that are now clearly more relevant to the actual product — **Stripe** (financial-data trust patterns) and **Shopify Polaris** (the actual commerce-admin design system merchants already know) — since you said it's fine to tap UI from products you didn't send.

---

## 1. AI Design Brief (put this at the top of your repo's `CLAUDE.md` / `AGENTS.md`)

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

---

## 2. UI Patterns Worth Stealing from Eraser & Railway (craft only, not product)

Everything from the original appraisal about *how* these sites are built still transfers — none of it depended on them being infra tools.

**From Eraser.io:**
- Code-left/result-right side-by-side demo panel (their "Diagram as Code" section) — directly reusable as an "API request in, order object out" demo, which is arguably an even more natural fit for a commerce API platform than it was for diagramming.
- Floating trust/feature badge chips scattered around the hero, hinting at capability before the user scrolls.
- Left-rail scroll-progress dots as lightweight wayfinding on a long single-page site.
- Mixed testimonial format — text quotes plus embedded video — capped at a reasonable number rather than the ~10 Eraser shows (repetition fatigue was the one real weakness there).

**From Railway.app:**
- **"Let the real product be the hero visual"** — this is the single most important transferable idea, independent of product category. Your hero should show an actual (or actual-looking) merchant dashboard mid-use — a live order coming in, a revenue chart ticking up — not an illustration of "commerce" in the abstract.
- Two-CTA hero weighting (one solid primary, one outlined secondary).
- Showing UI **mid-task** rather than at rest (a modal open, a chart being configured) to signal the product is real and used.
- The "Alternative to" competitor-naming section — for commerce infra this maps directly to naming Shopify, BigCommerce, Commerce Layer, Medusa by logo, which is exactly the kind of confident, SEO-savvy move worth keeping.
- Compliance badges in the footer — for a commerce platform this matters *more* than it did for container hosting, since PCI-DSS, SOC 2, and data-residency questions come up immediately once real payment data is involved.
- The one gap flagged before still applies: don't let the command palette go unsold on the marketing site the way Railway's did — if it's a flagship feature, show it in motion.

---

## 3. Additional References Worth Tapping (not pasted, but now clearly relevant)

### 3.1 Stripe — the financial-trust reference

Current research on fintech/SaaS dashboard design (2026) consistently names Stripe as the category benchmark for exactly the kind of data your product now actually contains: money.

**What to study and steal:**
- **Single-metric focus** — Stripe's dashboard leads with one clear "is everything okay?" number (net balance/volume) in the largest type on the page, before anything else competes for attention. Your merchant dashboard home should do the same with today's/this-period's revenue.
- **Tabular-class data tables tuned for reconciliation** — sticky columns, async filters, exportable views. Order/transaction tables are the commerce equivalent of Stripe's payment tables, and should be built with the same rigor: sortable, filterable, exportable, and fast at real volume.
- **Numerals in tabular figures, consistent precision** — every price/amount column aligns visually because the numeral widths are fixed-width, not proportional. Small detail, disproportionately large trust impact on anything showing money.
- **Explicit pending/in-flight states everywhere** — payments, refunds, payouts, and order fulfillment all have a real "in progress, not yet final" state that must be visually distinct from both "succeeded" and "failed," never collapsed into a binary.
- **The empty- and error-state catalog is unusually thorough** — every flow assumes something can fail (a payment declines, a webhook doesn't fire, an import has bad rows). Design the failure and empty states for every commerce screen as a first-class deliverable, not an afterthought bolted on late.
- **Irreversible-action confirmation patterns done well** — issuing a refund, voiding an order, deleting a product with live orders attached — these need the same deliberate friction Stripe applies to moving money, even though your action is "manage a store," not literally "move money" (much of it still touches money indirectly).
- **Typography discipline**: a clean sans for product UI, a distinct serif reserved for long-form content/docs — worth adapting as your own two-typeface rule (see Section 6).

### 3.2 Shopify Polaris — the merchant-admin reference

This is the design system built specifically for what your product's admin actually needs to do, and it's worth studying component-by-component rather than just aesthetically, because merchants already have muscle memory from it.

**What to study and steal:**
- **IndexTable / ResourceList** — Polaris's bulk-action data grid pattern (select rows, apply an action to all of them, see async progress) is the exact right shape for your Orders, Products, and Customers screens. Don't reinvent this; it's a genuinely solved problem in commerce-admin UI.
- **FormLayout** — field grouping and inline validation for long forms (product creation, store settings) that stays legible instead of becoming an overwhelming wall of inputs.
- **Banner** — the reference pattern for inline status messaging (a page-level "your payout is delayed" or "this integration needs reauthorization" banner, dismissible, color-coded by severity) — more appropriate for many commerce alerts than a toast that disappears before a merchant notices it.
- **Contextual save bar** — a sticky bar that appears only when there are unsaved changes, pinned to the top of the content area, with Save/Discard actions — prevents the classic "did my changes actually save?" anxiety in settings-heavy screens.
- **"Primary content centered, actions top-right"** — a consistent, predictable page skeleton across every admin screen, which is exactly the kind of "boring in the best possible way" repetition that makes a dense admin tool usable at speed.
- **Known weak spots to actively avoid inheriting**: Polaris itself is documented as weak for real-time/heavy-charting dashboards (its own ecosystem recommends pairing it with Recharts/D3 for that) — don't lean on a Polaris-style component for your revenue/analytics charts; use a proper charting library there (Section 9) even if the surrounding chrome follows Polaris conventions. It's also documented as assuming single-user merchants with a simple permission model — if your platform needs multi-role team permissions (owner/staff/support), that needs custom design rather than an out-of-the-box Polaris pattern.

### 3.3 Supabase — the developer-facing data & API reference

Your platform is Commerce-as-a-Service, which means underneath the merchant-facing screens there's a data/API layer developers integrate against directly — that's Supabase's entire reason for being, and it's a stronger match here than it ever was for a container platform.

**What to study and steal:**
- **Auto-generated, always-current API docs, per resource, with a language-tab switcher.** Supabase generates documentation directly in the dashboard that updates the moment the underlying schema changes, and lets you flip between JS-client and cURL syntax for the same call. This is the concrete, already-proven version of the "docs drawer" idea in Section 7.5 — build it exactly this way: pick a resource (Products, Orders, Customers), see the live endpoint, request shape, and response shape, switchable between at least JS/Node and cURL, regenerated automatically whenever a merchant adds a custom field.
- **The spreadsheet-like Table Editor.** Supabase lets you browse and edit rows in a genuine grid — inline cell editing, add/remove columns, filter — without writing SQL, while still exposing a SQL editor underneath for anyone who wants it. Your Products/Orders/Customers tables (Section 7.3–7.7) should offer this same duality: fast inline edits for the common case, with an "advanced query" escape hatch for power users (e.g. a saved-filter/query builder for "show me all orders over $200 from returning customers") rather than forcing everyone through a query language just to filter a list.
- **Row-Level-Security-style scoped access, made visible in the UI, not just enforced silently in the backend.** Supabase surfaces exactly which policies gate each table's access. For a commerce API, the equivalent is showing, per API key, exactly which resources and actions it's scoped to (read-only on Products, write on Orders, no access to Customers) directly in the key's settings panel — not just a vague "permissions" checkbox list, but something that reads like a policy statement a developer can audit at a glance.
- **Database branching (isolated schema testing).** Supabase's newer branching feature lets developers test schema changes in an isolated copy before touching production. The direct commerce equivalent — and this is a genuinely valuable feature to add, not just borrow the aesthetic of — is a **sandbox/test-mode environment per store** (see the new Section 6.1 below), so a developer integrating your API can create test products and place test orders without any risk of them appearing in the merchant's real storefront or accounting.
- **Batched/queued edits as a single transaction.** Supabase's recent bulk-edit-as-one-transaction feature is directly relevant to commerce bulk operations — bulk price updates, bulk inventory adjustments — where a partial failure halfway through 500 rows is a genuinely dangerous state to leave a merchant's catalog in. Any bulk action in your Products/Orders tables should be atomic (all-or-nothing) with a clear pre-commit preview, not a fire-and-forget loop that can leave things half-updated.

### 3.4 Firebase — the approachable, first-run reference

Everything above (Stripe, Polaris, Supabase) is correctly restrained and dense — the right register for a merchant on day 30, triaging orders at speed. None of them are good models for a merchant's **first five minutes**, which is where Firebase is actually the stronger reference.

**What to study and steal:**
- **Colorful, distinct per-service icon cards on the project overview**, in deliberate contrast to Stripe's monochrome restraint. Firebase's console greets you with a grid of services (Firestore, Auth, Storage, Functions, Hosting), each with its own bold color and icon, which makes an otherwise intimidating backend platform feel approachable and easy to get oriented in. For your Home screen's **first-run state specifically** (a brand-new store with zero data), consider a warmer, more colorful, more encouraging visual register than the day-30 dashboard — a setup checklist with friendly icons rather than an empty KPI strip showing four zeroes, which is a genuinely bad first impression (see Section 7.0 below).
- **Guided setup checklists.** Firebase (and Supabase, similarly) walks a brand-new project through a short checklist of first actions — connect a data source, enable a service, add a user — with visible progress and a clear "what's next." This is a well-proven onboarding pattern worth adopting directly rather than dropping a first-time merchant into a fully-loaded, empty dashboard and expecting them to figure out what to do first.
- **Quota/usage bars surfaced proactively**, not buried in settings — Firebase shows you how close you are to a plan limit right on the overview. For a commerce platform this maps to transaction volume, storage, or API call limits against the merchant's current plan — showing this proactively avoids the unpleasant surprise of hitting a limit mid-month with no warning.
- **Worth noting as forward-looking validation, not something to build now:** Firebase's brand-new (I/O 2026) Application Design Center introduces a unified visual canvas for architecting backend services across products, backed by Terraform underneath so the visual graph always has a corresponding infrastructure-as-code definition. This is independent validation — from a completely different product category than Railway — that the "visual node canvas over a real, exportable configuration" pattern proposed for your Integrations screen (Section 7.5) is a direction the wider industry is actively moving toward, not a stretch import from an infra tool that doesn't apply here.

### 3.5 How these six references divide the work

| Reference | What it informs |
|---|---|
| Eraser | Marketing site scroll rhythm, feature-demo panel format |
| Railway | Marketing site hero philosophy ("real product as hero"), command palette ambition |
| Stripe | Financial data trust — tables, tabular figures, pending states, confirmation friction, test/live mode |
| Shopify Polaris | Merchant-admin screen skeletons — orders/products/customers, forms, banners, save bar |
| Supabase | Developer-facing data layer — live auto-generated API docs, table editor, scoped API key permissions, sandbox/branching |
| Firebase | First-run onboarding — colorful setup checklist, quota visibility, canvas-over-config validation |

---

## 4. Two-Track Architecture

| | Marketing / Landing (public) | Product UI (authenticated merchant/dev admin) |
|---|---|---|
| Audience | Merchants evaluating platforms, dev teams building storefronts | Merchants running their business day-to-day, developers integrating the API |
| Tone | Confident, story-driven, occasionally cinematic | Dense but calm — Stripe/Polaris register, not Railway's raw infra-density |
| Reference | Apple DESIGN.md + Eraser/Railway structure | Stripe (financial trust) + Polaris (commerce workflows) + Railway (command palette, canvas-as-metaphor) |
| Motion | GSAP scroll reveals, 3D hero (Section 5) | Minimal, functional — loading states and hover feedback only |
| Color | Freer per marketing section | Reserved almost entirely for order/payment status (Section 6) |
| Primary goal | Get to "Start selling" / "Talk to sales" | Get the merchant's actual business task done fast — ship an order, resolve a payment issue, update a listing |

---

## 5. Marketing / Landing Page — Structure

1. **Nav** — Logo, Platform / Docs / Pricing / Customers, Sign in, primary CTA ("Start selling" / "Get a demo" — split by self-serve vs. enterprise motion if both exist).
2. **Hero** — one confident line (commerce-appropriate register: think "Sell anywhere, ship everywhere, get paid instantly" rather than infra language like "ship software"), subhead, two CTAs, and either a live-feeling dashboard screenshot or 3D Concept 1/2 from Section 5.
3. **Social proof strip** — merchant logos, dense single row, immediately below hero.
4. **Pillar 1: Sell** — storefront/catalog creation flow demo (Polaris-informed form UX as the actual screenshot).
5. **Pillar 2: Fulfill** — order management table (Stripe-informed table craft) shown mid-task — bulk-fulfilling a batch of orders, a shipment status updating live.
6. **Pillar 3: Get paid** — payments/payouts dashboard, explicit pending-vs-settled states visible, tying directly into the Stripe reference.
7. **Integrations/API callout** — the "generate the exact API call for this store" DX win (see Section 7.5) — genuinely differentiating for a headless-commerce-leaning platform and worth its own section rather than a bullet.
8. **Command palette callout** — same principle as before: show it in motion (Cmd+K → "refund order #4021" → done), don't just claim it exists.
9. **Testimonials** — mixed text + video, capped at 6–8.
10. **"Alternative to" strip** — Shopify, BigCommerce, Commerce Layer, Medusa named by logo.
11. **Pricing teaser** — commerce platforms are typically priced on GMV/transaction volume or tiered plans; whichever model, make it reachable from the nav and teased here, not hidden.
12. **Final CTA band** + **Footer** — Product/Compare/Resources/Company/Legal, plus compliance badges (PCI-DSS, SOC 2, GDPR-readiness) which matter *more* here than they did for the infra framing, since real payment/customer data is involved from day one.

---

## 6. Design System / Token Spec

**Color roles / light-vs-dark decision — now resolved, with evidence.** The first draft left this open. Two pieces of new input push in different directions, worth naming explicitly rather than silently picking one: your collaborating AI's own brief describes the admin ("Control Plane") as light-mode, "similar to Linear or Retool" — but current (2026) research on exactly those reference products shows the opposite trend: **Linear, Supabase, and Vercel all now ship dark-first for their power-user surfaces**, on the stated logic that tools people use eight hours a day cause less eye strain in dark mode, and this platform's target audience (B2B enterprise/multi-brand operators managing schemas, warehouses, and suppliers all day) is exactly that kind of power user, not an occasional light-touch visitor. **Recommendation: dark-first for the admin/Control Plane, matching Linear/Supabase/Vercel rather than the lighter Shopify-merchant register suggested in the pasted brief** — light mode available as a toggle, not the default. This is a genuine judgment call informed by evidence on both sides, not a settled fact, so flag it to the client as a decision rather than presenting it as obvious.

- `bg-canvas` / `bg-surface` / `bg-surface-raised` — tiered depth system, dark values as the default per the above.
- `text-primary` / `text-secondary` / `text-muted`.
- `accent-primary` — one confident brand accent for primary actions; the pasted brief's "neon blue/purple/cyber-green glow" register belongs on the **marketing site only** (Section 5) — importing that same saturation into the admin would fight directly against the "quiet chrome, high density" principle below.
- **Commerce status colors**: `status-paid` / `status-pending` / `status-refunded` / `status-failed` / `status-fulfilled` / `status-cancelled`. Per current dense-dashboard guidance, keep these **semantic and subdued** (moderate lightness, low saturation) rather than fully saturated — a screen someone stares at for eight hours needs status color that reads instantly without being visually loud all day.

**Density spec (new — concrete numbers, not just principle):** current 2026 guidance for exactly this category of product (dense, keyboard-first, operator tooling) gives numbers worth adopting directly rather than reinventing: a tight **4/8px spacing grid**, table cells around `12px` padding-vertical/`12px` padding-horizontal equivalent (`px-3 py-2` in Tailwind terms), toolbar gaps around `8px` (`gap-2`). Body text **13–14px by default, 12px acceptable inside the densest tables**. Every numeric column — prices, quantities, timestamps, durations — gets **tabular (fixed-width) numerals**, and every identifier (order ID, SKU, API key, commit-style hash) gets monospace with a slashed zero, so `0` and `O` are never ambiguous in a warehouse SKU at 1am.

**Typography** — a clean sans (Inter/Geist) for all UI chrome and labels; **monospace reserved for API keys, webhook secrets, order/transaction IDs, SKUs, and raw API responses**; **tabular figures specifically for currency and quantity**, per both the Stripe reference and the density spec above — these are two distinct rules and both should be enforced everywhere, not just on a few showcase screens.

**Motion (product UI)** — deliberately minimal, per the current guidance for this exact product category: hover/press feedback and inline confirmation only, no scroll-triggered reveals inside table/data areas at all. Decorative motion stays entirely on the marketing site (Section 5, Section 12).

**AI surfaces, if/when this product has them (new — worth deciding now, not retrofitting later):** the current leading edge of dashboard design (per the same 2026 research, citing Attio and Hex specifically) treats AI as a first-class part of the actual interface — inline generated summaries, suggested actions, generated queries surfaced directly in context — rather than a floating chat widget bolted onto an unrelated UI. If this platform ever surfaces AI (e.g. "suggest a JSONB schema field based on this product category," or "summarize why this order's saga stalled"), design it as inline, contextual output on the relevant screen from day one, not a chatbot icon in the corner.

**Core interaction patterns (revised for commerce):**
- **Status banners** (Polaris reference) for page-level alerts — payout delayed, integration needs reauth, inventory sync failed — dismissible, severity-colored, not toasts that vanish unnoticed.
- **Skeleton loaders** for every async metric/table/chart.
- **Copy-to-clipboard** next to every API key, webhook secret, order ID, tracking number, SKU.
- **Command palette (Cmd/Ctrl+K)** — fuzzy search across orders, products, customers, suppliers, warehouses, schema fields, and actions ("refund order," "resync inventory," "add schema field").
- **Contextual save bar** (Polaris reference) on every settings/edit screen with unsaved changes.
- **Bulk-action data tables**, following the current (2026) "keyboard-first, dense-but-calm" benchmark set by Linear specifically — instant inline edits, navigation that rarely needs a mouse, a strong bulk-actions bar and filter-chip row (GitHub Issues' pattern for making the active filter obvious) — on every list screen: Orders, Products, Customers, Suppliers, Warehouses.

### 6.1 Test Mode / Live Mode (borrowed directly from Stripe, and non-negotiable for this product)

This is arguably Stripe's single most important UI pattern, and it wasn't covered in the first draft because it has no equivalent in container hosting. It has to exist here: a global toggle, always visible, switching the **entire product** — every screen, every table, every number — between sandbox/test data and real/live data.

- **Placement:** top bar, always visible, never buried in settings. Stripe's own placement (top-left, next to the org switcher) is the right precedent — this needs to be seen constantly, not discovered once.
- **Persistent visual tell:** when in test mode, the whole product should carry an unmistakable ambient signal — a colored top bar/stripe, a watermark tint on the canvas background, anything that makes it structurally impossible to glance at a screenshot and not know which mode it's in. The failure case this prevents — a merchant mistaking test orders for real ones, or a developer accidentally hitting a live payment endpoint while testing — is serious enough to justify a slightly loud visual treatment here, in deliberate contrast to the restraint used everywhere else.
- **Data isolation, not just a visual filter:** test-mode orders, customers, and payments must be genuinely separate records (not real records with a `test: true` flag hidden in a table column), so there's no path by which test data leaks into real analytics, real payout calculations, or a real customer's inbox. This is the direct commerce equivalent of Supabase's database branching (Section 3.3) — an isolated environment for trying things safely.
- **API keys are mode-scoped**, exactly as Stripe does it — a test secret key simply cannot authenticate against live-mode endpoints, and the key's own prefix should make its mode legible at a glance (Stripe's `sk_test_...` vs `sk_live_...` pattern is worth replicating structurally).

### 6.2 First-Run vs. Day-30 Registers (Firebase vs. Stripe, deliberately both)

Rather than picking one register for the whole product, use **two intentionally different visual moods for the same screens depending on how much data exists**:

- **First-run (empty state):** warmer, more colorful, more encouraging — Firebase's register. A brand-new store's Home screen should not show a KPI strip of four zeroes; it should show a **guided setup checklist** (Section 7.0) with distinct icons per step, closer to Firebase's colorful per-service cards than to Stripe's monochrome restraint.
- **Established (populated state):** Stripe's restraint — dense, monochrome-plus-status-color-only, optimized for scanning speed rather than encouragement, because a merchant with real orders wants information density, not cheerleading.
- These aren't two different design systems — they share every token from this section — but the empty-state components (Section 12) are allowed a warmer color use and larger illustrative icons that the populated-state components deliberately avoid.

---

## 7. Product UI Architecture (authenticated dashboard)

### 7.0 First-run onboarding (new store, zero data)

Per Section 6.2, this is a deliberately different visual moment from every other screen in the product, modeled on Firebase/Supabase's guided setup rather than Stripe's density.

- A short, visible-progress checklist replaces the Home dashboard entirely until enough setup is complete: **Connect a payment provider → Add your first product → Configure your storefront domain → Place a test order (in Test Mode, Section 6.1) → Go live.**
- Each step gets its own colorful icon and a one-line "why this matters," not just a bare checkbox — Firebase's approach of making setup feel like progress rather than paperwork.
- "Go live" is the deliberate final gate that flips the store out of Test Mode for the first time — a natural, satisfying capstone action rather than a quiet toggle flip, since it's genuinely the moment a merchant's business becomes real on the platform.
- Once the checklist is complete, Home permanently switches to the standard KPI-strip layout (7.2) — the checklist doesn't linger as clutter once it's done its job.

### 7.1 Primary navigation shell
- Left sidebar, 240–280px, fixed: store/tenant switcher (top), then **Home**, **Orders**, **Products**, **Schema** (new, see 7.4a — kept as its own flagship nav item per the pasted brief's own emphasis, not buried inside Products), **Warehouses**, **Suppliers**, **Customers**, **Payments**, **Integrations**, **Settings**. That's 9 items, above the 6–7 cap set earlier — worth actively pruning before build: **Warehouses and Suppliers are strong candidates to live as tabs inside a combined "Fulfillment" section** rather than two separate top-level entries, which brings the visible count back down to 7 without losing anything.
- Top bar, left-to-right: **Test/Live mode toggle** (Section 6.1, always visible, never buried), store/tenant switcher if multi-brand, global search trigger (Cmd+K), account menu.
- Command palette globally accessible everywhere.

### 7.2 Home (dashboard landing)
Per the 2026 dashboard consensus (sidebar + 4–6 KPI cards top row + flexible content grid below), this is not a canvas by default for the same reason as before — but see 7.10 below, where a canvas *does* earn its place for a different, more natural reason than the original container-graph idea. Once past first-run (7.0), Home should be:
- **KPI strip** (top row, 4–6 cards): today's revenue, order count, conversion rate, average order value — largest type on the page for the single "is everything okay?" number, per the Stripe single-metric-focus pattern.
- **Revenue chart** — one clear trend chart below the KPI strip, not a wall of charts.
- **Recent orders table** — a filtered slice of the full Orders table (Section 7.3), enough to triage without navigating away.
- **Alerts/banners** — anything needing attention (failed payment, low inventory across a warehouse, a stalled saga per 7.10, an integration issue) surfaced here first via the Polaris banner pattern.
- **Usage/quota strip** (Firebase reference, Section 3.4) — a small, non-alarming bar showing plan usage (transaction volume, API calls, storage) against the current plan limit, present but not competing with the KPI strip for attention.

### 7.3 Orders
- The IndexTable/bulk-action pattern is the entire screen: sortable, filterable (by status, date, channel, **warehouse, supplier** — new filters given the multi-location/multi-supplier reality), bulk-select for fulfillment/refund/export actions, sticky columns for order ID and status, tabular-figure amount column.
- **Inline edit where it's safe, escalate to a confirmation flow where it isn't** (Supabase table-editor duality, Section 3.3) — updating a shipping note inline is fine; changing an order's payment status is not, and should always route through the same confirmation friction as a refund.
- Clicking a row opens a **side panel, not a new page**: order detail, line items, payment status (explicit pending/paid/refunded), fulfillment status, customer info, **which warehouse/supplier is fulfilling each line item** (a single B2B order can genuinely span more than one), the refund/cancel actions with Stripe-style confirmation friction, and **a link to that order's saga timeline** (7.10) for anyone who needs to see exactly where it's stuck.
- **Bulk actions are atomic** (Supabase batched-transaction reference, Section 3.3): bulk-fulfilling 200 orders either all succeed or the whole batch rolls back with a clear per-row failure list — never a partial success silently left half-applied.

### 7.4 Products / Catalog
- Spreadsheet-style inline editing for common fields (price, inventory count, status) directly in the table — the Supabase Table Editor pattern — with a full form view (Polaris FormLayout: basic info / pricing / inventory / variants / images) for anything more involved than a quick edit.
- **Custom fields defined in the Schema Editor (7.4a) render as additional columns here automatically** — a merchant defines `warranty_period` once in Schema, and it shows up as a real, filterable, sortable column on every product row without any extra work.
- Bulk import (CSV/API) with the same async-progress-plus-error-catalog rigor Stripe applies to its own failure states, and the same atomicity guarantee as Orders bulk actions.

### 7.4a Schema Editor (new — flagship feature, per the pasted brief's own emphasis)

This is the single most distinctive screen in the entire product and deserves first-class treatment, not a buried settings sub-page. It's what actually makes this "Supabase for Commerce" rather than just another Shopify clone: merchants define their own custom product data model (arbitrary JSONB fields) instead of being boxed into a fixed schema.

- **Two-panel layout**: left panel is a table/list of the merchant's custom fields (name, type — text/number/boolean/select/date — required toggle, applies-to which product category); right panel is a **live JSON preview** that updates in real time as fields are added or edited, exactly as specified in the pasted brief. This directly echoes Supabase's own Table Editor + live docs pairing (Section 3.3), now applied to schema definition instead of row editing.
- **Field-type icons and a visible "used on N products" count per field** — before deleting or changing the type of a field already populated on real product data, the UI needs to make the blast radius obvious, since changing `warranty_period` from Integer to Text after 4,000 products already have integer values in it is exactly the kind of quietly destructive action Stripe's irreversible-action friction pattern exists to guard against.
- **Test Mode applies here too**: schema changes should be testable against a store's Test Mode product set before being applied to live inventory, reusing the isolation principle from Section 6.1 rather than inventing a separate "draft schema" concept.
- **Versioning, not silent overwrite**: keep a simple change log (who changed which field, when) visible from the Schema Editor itself — cheap to build, disproportionately valuable the first time a merchant needs to answer "when did this field's type change?"

### 7.4b Warehouses & Suppliers (new — folded under "Fulfillment" per the nav-pruning note in 7.1)

- **Warehouses**: list of physical/logical inventory locations, each showing current stock levels and a **stock-flow view per SKU across locations** (which warehouse has how much of a given product) — "do we have enough of this, and where" is a constant real question for multi-location inventory that a flat table alone answers slowly.
- **Suppliers**: list of supplier relationships, lead time, active purchase orders, and which products/warehouses each supplier feeds — same IndexTable pattern as everywhere else.
- Both follow the same detail-in-side-panel principle as Orders/Products.

### 7.5 Integrations (the closest thing to Railway's canvas, re-scoped for commerce)
This is where the "visual graph" idea genuinely still applies, further validated by Firebase's new Application Design Center (Section 3.4) taking the same direction for a different backend-as-a-service product: a store's connected services — payment gateway, shipping providers, tax/compliance tools, email/CRM, analytics — form an actual dependency graph.
- A node-based view (React Flow, same as originally suggested) showing the store at the center with connected integration nodes, each with a live status dot (connected/error/needs reauth).
- Clicking a node opens a side panel with that integration's settings, API credentials, and webhook logs.
- **Live, auto-regenerating docs/API drawer** (now grounded directly in Supabase's proven pattern, Section 3.3, rather than a general idea): a slide-out panel that reads the store's *actual current schema/config* and generates the exact request for that specific store/integration — real IDs substituted in, switchable between at least JS and cURL syntax, and regenerated automatically the moment the merchant adds a custom field or changes a setting, so the docs can never drift out of sync with reality the way static documentation does.
- **Per-key scoped permissions shown as a readable policy statement, not a checkbox grid** (Supabase RLS-visibility pattern) — an API key's settings panel should read like "Read: Products, Orders. Write: Orders. No access: Customers," auditable at a glance rather than requiring the developer to cross-reference a matrix.

### 7.6 Payments & Payouts
- Stripe-informed table of transactions: tabular figures, explicit pending/settled/failed states, sticky columns, exportable.
- Payout schedule and history as a distinct sub-view, since "when do I actually get my money" is a top merchant anxiety and deserves its own clear answer, not a buried line item.
- Refund flow with the same irreversible-action confirmation pattern as Order detail.

### 7.7 Customers
- IndexTable pattern again — list, filter, bulk-tag/export.
- For a B2B audience specifically, customer detail should surface **account-level context** a consumer-commerce customer record wouldn't need: assigned price list/tier (per the pasted brief's B2B pricing mention), credit terms if applicable, and order history — still one side panel, not a multi-tab CRM, per the minimal-screens discipline, unless the product genuinely needs full CRM depth later.

### 7.8 Settings & Team
- Contextual save bar on every settings sub-page.
- API keys/webhook secrets management: masked by default, reveal-on-click, copy-to-clipboard, regenerate with confirmation friction.
- Team: member list + role, invite by email — one screen, modal for invites, not a multi-page admin section (Polaris's own documented weak spot is assuming single-user merchants; if multi-role permissions matter here, design that explicitly rather than inheriting Polaris's simpler default).

### 7.9 "Store-as-Code" (new feature idea, not in the original brief)

Combining two separate ideas that showed up independently across the references — Eraser's "Diagram as Code" (Section 2) and Firebase's newly Terraform-backed visual canvas (Section 3.4) — suggests a genuinely worthwhile feature for a developer-leaning commerce platform: let the entire Integrations graph (7.5), and optionally a store's core configuration (shipping rules, tax settings, checkout flow), be **exportable as a version-controllable config file**, and editable the same way in reverse.

- A "View as code" toggle on the Integrations canvas, showing the same graph as a readable config (YAML/JSON/TS, whichever fits your stack) — mirroring Eraser's own code-left/canvas-right demo pattern, but as a real product feature rather than just a marketing device.
- Given a schema and integration graph now genuinely exist as first-class product concepts (not hypothetical, per 7.4a), this is a stronger differentiator than it looked in the first draft: a technical merchant/agency can define a store's entire data model and integration set in a file, review it in a pull request, and replicate it reliably across a staging and production tenant.
- Positioned as an advanced/optional feature for the technical end of your audience, not a requirement for the non-technical merchant using the visual canvas and forms exclusively — both paths should stay in sync with each other.

### 7.10 Order Sagas (new — a canvas that earns its place for a genuinely different reason than the original container-graph idea)

The pasted brief names "Order Sagas" as a core architectural concept — an order's fulfillment lifecycle modeled as a saga (a sequence of local steps, each with a defined compensating/rollback action if something downstream fails: reserve inventory → charge payment → notify supplier → generate shipping label, with a compensating "release inventory reservation" if the payment step fails). This is worth surfacing visually, not just logging to a database, because a stalled or partially-compensated order is exactly the kind of thing a support/ops person needs to understand at a glance.

- **Per-order saga timeline**, reachable from the Order detail panel (7.3): a simple vertical or horizontal step sequence (not a full canvas — this is a single order's linear history, not a multi-entity graph), each step showing status (pending/succeeded/failed/compensated) with a timestamp, and — critically — **if a step failed and triggered a compensating action, that compensation is shown explicitly as its own step**, not hidden. A support person should be able to see "payment failed → inventory reservation was automatically released" as two visible facts, not infer the second one from a lack of information.
- **An aggregate saga health view** (a small section on Home, 7.2, or its own filtered view under Orders) surfacing any orders currently stuck mid-saga as a real, actionable list, not just a count — the practical version of the "event-driven architecture" the pasted brief highlights: the architecture should be legible to a human when something goes wrong, not just performant when everything goes right.
- This is deliberately **not** the same canvas as Integrations (7.5) — Integrations is a static-ish graph of connected services; a saga is a per-order, time-ordered sequence. Don't force them into one shared component just because both involve "nodes and edges" — a timeline/stepper component is the honest shape for this data, a node-graph would be over-engineering it.

### 7.11 Storefront — B2B Wholesale (new — a third surface, distinct from the admin)

Everything in Section 7 up to this point is the merchant/operator-facing Control Plane. The pasted brief also specifies a genuinely separate, customer-facing surface: the buying experience for a wholesale buyer purchasing from a merchant on this platform. This needs its own design register entirely — it is not "the admin, but simplified."

- **Dense, table-first catalog, not a consumer-style image grid.** A B2B bulk buyer scanning hundreds of SKUs wants a fast, sortable, filterable table (image thumbnail, name, SKU, price, available quantity, plus any custom fields from 7.4a rendered as extra columns — e.g. a visible "Warranty: 2 years" badge) — closer to a spreadsheet than to a D2C product grid, per the pasted brief's own instinct.
- **Bulk quantity input per row** rather than one-at-a-time "add to cart" clicking, plus a **CSV bulk-order upload** for buyers reordering a known list of SKUs — both directly from the pasted brief, and both correct: this is the single biggest UX difference between B2C and B2B commerce, and getting it wrong (forcing a wholesale buyer through 200 individual add-to-cart clicks) is a real, common failure of platforms that just reskin a consumer storefront for B2B.
- **Reflects the merchant's actual configured pricing tier for that specific buyer** (per the account-level context noted in 7.7) — a wholesale storefront routinely shows different prices to different logged-in accounts, a fundamentally different requirement from a consumer storefront's single public price.
- **Visual register: clean and light, high-contrast, conversion-focused** — correctly the opposite of the dark, dense admin. This is the one screen in the whole product where the pasted brief's "light mode, mostly white/light gray with a brand accent button" instinct is exactly right, because the audience and job-to-be-done are both completely different from the operator staring at the Control Plane all day.

---

## 8. Data Model (revised for commerce)

**Merchant / Organization**
- id, name, plan, billing_customer_id, created_at

**Store**
- id, org_id, name, domain, currency, status (`live`|`setup`|`suspended`), **mode** (`test`|`live` — Section 6.1, drives which records are visible/countable in every downstream table), onboarding_completed_at (null until the first-run checklist in 7.0 is finished), created_at

**Onboarding Progress** (new — backs Section 7.0)
- id, store_id, step (`payment_connected`|`first_product_added`|`domain_configured`|`test_order_placed`|`went_live`), completed_at

**Product**
- id, store_id, title, description, status (`active`|`draft`|`archived`), custom_fields (JSONB, shaped by the store's Schema Field definitions below), created_at

**Schema Field** (new — backs the Schema Editor, 7.4a)
- id, store_id, key, type (`text`|`number`|`boolean`|`select`|`date`), required (bool), applies_to_category, version, created_at

**Warehouse** (new — backs 7.4b)
- id, store_id, name, location, created_at

**Inventory Level** (new — the per-warehouse stock-flow data behind 7.4b)
- id, variant_id, warehouse_id, quantity_on_hand, quantity_reserved

**Supplier** (new — backs 7.4b)
- id, store_id, name, lead_time_days, contact_info

**Order Saga** (new — backs 7.10)
- id, order_id, current_step, status (`in_progress`|`completed`|`stalled`|`compensated`)

**Order Saga Step** (new — backs 7.10)
- id, saga_id, step_name, status (`pending`|`succeeded`|`failed`|`compensated`), started_at, completed_at, compensation_of (nullable — points to the step this one is compensating for, if any)

**Variant**
- id, product_id, sku, price, compare_at_price, inventory_quantity, options (size/color/etc.)

**Order**
- id, store_id, customer_id, status (`pending`|`paid`|`fulfilled`|`refunded`|`cancelled`), **mode** (`test`|`live` — inherited from the store's mode at creation time, never changes retroactively, so a store flipping to live never rewrites its own test history), total, currency, created_at

**Order Line Item**
- id, order_id, variant_id, quantity, unit_price

**Payment**
- id, order_id, provider (`stripe`|`paypal`|etc.), status (`pending`|`succeeded`|`failed`|`refunded`), amount, provider_reference

**Payout**
- id, store_id, period_start, period_end, amount, status (`scheduled`|`in_transit`|`paid`|`failed`)

**Customer**
- id, store_id, email, name, lifetime_value, **price_tier** (new — backs the B2B account-level pricing in 7.7/7.11), credit_terms, created_at

**Integration Connection**
- id, store_id, provider (`stripe`|`shipstation`|`klaviyo`|etc.), status (`connected`|`error`|`needs_reauth`), credentials (encrypted), last_synced_at

**Webhook**
- id, store_id, event_type, target_url, status, last_delivery_status, last_delivered_at

**API Key**
- id, store_id, key_prefix (encodes mode visibly, e.g. `sk_test_...` / `sk_live_...` per Section 6.1), hashed_key, **mode** (`test`|`live` — a key is only ever valid for one), scopes[] (structured as resource+action pairs so the UI can render them as the readable policy statement described in 7.5, e.g. `{resource: "orders", actions: ["read","write"]}`), created_at, revoked_at

**Team Member**
- id, org_id, user_id, role

---

## 9. Recommended Tech Stack

- **Backend:** your own migration logs and pasted brief confirm this is already underway in **Rust** with **PostgreSQL** (via `sqlx`) — a strong, deliberate choice for this product specifically: Rust's type system pairs unusually well with a platform whose core feature is a dynamic, merchant-defined schema (7.4a), since the boundary between "flexible JSONB data" and "strongly-typed core commerce logic" is exactly where Rust's guarantees earn their keep. Use Postgres's native `JSONB` column type for the Schema/custom-fields data (7.4a's `custom_fields` field) with GIN indexing on frequently-filtered custom keys, rather than a separate schemaless database — keeps custom fields queryable and filterable in the same table as the rest of a product's data.
- **Event bus:** the pasted brief's own architecture references Redis/RabbitMQ for the event-driven order-saga system (7.10) — either is a reasonable choice; the UI implication either way is the same: saga step transitions need to reach the frontend in real time (see Real-time data, below), not via polling the database for status changes.
- **Frontend framework:** React, shadcn/ui + Tailwind for the component base — still the fastest path to a credible, Stripe/Vercel-adjacent look, and pairs cleanly with the Apple/Stripe DESIGN.md tokens from Section 1.
- **Merchant-admin component patterns:** build custom components following Polaris's *patterns* (IndexTable, FormLayout, Banner, contextual save bar) rather than importing the actual `@shopify/polaris` package, since that library is Shopify-branded and opinionated in ways you don't want bleeding into your own product's identity — replicate the interaction pattern, not the literal component.
- **Charting:** Recharts or Tremor for the revenue/analytics charts (per Polaris's own documented advice to pair it with a real charting library for anything beyond basic visualization) — do not attempt to build financial charts on top of generic admin-table components.
- **Integration graph:** React Flow, scoped to the Integrations screen (7.5) — explicitly *not* reused for the Order Saga view (7.10), which is a timeline component instead, per the distinction drawn in that section.
- **Storefront (7.11):** a genuinely separate frontend app/theme from the admin, sharing only the design-token layer (Section 6) and API client — not the same React app with a different route, since the visual register, audience, and performance requirements (a storefront needs to be fast and SEO-friendly; the admin doesn't) are different enough to warrant the separation.
- **Payments:** Stripe Connect (or equivalent) if the platform is itself facilitating merchant payouts, which is very likely given the "as-a-service" framing — this has real compliance implications (PCI scope, KYC for merchant onboarding) that should be scoped with the client early, not assumed away.
- **Command palette:** `cmdk`-style global fuzzy search, indexed across orders/products/customers/suppliers/warehouses/schema fields/settings/actions.
- **Real-time data:** WebSocket/SSE for live order notifications, saga-step status updates (7.10), and integration status — polling is acceptable for less time-sensitive data (analytics) but not for "a new order just came in" or "a saga step just failed," both of which merchants/ops staff expect to see instantly.

---

## 10. Component Inventory (states, not just names)

A concrete build checklist for the design/dev handoff — every reusable piece the product needs, with the states that actually matter, so nothing gets built as a single static mockup and then discovered to need five more states later.

| Component | Required states |
|---|---|
| **Status badge** (order/payment) | paid · pending · refunded · failed · fulfilled · cancelled — colors never reused elsewhere in the UI |
| **Test/Live mode toggle** | test (with ambient banner/tint active everywhere) · live (default restrained chrome) · switching (brief transition state, not instant, so the switch itself feels deliberate) |
| **Onboarding checklist item** | incomplete (colorful, actionable) · complete (checked, muted) · in-progress (if a step has its own sub-flow, e.g. mid-payment-connection) |
| **KPI card** | loading (skeleton) · loaded · loaded-with-alert (e.g. revenue card showing a payout delay banner inline) |
| **Bulk-action table row** | default · selected · hover · disabled (e.g. an order that can't be bulk-refunded because it's already refunded) |
| **Bulk action bar** | idle (hidden until a row is selected) · active (row count + actions shown) · processing (atomic action running, per-row progress) · partial-failure-report (only ever shown after a failed atomic batch, listing exactly which rows and why) |
| **Contextual save bar** | hidden (no unsaved changes) · visible (unsaved changes present) · saving · saved (brief confirmation before hiding again) |
| **Status banner** (page-level) | info · warning · error · dismissed (remembers dismissal per-user, doesn't reappear immediately) |
| **API/docs drawer** | closed · open-JS · open-cURL · regenerating (brief state after a schema change, so it's clear the docs are re-syncing, not stale) |
| **API key row** | active-revealed · active-masked · revoked · newly-created (one-time full reveal, with an explicit "copy it now, you won't see it again" warning) |
| **Integration node** (canvas) | connected · error · needs-reauth · connecting (in progress) |
| **Confirmation dialog** (irreversible actions) | standard confirm/cancel · "type to confirm" variant for the highest-stakes actions (e.g. deleting a product with live orders attached, or changing a Schema field's type — 7.4a), matching Stripe's own escalating-friction approach to destructive actions of different severities |
| **Empty state** | first-run/encouraging (Firebase register, Section 6.2) vs. filtered-empty (e.g. "no orders match these filters" — a different, more neutral tone than a genuinely empty store) |
| **Schema field row** (new, 7.4a) | default · editing · "used on N products" warning-highlighted (when a destructive edit is attempted) |
| **Saga step** (new, 7.10) | pending · succeeded · failed · compensated (visually distinct from "failed" — it's a failure that was already handled, not an open problem) |
| **Warehouse/Supplier row** (new, 7.4b) | default · low-stock-flagged (warehouse) · lead-time-overdue-flagged (supplier) |

---

## 11. Build Order

1. **Design system + tokens** — settle the light-vs-dark-mode decision from Section 6 with the evidence-based recommendation (dark-first admin, light storefront) before building anything else.
2. **Test/Live mode infrastructure** (Section 6.1) — touches the data model at its foundation, so it needs to be architected before real data flows anywhere.
3. **Auth + org/store shell** — navigation frame (7.1) with the mode toggle wired in, empty states throughout.
4. **First-run onboarding checklist** (7.0).
5. **Store/product creation flow + Schema Editor** (7.4a) — the schema needs to exist before Products can render custom-field columns, so sequence it just ahead of Products, not after.
6. **Orders** (7.3) — the highest-frequency screen; get the IndexTable + atomic-bulk-action pattern right here first, then reuse for Products/Customers/Suppliers/Warehouses.
7. **Products, Warehouses & Suppliers** (7.4, 7.4b) — reuse the table/detail-panel pattern established in Orders.
8. **Order Sagas** (7.10) — depends on Orders existing and the event bus being wired up; the per-order timeline view slots into the Order detail panel built in step 6.
9. **Customers** (7.7), including B2B price-tier/credit-terms fields.
10. **Payments & Payouts** (7.6).
11. **Command palette** — wire in once there's enough real content across all the above for search to be useful.
12. **Integrations + live docs drawer** (7.5).
13. **Settings & Team** (7.8).
14. **Home/KPI dashboard, populated state** (7.2) — built after the screens it summarizes exist.
15. **Storefront** (7.11) — as its own separate frontend app (per Section 9), buildable in parallel with the later admin steps once Products/Customers/pricing-tiers exist to sell against.
16. **"Store-as-Code" export** (7.9) — a v1.5/v2 candidate, dependent on both the Schema and Integrations structures being stable.
17. **Marketing site** — sequenced after the product has real screens to screenshot, per Railway's "real product as hero" principle.
18. **3D hero concept** (Section 17) — last, so it accurately reflects the finished product register rather than an early guess.

---

## 12. Keyboard Shortcuts & Command Palette — concrete keymap

The command palette (Section 6) was specified as a principle; here's an actual keymap, adapted directly from Linear's real convention (confirmed current as of 2026: G-then-letter navigation chords, single-key contextual actions, every common action reachable in two keystrokes or fewer — the explicit design target worth adopting as a stated goal, not just an aspiration).

**Global (work anywhere in the admin):**
- `Cmd/Ctrl+K` — command palette. The single most important shortcut; if a user forgets everything else, this reaches any action by name.
- `/` — jump straight to search/filter on the current list screen.
- `?` — open the current, searchable shortcuts help overlay (mirrors Linear's own `?` convention).
- `Esc` — close the open drawer/panel/dialog, or step back one level.

**Navigation (G, then a letter):**
- `G` `H` — Home · `G` `O` — Orders · `G` `P` — Products · `G` `S` — Schema Editor · `G` `F` — Fulfillment (Warehouses & Suppliers, per the 7.1 nav-pruning grouping) · `G` `C` — Customers · `G` `Y` — Payments & Payouts · `G` `I` — Integrations · `G` `T` — Settings.

**Contextual, with a row or record focused:**
- `↑/↓` or `J/K` — move focus between rows (Vim-style dual binding, since both conventions are common among the technical audience this product skews toward).
- `X` — select the focused row for a bulk action.
- `Enter` — open the row's detail side panel.
- `C` — create new (a product, an order, a schema field — contextual to the current screen).
- `F` — fulfill (order focused) · `R` — refund (order focused; **always opens the confirmation dialog, per Section 6/7.3 — no shortcut ever bypasses irreversible-action friction, that would defeat its purpose**).
- `E` — edit inline (where inline edit is permitted, per the Products/Orders duality in 7.3–7.4) · `Cmd/Ctrl+Enter` — save and close a form.

**Command palette results should show their shortcut key inline next to each entry** (the same pattern Linear itself uses) — this turns the palette into passive shortcut-teaching rather than a separate thing to learn from a cheat sheet, so proficiency builds naturally through normal use rather than requiring a training step.

---

## 13. Accessibility Requirements (concrete, not aspirational)

This product's central design decision — status conveyed primarily through color (Section 6) — is exactly the pattern WCAG's 1.4.1 success criterion exists to guard against, so it needs explicit, concrete rules rather than being left to "use nice colors."

- **Contrast ratios (WCAG 2.1 AA, current 2026 standard):** body text and table cell content, 4.5:1 minimum against its background. Large text (18px+ regular, or 14px+/bold) may drop to 3:1. **All UI components** — button borders, input borders, focus rings, icon-only buttons — need 3:1 minimum against adjacent color (criterion 1.4.11), which explicitly includes every status badge's border/icon, not just its text.
- **Never color alone (WCAG 1.4.1) — the single most important rule for this specific product.** Every status badge (paid/pending/refunded/failed/fulfilled/cancelled — Section 6) must carry a text label or distinct icon alongside its color, never a bare colored dot. A colorblind ops person triaging orders needs to be able to tell "paid" from "failed" without relying on hue discrimination they may not reliably have.
- **Focus indicators must never be silently suppressed.** A well-documented, common failure specifically in "sleek dark-mode dev tool" aesthetics is removing the default focus ring for visual cleanliness without shipping a compliant (3:1 contrast) replacement — don't let Section 6's restraint aesthetic become an excuse to do this.
- **Readability-vs-density trade-off, named honestly rather than accidental:** the 13–14px body / 12px dense-table type scale specified in Section 6 is standard for this product category (Linear/Retool) and isn't itself a WCAG failure — AA governs contrast ratio, not font size — but it does trade off against the more conservative 16px-body guidance often cited for general accessibility. Make this trade-off deliberately for dense operational screens (Orders, Products, Schema), and don't carry the same tight scale over to genuinely prose content — legal/policy text, error explanations, onboarding copy — where readability should win outright.
- **Full keyboard operability**, not layered on as an afterthought: every action specified anywhere in this document — row selection, bulk actions, confirmation dialogs, drawer/panel open and close — must be reachable via the keyboard map in Section 12 alone, with no mouse-only path. This serves two audiences for two different reasons at once: Linear-style power-user speed, and baseline accessibility compliance.
- **Reduced motion** — the `prefers-reduced-motion` respect already specified for the marketing 3D hero (Section 17) applies equally to any admin-side motion (a saga-step transition animating in, a KPI number counting up) — fall back to an instant state change rather than an animated one.
- **Forward-looking validation, not a change needed now:** WCAG 3.0 (still in draft through 2026) is placing new explicit emphasis on error prevention and recovery specifically for financial and legal transactions — direct validation that the Stripe-style irreversible-action confirmation friction specified throughout this document (refunds, schema field type changes, product deletion) is aligned with where the standard itself is heading, not an arbitrary design choice.

---

## 14. Design Tokens — a literal starting point

Everything in Section 6 was principle; here are actual values to start from; adjust the accent hue to the real brand color once it exists, but the structure and relationships between values are worth keeping.

```css
:root[data-theme="dark"] {
  /* Surfaces — tiered depth, dark-first per Section 6 */
  --bg-canvas: oklch(15% 0.01 260);
  --bg-surface: oklch(19% 0.012 260);
  --bg-surface-raised: oklch(23% 0.014 260);
  --border-default: oklch(28% 0.012 260);

  /* Text */
  --text-primary: oklch(96% 0.005 260);
  --text-secondary: oklch(72% 0.01 260);
  --text-muted: oklch(52% 0.01 260);

  /* One brand accent — primary actions, active tab, selected row tint */
  --accent-primary: oklch(62% 0.16 265);

  /* Semantic status — subdued (L 50–60, C ≤0.15), per the dense-dashboard
     guidance in Section 6: never fully saturated on a screen stared at
     for 8 hours. Each pairs a fill (badge background) with an on-fill
     text color, since text/icon must always accompany color (Section 13). */
  --status-paid-bg: oklch(35% 0.09 150);      --status-paid-text: oklch(88% 0.09 150);
  --status-pending-bg: oklch(38% 0.10 85);    --status-pending-text: oklch(88% 0.10 85);
  --status-refunded-bg: oklch(36% 0.08 250);  --status-refunded-text: oklch(88% 0.08 250);
  --status-failed-bg: oklch(38% 0.12 25);     --status-failed-text: oklch(90% 0.10 25);

  /* Test Mode ambient tell (Section 6.1) — deliberately louder than
     everything else in this palette, on purpose */
  --test-mode-banner: oklch(70% 0.17 85);

  /* Type scale — dense-table default, per Section 6/13 */
  --text-xs: 12px;   --text-sm: 13px;  --text-base: 14px;
  --text-md: 16px;   --text-lg: 18px;  --text-xl: 20px; --text-2xl: 24px;
  --font-sans: "Inter", "Geist", system-ui, sans-serif;
  --font-mono: "JetBrains Mono", "Geist Mono", ui-monospace, monospace;

  /* Spacing — tight 4/8px grid, per Section 6 */
  --space-1: 4px; --space-2: 8px; --space-3: 12px; --space-4: 16px;
  --space-6: 24px; --space-8: 32px; --space-12: 48px;

  /* Radius */
  --radius-sm: 6px; --radius-md: 10px; --radius-lg: 14px;

  /* Motion — minimal, per Section 6 */
  --duration-fast: 120ms; --duration-base: 200ms;
  --ease-standard: cubic-bezier(0.2, 0, 0, 1);
}
```

Two notes on using this: the status colors are deliberately specified as background+text *pairs*, not standalone hues, because Section 13's "never color alone" rule means every status render needs both a fill and legible on-fill text — treat them as a unit in code, not two independent tokens someone might accidentally decouple. And `--test-mode-banner` is intentionally the single most saturated value in the whole palette, for the reason given in Section 6.1: it needs to be impossible to miss.

---

## 15. Microcopy & Voice

A voice rule and concrete examples, since "the confirmation dialog needs friction" (Section 6/7) isn't actionable without knowing what it should actually say.

**Voice rule:** plain, specific, never cute in the admin — save warmth entirely for the first-run onboarding checklist (Section 6.2/7.0), where encouragement is the correct tone. Everywhere else, say exactly what happened or what will happen, in the fewest words that remain unambiguous.

- **"Type to confirm" dialog (schema field type change, 7.4a):** *"Changing `warranty_period` from Integer to Text will affect 4,213 products currently using this field. This can't be undone automatically. Type the field name to confirm."*
- **"Type to confirm" dialog (product deletion with live orders attached):** *"This product has 12 orders in progress. Deleting it won't cancel those orders, but the product listing will disappear from your catalog and storefront. Type DELETE to confirm."*
- **Bulk-action partial-failure report (7.3):** *"198 of 200 orders were fulfilled. 2 failed and were not changed: #4021 (already refunded), #4058 (no inventory reserved)."* — specific rows, specific reasons, no generic "some items failed."
- **Test Mode banner (6.1):** *"You're in Test Mode. Orders and payments here are not real and won't affect your live store."*
- **Saga step, compensated (7.10):** *"Payment failed — inventory reservation was automatically released."* — states the failure and its handling as two explicit facts, per the rule in 7.10.
- **Empty state, first-run (6.2/7.0):** *"No products yet — add your first one to start selling."* with the action button directly below, not a separate step.
- **Empty state, filtered-empty:** *"No orders match these filters."* — neutral, no exclamation point, distinct in tone from the encouraging first-run version above since nothing is actually wrong here.
- **Status banner, integration needs reauth:** *"Your Stripe connection needs reauthorization — new orders won't sync until this is fixed."* — states the concrete consequence, not just "there's a problem."

---

## 16. Definition of Done — per-screen checklist

A literal gate for whoever builds each screen, so a screen isn't considered finished just because the happy path renders.

- [ ] Loading state uses a skeleton, not a spinner (Section 6).
- [ ] Empty state exists, in the correct register (first-run/encouraging vs. filtered-neutral, per Section 6.2/15).
- [ ] Error state exists, with specific copy per the voice rule in Section 15 — not a generic "something went wrong."
- [ ] Every action on the screen is reachable via keyboard alone (Section 12/13), with no mouse-only path.
- [ ] Any new frequent action has a command-palette entry and, if warranted, a shortcut added to Section 12's map.
- [ ] Every status indicator pairs color with text or icon (Section 13) — never a bare colored dot.
- [ ] Contrast checked at WCAG AA for all text and UI components on the screen (Section 13).
- [ ] Test Mode behavior verified explicitly — the screen behaves and looks correctly different in Test vs Live (Section 6.1), not just "doesn't crash."
- [ ] Any irreversible action goes through the correct confirmation-friction level (standard confirm vs. type-to-confirm, per Section 6/15) — never a shortcut path that skips it.
- [ ] Responsive down to a reasonable tablet width, since ops/warehouse staff (7.4b) may realistically use this on a tablet, not just a desktop monitor.

---

## 17. 3D Concepts (Three.js + GSAP + Blender-sourced assets) — re-themed for commerce

Same technical pipeline as before (model/light in Blender → export GLB with Draco geometry + KTX2 texture compression → load via `GLTFLoader`/`react-three-fiber` → baked glTF loops for ambient motion, GSAP + ScrollTrigger for scroll-driven choreography, TSL for any custom shader work like glow or gradient-flow lines) — none of that was infra-specific, it all still applies. Only the visual metaphor changes.

### Concept 1 — "The Storefront Network" (recommended primary)
A stylized, toon-shaded 3D scene of small storefront/shop-front shapes (simple geometric building silhouettes, easy to model in Blender with basic extrusions and bevels) connected by glowing lines representing orders flowing between them and a central hub — echoing the "real product as hero" principle by directly visualizing what the Integrations screen (7.5) actually shows, just as an emotionally bigger, brand-defining hero version of it. On scroll, new storefronts light up and connect, mirroring "another merchant just came online."

### Concept 2 — "The Package Pipeline"
A stylized conveyor/pipeline scene — cel-shaded package/box shapes moving along a glowing path from a "storefront" origin through a "payment" checkpoint (a glowing gate the box passes through, color-shifting green on success) to a "delivered" endpoint. Directly visualizes the sell → get paid → fulfill pillar structure from Section 5, and lends itself well to a comic-outline shader treatment given the anime/Blender direction.

### Concept 3 — "Revenue Pulse" (lowest complexity, fastest to ship)
A single glowing orb/core object (same low-cost approach as before — subdivided icosphere, fresnel/rim-light TSL shader) pulsing in sync with a live-feeling order-notification stream next to it (GSAP-driven, "Order #4021 — $86.00" ticking in), rather than a deploy log. Cheapest to build of the three, still delivers a genuine "real 3D" moment, least differentiated visually.

**Recommendation:** Concept 1, for the same reason as before — it's the only one that doubles as an accurate preview of a real product screen (Integrations) rather than pure decoration, which was the strongest pattern identified across every reference site in this brief.
