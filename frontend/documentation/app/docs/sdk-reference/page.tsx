import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "root-client", title: "Fabric Root Client", level: 2 },
  { id: "ai-reference", title: "AiClient & Decision Engine", level: 2 },
  { id: "commerce-reference", title: "CommerceClient & Sagas", level: 2 },
  { id: "catalog-reference", title: "CatalogClient & 3D Assets", level: 2 },
  { id: "crm-reference", title: "CrmClient & Net Terms", level: 2 },
  { id: "growth-reference", title: "GrowthClient & Retention", level: 2 },
  { id: "data-reference", title: "DataClient & CDC Lakehouse", level: 2 },
  { id: "infra-reference", title: "InfrastructureClient & SRE", level: 2 },
  { id: "security-reference", title: "SecurityClient & Vault", level: 2 },
  { id: "analytics-reference", title: "AnalyticsClient & OLAP", level: 2 },
  { id: "rfq-reference", title: "RfqClient & Bidding", level: 2 },
  { id: "webhooks-reference", title: "WebhookClient & Subscriptions", level: 2 },
  { id: "specialized-reference", title: "Specialized Service Clients", level: 2 },
  { id: "error-conventions", title: "Error Classes & Network Protocol", level: 2 },
]

export default function SDKReferenceDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/20">
            API Reference
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            150+ Methods
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            Exhaustive Index
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">SDK API Reference</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Comprehensive method signatures, input parameters, return types, and class specifications for the entire 
          CaaS SDK ecosystem. Covers all client classes, DTOs, and global networking contracts.
        </p>

        {/* Root Client Specification */}
        <section id="root-client" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Fabric Root Client</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The entry point class <code>Fabric</code> exports 15 domain sub-clients and 2 convenience aliases (<code>search</code>, <code>marketing</code>), each scoped to its respective microservice with automated RLS header propagation.
          </p>

          <DocsCodeBlock 
            language="typescript"
            filename="fabric.d.ts"
            code={`export interface FabricOptions {
  apiKey: string;                            // Secret API Key (sk_live_... / sk_test_...)
  tenantId?: string;                         // UUID for multi-tenant isolation
  environment?: 'sandbox' | 'production';    // Defaults to 'sandbox'
  baseUrl?: string;                          // Custom API Gateway host override
}

export class Fabric {
  public ai: AiClient;
  public commerce: CommerceClient;
  public catalog: CatalogClient;
  public crm: CrmClient;
  public growth: GrowthClient;
  public data: DataClient;
  public infrastructure: InfrastructureClient;
  public security: SecurityClient;
  public analytics: AnalyticsClient;
  public rfq: RfqClient;
  public webhooks: WebhookClient;
  public orders: OrdersClient;
  public inventory: InventoryClient;
  public support: SupportClient;
  public sales: SalesClient;

  // Convenience aliases
  public search: AiClient;
  public marketing: AiClient;

  constructor(options: FabricOptions);
}`}
          />
        </section>

        {/* 1. AI Reference */}
        <section id="ai-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">AiClient &amp; Decision Engine</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Exposes 7 specialized sub-clients plus direct high-level inference calls:
          </p>

          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Sub-Client / Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.pricing.createRule(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">rule_name, min_margin_pct, max_discount_pct, is_active</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;PricingRule&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Defines automated price elasticity boundaries</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.pricing.computeDynamic(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">sku, baseCost, competitorPrice, buyerContextId</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;PricingQuote&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Computes ONNX real-time price recommendation</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.pricing.createVolumeRule(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">sku, min_quantity, discount_pct</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;VolumeRule&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Sets volume discount tiers</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.forecasting.createDemandForecast(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">sku, period, forecasted_units</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;DemandForecast&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Generates Bayesian demand distribution</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.forecasting.createInventoryForecast(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">sku, warehouse_id, projected_stockout_date</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;InventoryForecast&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Predicts stock depletion and reorder date</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.procurement.createBot(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">bot_name, category, target_savings_pct</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ProcurementBot&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Deploys autonomous procurement negotiation agent</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.digitalTwin.simulate(payload)</td>
                  <td className="px-4 py-3 text-muted-foreground">scenario_name, parameters</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Simulation&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Simulates supply chain disruptions</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.evaluateFraudRisk(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">transaction_id, amount, ip_address</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;FraudResponse&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Calculates ML fraud propensity score</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ai.semanticSearch(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">query, top_k, filters</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;SearchResponse&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">pgvector embedding search over catalog</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 2. Commerce Reference */}
        <section id="commerce-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">CommerceClient &amp; Sagas</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">startCheckoutSaga(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">order_id, buyer_id, reserve_stock, apply_tax</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;SagaResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Starts distributed two-phase commit checkout</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">getCheckoutSagaStatus(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;SagaStatus&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Polls current saga progression state</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">abortCheckoutSaga(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;void&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Triggers compensating rollback transactions</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">sendApprovalNudge(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">order_id, approver_role, urgent, notes</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;NudgeResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Dispatches notification to enterprise PO approver</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createBlanketOrder(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">buyer_id, total_committed_amount, start_date, end_date</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;BlanketOrder&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Establishes committed volume agreement</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">drawdownBlanketOrder(id, req)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string, drawdown_amount, order_reference</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;DrawdownResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Releases batch allocation against blanket PO</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">calculateTax(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">jurisdiction, subtotal, category, customer_vat_id</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;TaxCalculation&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Evaluates real-time VAT/sales tax obligations</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">traceOrderLifecycle(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;OrderTrace&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Fetches distributed audit event stream for order</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 3. Catalog Reference */}
        <section id="catalog-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">CatalogClient &amp; 3D Assets</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">generate3DAsset(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">product_id, source_images, target_formats</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Asset3D&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Triggers GLTF/USDZ mesh photogrammetry reconstruction</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">get3DAssetStatus(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Status&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Checks 3D mesh rendering percentage</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createNeuralRender(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">asset_id, lighting_profile, resolution</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;NeuralJob&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Generates photorealistic studio raytrace render</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">autoTagProduct(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">image_url, confidence_threshold</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;TagResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Extracts visual product attributes via Vision AI</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createCrossSellRule(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">primary_category, recommended_skus</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;CrossSellRule&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Configures graph recommendation linkages</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 4. CRM Reference */}
        <section id="crm-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">CrmClient &amp; Net Terms</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">createAccount(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, industry, domain, parent_id</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Account&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Creates corporate account with parent-subsidiary linking</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">getAccountHierarchySpend(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;HierarchySpend&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Calculates recursive rollup GMV across all child subsidiaries</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createNetTerms(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">account_id, credit_limit, term_days</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;NetTerms&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Underwrites B2B credit terms facility (Net-30/60/90)</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">issueWalletCredit(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">account_id, amount, reason</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;WalletCredit&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Deposits volume incentive rebate into buyer account wallet</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createContractAlert(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">contract_id, alert_type, threshold_value</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ContractAlert&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Configures expiration &amp; volume threshold notification triggers</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">predictChurn(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">account_id, lookback_days</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ChurnPrediction&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Evaluates buyer order frequency decay and health score</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 5. Growth Reference */}
        <section id="growth-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">GrowthClient &amp; Retention</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y border-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">createCampaign(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, type, target_segment_id, budget</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Campaign&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Initializes multi-touch marketing drip campaign</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">triggerCartRecovery(id, req)</td>
                  <td className="px-4 py-3 text-muted-foreground">id, cart_id, buyer_id, discount_code</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RecoveryResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Dispatches recovery sequence with dynamic discount code</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createLoyaltyTier(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, min_points, multiplier, benefits</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;LoyaltyTier&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Defines programmatic reward tier with perks</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">validateGeoPromotion(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">promo_code, country_code, postal_code</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;GeoValidation&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Verifies promotion eligibility against geographic constraints</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createAffiliate(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, contact_email, commission_rate_pct</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Affiliate&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Registers external partner with commission rate ledger</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 6. Data Reference */}
        <section id="data-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">DataClient &amp; CDC Lakehouse</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">createEtlPipeline(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">source_connection, target_warehouse, replication_mode</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Pipeline&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Configures Zero-ETL Debezium pipeline into ClickHouse</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createSchema(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">entity_name, fields, compatibility_mode</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Schema&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Registers entity schema with backward-compatibility checks</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">exportParquet(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">dataset, compression</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ExportResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Streams snappy-compressed columnar Parquet files to lakehouse</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">runDataQualityScan(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">target_dataset, assertions</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ScanReport&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Executes automated data quality validation rules</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 7. Infrastructure Reference */}
        <section id="infra-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">InfrastructureClient &amp; SRE</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">createFunction(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, runtime, code_bundle_url, memory_mb</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ComputeFunction&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Deploys serverless edge compute function</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createWarehouse(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, cluster_size, auto_suspend_minutes</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;VirtualWarehouse&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Provisions isolated OLAP query compute cluster</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">getOutboxMetrics()</td>
                  <td className="px-4 py-3 text-muted-foreground">none</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;OutboxMetrics&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Returns transactional outbox relay queue lag and rate</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">triggerEdgeSync(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">edge_node_id, sync_target, direction</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;SyncResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Triggers multi-region database state replication</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">ingestErpInventory(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">source_system, batch_id, records</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;IngestReport&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Bulk ingests ERP warehouse stock updates (SAP/NetSuite)</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 8. Security Reference */}
        <section id="security-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">SecurityClient &amp; Vault</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">tokenize(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">data, ttl_seconds, token_type</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;VaultToken&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Stores sensitive PII/tax data in ephemeral KMS vault</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createEncryptionColumn(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">table, column, algorithm</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;EncryptionConfig&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Enables transparent column envelope encryption (AES-256-GCM)</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">triggerMaskingJob(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">table_name, column_name, masking_rule</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;MaskingJob&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Masks sensitive fields for non-privileged developer environments</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">resolveIdentity(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">primary_identifier, identity_type, traits</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;IdentityProfile&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Resolves multi-channel unified buyer profile across devices</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createResidencyPolicy(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">region, allowed_jurisdictions, is_enforced</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;ResidencyPolicy&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Restricts DB read/write locations for GDPR/sovereignty compliance</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 9. Analytics Reference */}
        <section id="analytics-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">AnalyticsClient &amp; OLAP</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">createCube(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">name, dimensions, measures</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;Cube&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Defines multi-dimensional OLAP aggregation hypercube</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">executeCostAwareQuery(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">query, max_cost_usd, prefer_cached</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;QueryResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Executes SQL query bounded by budget ceiling</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">executeCleanRoomQuery(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">query, allowed_parties, differential_privacy_epsilon</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;CleanRoomResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Runs differential-privacy analytical query</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">getActiveCartsStream()</td>
                  <td className="px-4 py-3 text-muted-foreground">none</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;StreamStats&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Streams live checkout activity across all tenant storefronts</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 10. RFQ Reference */}
        <section id="rfq-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">RfqClient &amp; Bidding</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">create(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">buyer_id, items, delivery_deadline</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RfqRequest&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Creates new RFQ draft specification</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">submit(id, req)</td>
                  <td className="px-4 py-3 text-muted-foreground">id, reason</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RfqRequest&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Transitions RFQ state to SUBMITTED for supplier bids</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">createQuote(id, req)</td>
                  <td className="px-4 py-3 text-muted-foreground">id, supplier_id, quoted_total, line_items</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RfqQuote&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Submits vendor commercial bid against RFQ</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">acceptQuote(quoteId, req)</td>
                  <td className="px-4 py-3 text-muted-foreground">quoteId, reason</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RfqQuote&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Accepts quote, locks pricing, and transitions to order</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">getAuditLog(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RfqAuditLog[]&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Retrieves cryptographic audit trail of all bid actions</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 11. Webhooks Reference */}
        <section id="webhooks-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">WebhookClient &amp; Subscriptions</h2>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Method</th>
                  <th className="px-4 py-3 font-semibold">Parameters</th>
                  <th className="px-4 py-3 font-semibold">Return Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">create(req)</td>
                  <td className="px-4 py-3 text-muted-foreground">url, events, secret</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;WebhookSubscription&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Registers durable subscription for domain events</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">testDelivery(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;DeliveryResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Sends ping probe to verify endpoint availability &amp; latency</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">triggerRedelivery(id)</td>
                  <td className="px-4 py-3 text-muted-foreground">id: string</td>
                  <td className="px-4 py-3 text-sky-400">Promise&lt;RedeliveryResult&gt;</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Replays failed events from Dead Letter Queue (DLQ)</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 12. Specialized Reference */}
        <section id="specialized-reference" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Specialized Service Clients</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Point-to-point microservice clients for high-frequency or isolated operational tasks:
          </p>
          <div className="overflow-x-auto mb-6">
            <table className="min-w-[700px] w-full text-sm text-left border border-border/60 rounded-lg">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Client</th>
                  <th className="px-4 py-3 font-semibold">Methods</th>
                  <th className="px-4 py-3 font-semibold">Target Service</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">fabric.orders</td>
                  <td className="px-4 py-3 text-muted-foreground">getHistory(), getTrace(), scheduleReplenishment(), sendApprovalNudge()</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Order Service (Port 3005)</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">fabric.inventory</td>
                  <td className="px-4 py-3 text-muted-foreground">getHistory(), getForecast()</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Inventory Management (Port 3006)</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">fabric.support</td>
                  <td className="px-4 py-3 text-muted-foreground">triageTicket(), createSupportCategory(), listSupportCategories(), getTriageAnalytics()</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">AI Support Sidecar (Port 8000)</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">fabric.sales</td>
                  <td className="px-4 py-3 text-muted-foreground">scoreLead()</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">CRM Scoring Engine</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* Error Conventions */}
        <section id="error-conventions" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Error Classes &amp; Network Protocol</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every response with HTTP status ≥ 400 is parsed and thrown as a subclass of <code>FabricError</code>:
          </p>

          <DocsCodeBlock 
            language="typescript"
            filename="errors.ts"
            code={`export class FabricError extends Error {
  public status: number;
  public code: string;
  public details?: any;
  public requestId?: string;
}

export class AuthenticationError extends FabricError { status = 401; }
export class PermissionDeniedError extends FabricError { status = 403; }
export class NotFoundError extends FabricError { status = 404; }
export class ConflictError extends FabricError { status = 409; }
export class RateLimitError extends FabricError { 
  status = 429; 
  public retryAfterSeconds: number;
}
export class ServerError extends FabricError { status = 500; }`}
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
