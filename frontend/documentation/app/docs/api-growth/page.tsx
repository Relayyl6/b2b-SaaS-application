import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Rocket, TrendingUp, Gift, RefreshCw, Users, Percent, Sparkles, Target } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "attribution-architecture", title: "Attribution & Drip Automation Diagram", level: 2 },
  { id: "campaigns-lifecycle", title: "Campaign Lifecycle & Execution", level: 2 },
  { id: "loyalty-governance", title: "Loyalty Tier Governance & Rewards", level: 2 },
  { id: "promotions-budgeting", title: "Promotions & Monetary Budget Caps", level: 2 },
  { id: "subscriptions-cadence", title: "Automated Subscriptions & Replenishment", level: 2 },
  { id: "affiliates-ledger", title: "Affiliate Network & Dual-Sided Commission", level: 2 },
  { id: "abandoned-carts", title: "Behavioral Cart Re-Engagement Sequences", level: 2 },
]

export default function GrowthApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Badge */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-blue-500/10 text-blue-400 border border-blue-500/20 flex items-center gap-1.5">
              <TrendingUp className="h-3 w-3" />
              <span>Revenue &amp; Lifecycle Acceleration</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            Growth &amp; Retention API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Enterprise revenue acceleration, algorithmic customer lifecycle automation, 
            multi-touch attribution, loyalty tier governance, and real-time behavioral re-engagement.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Growth domain orchestrates enterprise B2B buyer acquisition, expansion, and retention. 
            All resources are designed as deterministic state machines with full REST interface contracts, 
            immutable audit trails, and tenant-scoped authorization.
          </p>
          <div className="rounded-md border border-border bg-muted/50 p-4 text-sm text-muted-foreground">
            <strong className="text-foreground">Base Scope:</strong> <code>/api/v1/growth</code><br />
            <strong className="text-foreground">Authentication:</strong> Bearer Token or Root API Key (<code>sk_live_...</code>)<br />
            <strong className="text-foreground">Data Isolation:</strong> Enforced at PostgreSQL engine layer via <code>SET LOCAL app.current_tenant_id</code>
          </div>
        </section>

        {/* Expo-Style Diagram: Multi-Touch Attribution & Drip Engine (Matching Expo Screenshot 6) */}
        <section id="attribution-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Attribution &amp; Drip Automation Diagram
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            Event-driven pipeline connecting buyer behavioral telemetry with algorithmic credit attribution:
          </p>

          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              <div className="grid grid-cols-3 gap-4 mb-4">
                {/* Box 1: Inbound Buyer Touchpoints */}
                <div className="rounded-xl border border-zinc-700 bg-zinc-900/90 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-zinc-200 mb-1 flex items-center justify-center gap-1.5">
                    <Target className="h-3.5 w-3.5 text-blue-400" />
                    <span>Buyer Touchpoints</span>
                  </div>
                  <div className="text-[11px] text-zinc-400 font-mono">
                    Catalog Browsing, RFQs,<br />
                    Abandoned Carts, Ads
                  </div>
                </div>

                {/* Box 2: Growth Engine */}
                <div className="rounded-xl border border-blue-500/50 bg-blue-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-blue-400 mb-1 flex items-center justify-center gap-1.5">
                    <Rocket className="h-3.5 w-3.5 text-blue-400" />
                    <span>Growth &amp; Retention Core</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Time-Decay Attribution<br />
                    Markov Chain Conversion Models
                  </div>
                </div>

                {/* Box 3: Loyalty & Wallets */}
                <div className="rounded-xl border border-purple-500/50 bg-purple-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-purple-400 mb-1 flex items-center justify-center gap-1.5">
                    <Gift className="h-3.5 w-3.5 text-purple-400" />
                    <span>Loyalty &amp; Rebate Ledger</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Points Accrual, Tier Upgrades,<br />
                    Automated Commission Payouts
                  </div>
                </div>
              </div>

              {/* Data Flow */}
              <div className="bg-zinc-900/40 rounded-xl p-3 border border-zinc-800 text-[11px] font-mono space-y-2">
                <div className="flex items-center justify-between text-zinc-400">
                  <span>1. Behavioral Telemetry:</span>
                  <span className="text-zinc-300">Click &amp; RFQ events ingested via Redis Streams in real-time</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>2. State Machine Evaluation:</span>
                  <span className="text-blue-300">Evaluates drip eligibility &amp; abandoned-cart recovery sequence</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>3. Financial Settlement:</span>
                  <span className="text-purple-300">Appends immutable commission credit to affiliate wallet ledger</span>
                </div>
              </div>

            </div>
          </div>
        </section>

        {/* 1. Campaigns Lifecycle */}
        <section id="campaigns-lifecycle" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Campaign Lifecycle &amp; Execution
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Campaigns coordinate automated omni-channel sequences, re-engagement workflows, and targeted discounts:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// 1. Provision New Automated Drip Campaign
const campaign = await fabric.growth.createCampaign({
  name: 'Q4 Automotive Machine Rebate Drip',
  channel: 'email',
  target_segment: 'enterprise_fleet_buyers',
  scheduled_at: '2026-10-01T08:00:00Z',
  metadata: { budget_usd: 45000, region: 'eu-central-1' }
});

console.log('Campaign Provisioned:', campaign.id);

// 2. Query Active Campaigns
const active = await fabric.growth.listCampaigns({ status: 'active', limit: 20 });
console.log('Active Campaigns Count:', active.items.length);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/growth/campaigns \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "name": "Q4 Automotive Machine Rebate Drip",
    "channel": "email",
    "target_segment": "enterprise_fleet_buyers",
    "scheduled_at": "2026-10-01T08:00:00Z",
    "metadata": { "budget_usd": 45000, "region": "eu-central-1" }
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "camp_01j88a91b402",
  "name": "Q4 Automotive Machine Rebate Drip",
  "status": "scheduled",
  "channel": "email",
  "target_segment": "enterprise_fleet_buyers",
  "scheduled_at": "2026-10-01T08:00:00Z",
  "impressions": 0,
  "conversions": 0,
  "metadata": { "budget_usd": 45000, "region": "eu-central-1" },
  "created_at": "2026-11-25T14:55:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. Loyalty Tier Governance */}
        <section id="loyalty-governance" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Loyalty Tier Governance &amp; Rewards
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Govern volume-based reward tiers, qualification spending thresholds, discount multipliers, and terms privileges:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Establish Enterprise Platinum Loyalty Tier
const tier = await fabric.growth.createLoyaltyTier({
  tier_name: 'Platinum Fleet Procurement',
  min_spend_cents: 50000000, // $500,000 threshold
  discount_percentage: 12.5,
  payment_terms_days: 90
});

console.log('Tier Established:', tier.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/growth/loyalty/tiers \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "tier_name": "Platinum Fleet Procurement",
    "min_spend_cents": 50000000,
    "discount_percentage": 12.5,
    "payment_terms_days": 90
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "tier_plat_fleet_01",
  "tier_name": "Platinum Fleet Procurement",
  "min_spend_cents": 50000000,
  "discount_percentage": 12.5,
  "payment_terms_days": 90,
  "active_enrolled_accounts": 14,
  "created_at": "2026-11-25T14:58:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 3. Promotions & Budget Caps */}
        <section id="promotions-budgeting" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Promotions &amp; Monetary Budget Caps
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Govern promotional campaigns with automated burn-rate caps, multi-currency restrictions, and real-time validation:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Establish Hard-Capped Promotion Policy
const promo = await fabric.growth.createPromotion({
  code: 'AUTUMN_HYDRAULIC_20',
  discount_type: 'PERCENTAGE',
  discount_value: 20.0,
  max_total_budget_usd: 100000.00,
  expires_at: '2026-12-31T23:59:59Z'
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/growth/promotions \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "code": "AUTUMN_HYDRAULIC_20",
    "discount_type": "PERCENTAGE",
    "discount_value": 20.0,
    "max_total_budget_usd": 100000.00,
    "expires_at": "2026-12-31T23:59:59Z"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "promo_id": "prm_autumn_20",
  "code": "AUTUMN_HYDRAULIC_20",
  "discount_value": 20.0,
  "max_budget_cents": 10000000,
  "current_burn_cents": 0,
  "status": "ACTIVE"
}`
              }
            ]}
          />
        </section>

        {/* 4. Automated Subscriptions */}
        <section id="subscriptions-cadence" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Automated Subscriptions &amp; Replenishment
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage recurring consumable parts delivery schedules and standing procurement orders:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Provision Recurring Replenishment Subscription
const sub = await fabric.growth.createSubscription({
  buyer_account_id: 'acc_transbaltic_corp',
  sku: 'LUBRICANT-SYNTH-55GAL',
  quantity: 20,
  interval: 'MONTHLY',
  auto_charge_net_terms: true
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/growth/subscriptions \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "buyer_account_id": "acc_transbaltic_corp",
    "sku": "LUBRICANT-SYNTH-55GAL",
    "quantity": 20,
    "interval": "MONTHLY",
    "auto_charge_net_terms": true
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "subscription_id": "sub_trans_lube_01",
  "buyer_account_id": "acc_transbaltic_corp",
  "status": "ACTIVE",
  "next_billing_date": "2026-12-01T00:00:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 5. Behavioral Cart Re-Engagement */}
        <section id="abandoned-carts" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-rose-500/10 text-rose-400 font-mono text-xs font-bold border border-rose-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Behavioral Cart Re-Engagement Sequences
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Trigger automated multi-stage recovery notifications via webhook, Slack, and email when high-value industrial carts stall:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Trigger Cart Recovery Notification Workflow
await fabric.growth.triggerCartRecovery({
  cart_id: 'cart_industrial_88192',
  discount_incentive_pct: 5.0,
  target_channels: ['email', 'slack']
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/growth/abandoned-carts/triggers \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "cart_id": "cart_industrial_88192",
    "discount_incentive_pct": 5.0,
    "target_channels": ["email", "slack"]
  }'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "recovery_sequence_id": "rcv_seq_01j9861",
  "cart_id": "cart_industrial_88192",
  "dispatched_at": "2026-11-25T15:02:00Z",
  "status": "DELIVERED"
}`
              }
            ]}
          />
        </section>

      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-12 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
