import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Users, CreditCard, Wallet, Bell, BarChart3, ShieldCheck, ArrowRight } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "underwriting-architecture", title: "Net Terms Credit Underwriting Diagram", level: 2 },
  { id: "lead-scoring", title: "Algorithmic Lead Scoring & Enrichment", level: 2 },
  { id: "net-terms-underwriting", title: "B2B Net Terms Underwriting & Credit Limits", level: 2 },
  { id: "buyer-wallets", title: "Buyer Rebate Wallets & Credit Ledgers", level: 2 },
  { id: "abm-campaigns", title: "Account-Based Marketing (ABM) Intent", level: 2 },
  { id: "contract-alerts", title: "SLA Contract Expiration Watchdogs", level: 2 },
]

export default function CrmApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Badge */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-indigo-500/10 text-indigo-400 border border-indigo-500/20 flex items-center gap-1.5">
              <Users className="h-3 w-3" />
              <span>Commercial Accounts &amp; Underwriting</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            CRM &amp; Customer Operations API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Algorithmic lead scoring, B2B net terms credit limits, in-app buyer rebate wallets, 
            NLP sentiment analysis, predictive churn intervention, and targeted ABM outreach.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The CRM domain orchestrates commercial underwriting, automated trade credit scoring, and accounts-receivable risk exposure. 
            All data rows enforce tenant Row-Level Security in PostgreSQL, ensuring credit lines and buyer wallets never cross tenant boundaries.
          </p>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-6">
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-indigo-400 font-bold text-lg mb-1">Trade Credit</div>
              <div className="text-xs text-muted-foreground">Automated underwriting for Net-30, Net-60, and Net-90 terms with grace buffers</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-purple-400 font-bold text-lg mb-1">Double-Entry</div>
              <div className="text-xs text-muted-foreground">Buyer rebate wallets backed by immutable credits and debits ledger tables</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-emerald-400 font-bold text-lg mb-1">Scoring Engine</div>
              <div className="text-xs text-muted-foreground">Statistical qualification scoring models evaluating firmographic RFQ signals</div>
            </div>
          </div>
        </section>

        {/* Expo-Style Diagram: Net Terms Underwriting Pipeline (Matching Expo Screenshot 6) */}
        <section id="underwriting-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Net Terms Credit Underwriting Diagram
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            Automated flow from buyer credit assessment to active purchasing limit enforcement:
          </p>

          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              <div className="grid grid-cols-3 gap-4 mb-4">
                {/* Box 1: Inbound Lead / Account */}
                <div className="rounded-xl border border-zinc-700 bg-zinc-900/90 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-zinc-200 mb-1 flex items-center justify-center gap-1.5">
                    <Users className="h-3.5 w-3.5 text-blue-400" />
                    <span>Buyer Account</span>
                  </div>
                  <div className="text-[11px] text-zinc-400 font-mono">
                    DUNS Number, Tax ID,<br />
                    Company Firmographics
                  </div>
                </div>

                {/* Box 2: Underwriting Engine */}
                <div className="rounded-xl border border-indigo-500/50 bg-indigo-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-indigo-400 mb-1 flex items-center justify-center gap-1.5">
                    <ShieldCheck className="h-3.5 w-3.5 text-indigo-400" />
                    <span>Underwriting Model</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Financial Solvency Check<br />
                    Exposure Ceiling Calculation
                  </div>
                </div>

                {/* Box 3: Credit Limit & Wallet */}
                <div className="rounded-xl border border-purple-500/50 bg-purple-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-purple-400 mb-1 flex items-center justify-center gap-1.5">
                    <CreditCard className="h-3.5 w-3.5 text-purple-400" />
                    <span>Credit Facility</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Net-60 Terms Activated<br />
                    $500,000 Line of Credit
                  </div>
                </div>
              </div>

              {/* Data Flow */}
              <div className="bg-zinc-900/40 rounded-xl p-3 border border-zinc-800 text-[11px] font-mono space-y-2">
                <div className="flex items-center justify-between text-zinc-400">
                  <span>1. Ingest Account:</span>
                  <span className="text-zinc-300">Evaluate company revenue, credit history, and historical payment lag</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>2. Underwrite Limits:</span>
                  <span className="text-indigo-300">Calculate exposure limit &amp; term duration (Net-30 / 60 / 90)</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>3. Real-Time Authorization:</span>
                  <span className="text-purple-300">Checkout sagas draw directly against available credit limit in 2ms</span>
                </div>
              </div>

            </div>
          </div>
        </section>

        {/* 1. Lead Scoring */}
        <section id="lead-scoring" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-indigo-500/10 text-indigo-400 font-mono text-xs font-bold border border-indigo-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Algorithmic Lead Scoring &amp; Enrichment
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Ingest prospective accounts, enrich corporate firmographics, and execute scoring models:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// Ingest and Score Inbound Enterprise Lead
const lead = await fabric.crm.createLead({
  email: 'purchasing@transbaltic.com',
  company: 'TransBaltic Logistics',
  source: 'partner_portal'
});

console.log('Lead ID:', lead.id);
console.log('Algorithmic Score:', lead.score); // e.g. 94 / 100`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/crm/leads \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "email": "purchasing@transbaltic.com",
    "company": "TransBaltic Logistics",
    "source": "partner_portal"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "lead_01j99104",
  "email": "purchasing@transbaltic.com",
  "company": "TransBaltic Logistics",
  "status": "qualified",
  "score": 94,
  "firmographic_tier": "EnterpriseTier1",
  "created_at": "2026-11-25T15:30:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. Net Terms Underwriting */}
        <section id="net-terms-underwriting" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              B2B Net Terms Underwriting &amp; Credit Limits
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Underwrite corporate accounts for automated Net-30, Net-60, or Net-90 trade credit with grace periods and exposure ceilings:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Authorize $500,000 Net-60 Credit Facility
const terms = await fabric.crm.configureNetTerms({
  account_id: 'acc_transbaltic_corp',
  credit_limit: 500000.00,
  term_days: 60,
  grace_period_days: 5
});

console.log('Credit Facility Status:', terms.status);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/crm/net-terms \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "account_id": "acc_transbaltic_corp",
    "credit_limit": 500000.00,
    "term_days": 60,
    "grace_period_days": 5
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "nt_transbaltic_01",
  "account_id": "acc_transbaltic_corp",
  "credit_limit_cents": 50000000,
  "available_credit_cents": 50000000,
  "term_days": 60,
  "grace_period_days": 5,
  "status": "APPROVED_ACTIVE"
}`
              }
            ]}
          />
        </section>

        {/* 3. Buyer Wallets */}
        <section id="buyer-wallets" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Buyer Rebate Wallets &amp; Credit Ledgers
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Issue volume rebates, trade allowances, and credit balances into programmatic digital wallets with double-entry ledger verification:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Issue $25,000 Volume Rebate to Buyer Wallet
const tx = await fabric.crm.creditWallet({
  account_id: 'acc_transbaltic_corp',
  amount: 25000.00,
  currency: 'USD',
  reason: 'Q4 Volume Rebate'
});

console.log('Wallet Transaction ID:', tx.transaction_id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/crm/wallet-credit \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "account_id": "acc_transbaltic_corp",
    "amount": 25000.00,
    "currency": "USD",
    "reason": "Q4 Volume Rebate"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "transaction_id": "wtx_01j99248",
  "account_id": "acc_transbaltic_corp",
  "credited_amount_cents": 2500000,
  "new_balance_cents": 3250000,
  "currency": "USD",
  "reason": "Q4 Volume Rebate"
}`
              }
            ]}
          />
        </section>

        {/* 4. ABM Intent Campaigns */}
        <section id="abm-campaigns" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Account-Based Marketing (ABM) Intent
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Target key enterprise purchasing departments based on product catalog browsing velocity and RFQ activity:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Launch Targeted ABM Campaign
const campaign = await fabric.crm.createAbmCampaign({
  campaign_name: 'Tier-1 Heavy Machinery Upgrade Q4',
  target_tier: 'EnterpriseTier1',
  minimum_rfq_volume: 100000.00
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/crm/abm/campaigns \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "campaign_name": "Tier-1 Heavy Machinery Upgrade Q4",
    "target_tier": "EnterpriseTier1",
    "minimum_rfq_volume": 100000.00
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "abm_campaign_id": "abm_01j9931",
  "campaign_name": "Tier-1 Heavy Machinery Upgrade Q4",
  "matched_accounts_count": 48,
  "status": "ACTIVE_OUTREACH"
}`
              }
            ]}
          />
        </section>

        {/* 5. SLA Contract Expiration Watchdogs */}
        <section id="contract-alerts" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              SLA Contract Expiration Watchdogs
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Automated notifications and webhooks triggered prior to MSA renewal deadlines and credit facility reviews:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Configure SLA Renewal Watchdog Alert
const alert = await fabric.crm.createContractAlert({
  contract_id: 'ct_fra_9918',
  lead_notice_days: 30,
  notification_channel: 'webhook_and_slack'
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/crm/contract-alerts \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "contract_id": "ct_fra_9918",
    "lead_notice_days": 30,
    "notification_channel": "webhook_and_slack"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "alert_id": "alt_ct_9918",
  "contract_id": "ct_fra_9918",
  "scheduled_alert_date": "2026-12-01T08:00:00Z",
  "status": "ARMED"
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
