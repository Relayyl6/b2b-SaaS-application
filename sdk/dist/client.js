"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.GrowthClient = exports.InfrastructureClient = exports.CleanRoomClient = exports.MonitoringClient = exports.SystemClient = exports.BillingClient = exports.IdentityClient = exports.SagasClient = exports.EtlClient = exports.StreamsClient = exports.TransactionsClient = exports.QuotasClient = exports.SchemaClient = exports.DataLakeClient = exports.FinanceClient = exports.VaultClient = exports.ReportsClient = exports.CrmClient = exports.IngestClient = exports.AccountsClient = exports.SegmentsClient = exports.OrdersClient = exports.ComputeClient = exports.FederationClient = exports.SecurityClient = exports.DataQualityClient = exports.ComplianceClient = exports.DataClient = exports.EventsClient = exports.MlClient = exports.WarehouseClient = exports.ExportsClient = exports.DashboardsClient = exports.InventoryClient = exports.AnalyticsClient = exports.TaxClient = exports.SearchClient = exports.IotClient = exports.FraudClient = exports.PricingClient = exports.ContractsClient = exports.ProcurementClient = exports.SalesClient = exports.InsightsClient = exports.CatalogClient = exports.DigitalTwinClient = exports.EdgeClient = exports.CustomersClient = exports.VoiceClient = exports.AiClient = void 0;
exports.RolesClient = exports.FeaturesClient = exports.StorefrontClient = exports.LedgerClient = exports.MarketplaceClient = exports.CartClient = exports.OpsClient = exports.CartsClient = exports.SiemClient = exports.TenantClient = exports.AuthClient = exports.TranslationsClient = exports.UsersClient = exports.RfqClient = exports.SlaClient = exports.SuppliersClient = exports.BroadcastsClient = exports.ApprovalsClient = exports.TenantsClient = exports.SmsClient = exports.DevicesClient = exports.FirehoseClient = exports.IntegrationsClient = exports.OrganizationsClient = exports.LocalizationClient = exports.SequencesClient = exports.PreferencesClient = exports.AuditClient = exports.VendorsClient = exports.AlertsClient = exports.WorkflowsClient = exports.PushClient = exports.WebhooksClient = exports.TemplatesClient = exports.EmailsClient = exports.WebsocketsClient = exports.NotificationsClient = exports.LoyaltyClient = exports.MarketingClient = exports.RecommendationsClient = exports.AffiliatesClient = exports.CdpClient = exports.PromotionsClient = exports.CommissionsClient = exports.SurveysClient = exports.SubscriptionsClient = exports.AbmClient = exports.RepsClient = exports.QuotesClient = exports.CampaignsClient = void 0;
exports.B2BClient = exports.M2mClient = exports.PlatformClient = exports.DataSharingClient = exports.DelegationClient = exports.ApiKeysClient = exports.SsoClient = void 0;
const api_1 = require("./api");
class AiClient {
    constructor(client) {
        this.client = client;
    }
    async semanticSearch(req) {
        return this.client.request('POST', '/api/v1/ai/search', req);
    }
    async getDynamicPrice(req) {
        return this.client.request('POST', '/api/v1/ai/pricing', req);
    }
    async getInventoryForecast(req) {
        return this.client.request('POST', '/api/v1/ai/inventory-forecast', req);
    }
    async sendChatMessage(req) {
        return this.client.request('POST', '/api/v1/ai/chat', req);
    }
    async spawnProcurementAgent(req) {
        return this.client.request('POST', '/api/v1/ai/procurement-agent', req);
    }
    async evaluateFraudRisk(req) {
        return this.client.request('POST', '/api/v1/ai/fraud-check', req);
    }
    async parseDocument(req) {
        return this.client.request('POST', '/api/v1/ai/document-parse', req);
    }
    async generateProductCopy(req) {
        return this.client.request('POST', '/api/v1/ai/generate-description', req);
    }
    async getDemandForecast(req) {
        return this.client.request('POST', '/api/v1/ai/demand-forecast', req);
    }
    async getChurnRisk(req) {
        return this.client.request('POST', '/api/v1/ai/churn-risk', req);
    }
    async analyzeContract(req) {
        return this.client.request('POST', '/api/v1/ai/contract-analysis', req);
    }
    async scoreImageQuality(req) {
        return this.client.request('POST', '/api/v1/ai/image-score', req);
    }
    async getRecommendations(req) {
        return this.client.request('POST', '/api/v1/ai/recommend', req);
    }
    async extractOrderFromEmail(req) {
        return this.client.request('POST', '/api/v1/ai/extract-email-order', req);
    }
    async analyzeSentiment(req) {
        return this.client.request('POST', '/api/v1/ai/analyze-sentiment', req);
    }
    async evaluateSupplierRisk(req) {
        return this.client.request('POST', '/api/v1/ai/supplier-risk', req);
    }
    async classifyTaxCode(req) {
        return this.client.request('POST', '/api/v1/ai/tax-classify', req);
    }
    async chatWithSalesAgent(req) {
        return this.client.request('POST', '/api/v1/ai/conversational-search', req);
    }
    async detectDefects(req) {
        return this.client.request('POST', '/api/v1/ai/defect-detect', req);
    }
    async getExperimentVariant(req) {
        return this.client.request('POST', '/api/v1/ai/ab-test-route', req);
    }
    async deploySwarm(req) {
        return this.client.request('POST', '/api/v3/ai/swarm/deploy', req);
    }
    async participateInFederatedLearning(req) {
        return this.client.request('POST', '/api/v3/ai/federated/submit-gradients', req);
    }
    async getVendorMatches(req) {
        return this.client.request('GET', '/api/v1/marketplace/matchmaking/b_992', req);
    }
}
exports.AiClient = AiClient;
class VoiceClient {
    constructor(client) {
        this.client = client;
    }
    async streamCommands(req) {
        return this.client.request('POST', '/api/v1/ai/pricing/competitor-match', req);
    }
}
exports.VoiceClient = VoiceClient;
class CustomersClient {
    constructor(client) {
        this.client = client;
    }
    async recalculateSegments(req) {
        return this.client.request('POST', '/api/v1/ai/customers/segment', req);
    }
}
exports.CustomersClient = CustomersClient;
class EdgeClient {
    constructor(client) {
        this.client = client;
    }
    async loadModel(req) {
        return this.client.request('POST', '/api/v3/ai/edge/model-sync', req);
    }
    async syncOfflineMutations(req) {
        return this.client.request('POST', '/api/v1/edge/sync', req);
    }
}
exports.EdgeClient = EdgeClient;
class DigitalTwinClient {
    constructor(client) {
        this.client = client;
    }
    async runSimulation(req) {
        return this.client.request('POST', '/api/v3/digital-twin/simulate', req);
    }
}
exports.DigitalTwinClient = DigitalTwinClient;
class CatalogClient {
    constructor(client) {
        this.client = client;
    }
    async generate3DAsset(req) {
        return this.client.request('POST', '/api/v3/catalog/neural-render', req);
    }
    async autoTagImage(req) {
        return this.client.request('POST', '/api/v3/catalog/auto-tag', req);
    }
    async semanticSearch(req) {
        return this.client.request('POST', '/api/v1/catalog/search', req);
    }
    async configurePartitioning(req) {
        return this.client.request('POST', '/api/v1/catalog/partition-strategy', req);
    }
    async getCrossSells(req) {
        return this.client.request('POST', '/api/v1/catalog/cross-sells', req);
    }
    async buildPersonalizedIndex(req) {
        return this.client.request('POST', '/api/v1/catalog/personalized-index', req);
    }
    async createSku(req) {
        return this.client.request('POST', '/api/v1/catalog/skus', req);
    }
    async generateTags(req) {
        return this.client.request('POST', '/api/v1/catalog/smart-tags', req);
    }
    async getCategoryTree(req) {
        return this.client.request('GET', '/api/v1/catalog/categories/tree', req);
    }
    async generateVariants(req) {
        return this.client.request('POST', '/api/v1/catalog/variants/generate', req);
    }
    async validateBulkOrder(req) {
        return this.client.request('POST', '/api/v1/catalog/validate-bulk', req);
    }
    async normalizeSupplierData(req) {
        return this.client.request('POST', '/api/v1/catalog/normalize', req);
    }
    async createBundle(req) {
        return this.client.request('POST', '/api/v1/catalog/bundles', req);
    }
    async syndicateProduct(req) {
        return this.client.request('POST', '/api/v1/catalog/syndicate', req);
    }
    async optimizeSeo(req) {
        return this.client.request('POST', '/api/v1/catalog/seo/optimize', req);
    }
    async transitionLifecycle(req) {
        return this.client.request('POST', '/api/v1/catalog/lifecycle/transition', req);
    }
    async requestTranslation(req) {
        return this.client.request('POST', '/api/v1/catalog/translate', req);
    }
    async getRelatedProducts(req) {
        return this.client.request('GET', '/api/v1/catalog/relationships/:sku', req);
    }
    async validateSpecs(req) {
        return this.client.request('POST', '/api/v1/catalog/templates/validate', req);
    }
    async publishVersion(req) {
        return this.client.request('POST', '/api/v1/catalog/versions/publish', req);
    }
    async getBundleAvailability(req) {
        return this.client.request('GET', '/api/v1/catalog/bundles/rack-kit-01/availability', req);
    }
    async convertUom(req) {
        return this.client.request('POST', '/api/v1/catalog/uom/convert', req);
    }
    async uploadImage(req) {
        return this.client.request('POST', '/api/v1/catalog/images/upload', req);
    }
    async vectorSearch(req) {
        return this.client.request('GET', '/api/v1/catalog/search/suggest?q=long+bendy+pipe', req);
    }
    async getRelationships(req) {
        return this.client.request('GET', '/api/v1/catalog/products/PUMP-X/relationships?type=requires', req);
    }
    async evaluateMoq(req) {
        return this.client.request('POST', '/api/v1/catalog/rules/moq/evaluate', req);
    }
    async setVisibilityRule(req) {
        return this.client.request('POST', '/api/v1/catalog/visibility/rules', req);
    }
    async uploadBulkCsv(req) {
        return this.client.request('POST', '/api/v1/marketplace/catalog/upload', req);
    }
}
exports.CatalogClient = CatalogClient;
class InsightsClient {
    constructor(client) {
        this.client = client;
    }
    async getCrossSellOpportunities(req) {
        return this.client.request('GET', '/api/v3/insights/relationships/opportunities?company_id=comp_x99', req);
    }
    async getBenchmark(req) {
        return this.client.request('POST', '/api/v1/insights/benchmark', req);
    }
}
exports.InsightsClient = InsightsClient;
class SalesClient {
    constructor(client) {
        this.client = client;
    }
    async parseRFP(req) {
        return this.client.request('POST', '/api/v3/sales/rfp/parse', req);
    }
}
exports.SalesClient = SalesClient;
class ProcurementClient {
    constructor(client) {
        this.client = client;
    }
    async configureBot(req) {
        return this.client.request('POST', '/api/v3/procurement/bots/configure', req);
    }
}
exports.ProcurementClient = ProcurementClient;
class ContractsClient {
    constructor(client) {
        this.client = client;
    }
    async submitRedlines(req) {
        return this.client.request('POST', '/api/v3/contracts/negotiate', req);
    }
    async getSkuPrice(req) {
        return this.client.request('GET', '/api/v1/growth/contracts/price?account_id=uuid&sku=string', req);
    }
}
exports.ContractsClient = ContractsClient;
class PricingClient {
    constructor(client) {
        this.client = client;
    }
    async getDynamicQuote(req) {
        return this.client.request('GET', '/api/v3/pricing/dynamic?sku=STEEL-01&buyer_id=b_99', req);
    }
    async evaluateCartDiscounts(req) {
        return this.client.request('POST', '/api/v1/growth/pricing/evaluate', req);
    }
    async getDynamicPrice(req) {
        return this.client.request('GET', '/api/v1/growth/pricing/dynamic?sku=string', req);
    }
    async createVolumeRule(req) {
        return this.client.request('POST', '/api/v1/pricing/volume-rules', req);
    }
    async evaluateCart(req) {
        return this.client.request('POST', '/api/v1/pricing/evaluate', req);
    }
    async syncPricelists(req) {
        return this.client.request('POST', '/api/v1/pricing/pricelists/sync', req);
    }
    async getVolumeTiers(req) {
        return this.client.request('GET', '/api/v1/pricing/tiers/:sku', req);
    }
    async getSuggestions(req) {
        return this.client.request('GET', '/api/v1/pricing/suggestions?sku=WIDGET-X', req);
    }
}
exports.PricingClient = PricingClient;
class FraudClient {
    constructor(client) {
        this.client = client;
    }
    async evaluateTransaction(req) {
        return this.client.request('POST', '/api/v3/fraud/evaluate', req);
    }
    async getRealTimeFeatures(req) {
        return this.client.request('GET', '/api/v1/fraud/features', req);
    }
}
exports.FraudClient = FraudClient;
class IotClient {
    constructor(client) {
        this.client = client;
    }
    async logTelemetry(req) {
        return this.client.request('POST', '/api/v3/iot/telemetry', req);
    }
}
exports.IotClient = IotClient;
class SearchClient {
    constructor(client) {
        this.client = client;
    }
    async semanticSearch(req) {
        return this.client.request('GET', '/api/v3/search/semantic?query=durable+waterproof+joint', req);
    }
}
exports.SearchClient = SearchClient;
class TaxClient {
    constructor(client) {
        this.client = client;
    }
    async calculate(req) {
        return this.client.request('POST', '/api/v3/tax/calculate', req);
    }
}
exports.TaxClient = TaxClient;
class AnalyticsClient {
    constructor(client) {
        this.client = client;
    }
    async triggerSync(req) {
        return this.client.request('POST', '/api/v1/analytics/sync', req);
    }
    async runAdhocQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/query', req);
    }
    async createTransformation(req) {
        return this.client.request('POST', '/api/v1/analytics/transformations', req);
    }
    async defineCube(req) {
        return this.client.request('POST', '/api/v1/analytics/cubes', req);
    }
    async executeQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/query', req);
    }
    async detectAnomalies(req) {
        return this.client.request('POST', '/api/v1/analytics/anomaly-detection', req);
    }
    async queryWithCostAwareness(req) {
        return this.client.request('POST', '/api/v1/analytics/query', req);
    }
    async queryView(req) {
        return this.client.request('GET', '/api/v1/analytics/views/sales-summary', req);
    }
    async getAnomalies(req) {
        return this.client.request('GET', '/api/v1/anomalies/gmv', req);
    }
    async streamMargins(req) {
        return this.client.request('GET', '/api/v1/analytics/pricing-margins', req);
    }
    async getReport(req) {
        return this.client.request('POST', '/api/v1/data/cache-predict', req);
    }
    async executeZeroCopyQuery(req) {
        return this.client.request('GET', '/api/v1/analytics/query', req);
    }
    async getAccountCLV(req) {
        return this.client.request('GET', '/api/v1/growth/analytics/clv?account_id=uuid', req);
    }
    async getRetentionMatrix(req) {
        return this.client.request('GET', '/api/v1/growth/analytics/retention?cohort_month=2024-01', req);
    }
    async trackQuoteConversion(req) {
        return this.client.request('POST', '/api/v1/analytics/quote-conversions', req);
    }
    async generateRfmClusters(req) {
        return this.client.request('POST', '/api/v1/analytics/rfm-clusters', req);
    }
    async trackLtvCohort(req) {
        return this.client.request('POST', '/api/v1/analytics/ltv-cohorts', req);
    }
}
exports.AnalyticsClient = AnalyticsClient;
class InventoryClient {
    constructor(client) {
        this.client = client;
    }
    async getHistory(req) {
        return this.client.request('POST', '/api/v1/inventory/history', req);
    }
    async getForecast(req) {
        return this.client.request('GET', '/api/v1/inventory/forecast', req);
    }
    async lockStock(req) {
        return this.client.request('POST', '/api/v1/inventory/lock', req);
    }
    async ingestFromUrl(req) {
        return this.client.request('POST', '/api/v1/inventory/ingest', req);
    }
    async getPredictiveAlerts(req) {
        return this.client.request('GET', '/api/v1/inventory/alerts', req);
    }
    async getSnapshot(req) {
        return this.client.request('GET', '/api/v1/inventory/snapshots', req);
    }
    async allocateBackorder(req) {
        return this.client.request('POST', '/api/v1/inventory/backorders/allocate', req);
    }
    async reserveStock(req) {
        return this.client.request('POST', '/api/v1/inventory/allocate', req);
    }
    async calculateRouting(req) {
        return this.client.request('POST', '/api/v1/inventory/route', req);
    }
    async getAvailability(req) {
        return this.client.request('GET', '/api/v1/inventory/availability/WIDGET-01', req);
    }
    async receiveLot(req) {
        return this.client.request('POST', '/api/v1/inventory/lots/receive', req);
    }
    async updateSupplierStock(req) {
        return this.client.request('POST', '/api/v1/inventory/dropship/sync', req);
    }
    async dispatchSerialNumber(req) {
        return this.client.request('POST', '/api/v1/inventory/serial/dispatch', req);
    }
}
exports.InventoryClient = InventoryClient;
class DashboardsClient {
    constructor(client) {
        this.client = client;
    }
    async subscribeLive(req) {
        return this.client.request('POST', '/api/v1/dashboards/subscribe', req);
    }
}
exports.DashboardsClient = DashboardsClient;
class ExportsClient {
    constructor(client) {
        this.client = client;
    }
    async startFlightStream(req) {
        return this.client.request('POST', '/api/v1/exports/flight', req);
    }
    async toParquet(req) {
        return this.client.request('POST', '/api/v1/exports/parquet', req);
    }
}
exports.ExportsClient = ExportsClient;
class WarehouseClient {
    constructor(client) {
        this.client = client;
    }
    async provision(req) {
        return this.client.request('POST', '/api/v1/warehouse/provision', req);
    }
}
exports.WarehouseClient = WarehouseClient;
class MlClient {
    constructor(client) {
        this.client = client;
    }
    async getFeatures(req) {
        return this.client.request('POST', '/api/v1/ml/features', req);
    }
}
exports.MlClient = MlClient;
class EventsClient {
    constructor(client) {
        this.client = client;
    }
    async registerSchema(req) {
        return this.client.request('POST', '/api/v1/events/schema', req);
    }
    async ingest(req) {
        return this.client.request('POST', '/api/v1/events/ingest', req);
    }
}
exports.EventsClient = EventsClient;
class DataClient {
    constructor(client) {
        this.client = client;
    }
    async traceLineage(req) {
        return this.client.request('POST', '/api/v1/data/lineage', req);
    }
    async ingestEvents(req) {
        return this.client.request('POST', '/api/v1/events/ingest', req);
    }
    async startCleansingJob(req) {
        return this.client.request('POST', '/api/v1/data/cleanse', req);
    }
    async getPerformanceInsights(req) {
        return this.client.request('GET', '/api/v1/db/tuning-recommendations', req);
    }
    async checkReplicationLag(req) {
        return this.client.request('POST', '/api/v1/replication/sync', req);
    }
    async downloadArrowStream(req) {
        return this.client.request('GET', '/api/v1/data/invoices.parquet', req);
    }
    async getCDCStatus(req) {
        return this.client.request('GET', '/api/v1/cdc/status', req);
    }
    async executeFederatedQuery(req) {
        return this.client.request('POST', '/api/v1/data/federated-query', req);
    }
    async setETLRoutingRule(req) {
        return this.client.request('PUT', '/api/v1/etl/routing-rules', req);
    }
    async deployAggregationView(req) {
        return this.client.request('POST', '/api/v1/views/deploy', req);
    }
    async setResidencyPolicy(req) {
        return this.client.request('POST', '/api/v1/residency/policies', req);
    }
    async tokenizePayload(req) {
        return this.client.request('POST', '/api/v1/data/tokenize', req);
    }
    async triggerArchival(req) {
        return this.client.request('POST', '/api/v1/data/archive', req);
    }
    async getLineage(req) {
        return this.client.request('GET', '/api/v1/data/lineage/{target_field}', req);
    }
}
exports.DataClient = DataClient;
class ComplianceClient {
    constructor(client) {
        this.client = client;
    }
    async setRetentionPolicy(req) {
        return this.client.request('POST', '/api/v1/compliance/retention', req);
    }
    async runDiscovery(req) {
        return this.client.request('POST', '/api/v1/compliance/mask', req);
    }
}
exports.ComplianceClient = ComplianceClient;
class DataQualityClient {
    constructor(client) {
        this.client = client;
    }
    async startScan(req) {
        return this.client.request('POST', '/api/v1/data-quality/scan', req);
    }
}
exports.DataQualityClient = DataQualityClient;
class SecurityClient {
    constructor(client) {
        this.client = client;
    }
    async encryptColumn(req) {
        return this.client.request('POST', '/api/v1/security/encryption/columns', req);
    }
    async initiatePqcSession(req) {
        return this.client.request('POST', '/api/v1/security/pqc-negotiation', req);
    }
    async getSriHash(req) {
        return this.client.request('POST', '/api/v1/security/sri-hashes', req);
    }
    async addCorsOrigin(req) {
        return this.client.request('POST', '/api/v1/security/cors-origins', req);
    }
    async updateHstsPolicy(req) {
        return this.client.request('POST', '/api/v1/security/hsts-policies', req);
    }
    async addEgressDomain(req) {
        return this.client.request('POST', '/api/v1/security/egress-allowlist', req);
    }
    async resolveExportAnomaly(req) {
        return this.client.request('POST', '/api/v1/security/export-anomalies/resolve', req);
    }
    async verifyAuditLog(req) {
        return this.client.request('POST', '/api/v1/security/audit-ledger/verify', req);
    }
    async updateIamBoundary(req) {
        return this.client.request('POST', '/api/v1/security/iam-boundaries', req);
    }
    async generatePresignedUrl(req) {
        return this.client.request('POST', '/api/v1/security/presigned-urls', req);
    }
    async addPiiMaskingRule(req) {
        return this.client.request('POST', '/api/v1/security/pii-masking-rules', req);
    }
    async verifyEnclaveAttestation(req) {
        return this.client.request('POST', '/api/v1/security/enclave-attestation', req);
    }
    async logCryptoMetric(req) {
        return this.client.request('POST', '/api/v1/security/crypto-metrics', req);
    }
    async generateWsTicket(req) {
        return this.client.request('POST', '/api/v1/security/ws-tickets', req);
    }
    async addMtlsPin(req) {
        return this.client.request('POST', '/api/v1/security/mtls-pins', req);
    }
    async getComplianceStatus(req) {
        return this.client.request('GET', '/api/v1/security/compliance-status', req);
    }
    async tagDataClassification(req) {
        return this.client.request('POST', '/api/v1/security/data-classification', req);
    }
    async assessVendorRisk(req) {
        return this.client.request('POST', '/api/v1/security/vendor-risk', req);
    }
    async getTenantScore(req) {
        return this.client.request('GET', '/api/v1/security/tenant-score', req);
    }
    async revokeEmployeeAccess(req) {
        return this.client.request('POST', '/api/v1/security/access-revocation', req);
    }
    async rotateServiceAccount(req) {
        return this.client.request('POST', '/api/v1/security/service-accounts/rotate', req);
    }
    async getDbAuditLogs(req) {
        return this.client.request('GET', '/api/v1/security/db-audit-logs', req);
    }
    async getVerificationReport(req) {
        return this.client.request('GET', '/api/v1/security/formal-verification', req);
    }
    async acknowledgeEbpfAlert(req) {
        return this.client.request('POST', '/api/v1/security/ebpf-alerts/acknowledge', req);
    }
    async submitKeyShare(req) {
        return this.client.request('POST', '/api/v1/security/key-ceremony/submit-share', req);
    }
    async requestMpcSignature(req) {
        return this.client.request('POST', '/api/v1/security/mpc-sign', req);
    }
    async getDashboardMetrics(req) {
        return this.client.request('GET', '/api/v1/security/dashboard/metrics', req);
    }
    async getLockoutEvents(req) {
        return this.client.request('GET', '/api/v1/auth/security-events', req);
    }
}
exports.SecurityClient = SecurityClient;
class FederationClient {
    constructor(client) {
        this.client = client;
    }
    async runQuery(req) {
        return this.client.request('POST', '/api/v1/federation/query', req);
    }
}
exports.FederationClient = FederationClient;
class ComputeClient {
    constructor(client) {
        this.client = client;
    }
    async deployFunction(req) {
        return this.client.request('POST', '/api/v1/compute/functions', req);
    }
}
exports.ComputeClient = ComputeClient;
class OrdersClient {
    constructor(client) {
        this.client = client;
    }
    async getTrace(req) {
        return this.client.request('GET', '/api/v1/orders/ORD-123/trace', req);
    }
    async getHistory(req) {
        return this.client.request('GET', '/api/v1/orders/{id}/history', req);
    }
    async scheduleReplenishment(req) {
        return this.client.request('POST', '/api/v1/orders/replenishments', req);
    }
    async sendApprovalNudge(req) {
        return this.client.request('POST', '/api/v1/orders/approval-nudges', req);
    }
    async updateStatus(req) {
        return this.client.request('PATCH', '/api/v1/orders/ord_123/status', req);
    }
}
exports.OrdersClient = OrdersClient;
class SegmentsClient {
    constructor(client) {
        this.client = client;
    }
    async evaluateCustomer(req) {
        return this.client.request('POST', '/api/v1/segments/evaluate', req);
    }
    async buildClickstream(req) {
        return this.client.request('POST', '/api/v1/segments/clickstream', req);
    }
}
exports.SegmentsClient = SegmentsClient;
class AccountsClient {
    constructor(client) {
        this.client = client;
    }
    async getHierarchy(req) {
        return this.client.request('POST', '/api/v1/accounts/hierarchy', req);
    }
    async getHierarchySpend(req) {
        return this.client.request('GET', '/api/v1/growth/accounts/hierarchy-spend?parent_id=uuid', req);
    }
    async getActivityFeed(req) {
        return this.client.request('GET', '/api/v1/growth/accounts/feed?account_id=uuid', req);
    }
    async updatePreferences(req) {
        return this.client.request('PUT', '/api/v1/growth/accounts/preferences', req);
    }
    async createBranch(req) {
        return this.client.request('POST', '/api/v1/accounts', req);
    }
}
exports.AccountsClient = AccountsClient;
class IngestClient {
    constructor(client) {
        this.client = client;
    }
    async syncErp(req) {
        return this.client.request('POST', '/api/v1/ingest/erp/inventory', req);
    }
}
exports.IngestClient = IngestClient;
class CrmClient {
    constructor(client) {
        this.client = client;
    }
    async scoreLead(req) {
        return this.client.request('POST', '/api/v1/crm/leads/score', req);
    }
    async predictChurn(req) {
        return this.client.request('POST', '/api/v1/crm/churn-predictions', req);
    }
    async triggerCartRecovery(req) {
        return this.client.request('POST', '/api/v1/crm/cart-recovery', req);
    }
    async calculateLeadScore(req) {
        return this.client.request('POST', '/api/v1/crm/lead-scores', req);
    }
    async setupContractAlert(req) {
        return this.client.request('POST', '/api/v1/crm/contract-alerts', req);
    }
    async adjustNetTerms(req) {
        return this.client.request('POST', '/api/v1/crm/net-terms', req);
    }
    async triggerSync(req) {
        return this.client.request('POST', '/api/v1/crm/sync', req);
    }
    async analyzeCsat(req) {
        return this.client.request('POST', '/api/v1/crm/csat-sentiment', req);
    }
    async issueWalletCredit(req) {
        return this.client.request('POST', '/api/v1/crm/wallet-credit', req);
    }
}
exports.CrmClient = CrmClient;
class ReportsClient {
    constructor(client) {
        this.client = client;
    }
    async generate(req) {
        return this.client.request('POST', '/api/v1/reports/generate', req);
    }
}
exports.ReportsClient = ReportsClient;
class VaultClient {
    constructor(client) {
        this.client = client;
    }
    async tokenize(req) {
        return this.client.request('POST', '/api/v1/vault/tokenize', req);
    }
}
exports.VaultClient = VaultClient;
class FinanceClient {
    constructor(client) {
        this.client = client;
    }
    async recordLedgerEntry(req) {
        return this.client.request('POST', '/api/v1/finance/ledger/entry', req);
    }
}
exports.FinanceClient = FinanceClient;
class DataLakeClient {
    constructor(client) {
        this.client = client;
    }
    async scheduleExport(req) {
        return this.client.request('POST', '/api/v1/datalake/export', req);
    }
}
exports.DataLakeClient = DataLakeClient;
class SchemaClient {
    constructor(client) {
        this.client = client;
    }
    async getInferred(req) {
        return this.client.request('POST', '/api/v1/schema/infer', req);
    }
    async addField(req) {
        return this.client.request('POST', '/api/v1/schema/evolve', req);
    }
}
exports.SchemaClient = SchemaClient;
class QuotasClient {
    constructor(client) {
        this.client = client;
    }
    async checkStatus(req) {
        return this.client.request('GET', '/api/v1/quotas/current', req);
    }
}
exports.QuotasClient = QuotasClient;
class TransactionsClient {
    constructor(client) {
        this.client = client;
    }
    async getAuditTrail(req) {
        return this.client.request('GET', '/api/v1/transactions/{id}/history', req);
    }
}
exports.TransactionsClient = TransactionsClient;
class StreamsClient {
    constructor(client) {
        this.client = client;
    }
    async subscribeCarts(req) {
        return this.client.request('GET', '/api/v1/streams/active-carts', req);
    }
}
exports.StreamsClient = StreamsClient;
class EtlClient {
    constructor(client) {
        this.client = client;
    }
    async executePipeline(req) {
        return this.client.request('POST', '/api/v1/etl/run', req);
    }
}
exports.EtlClient = EtlClient;
class SagasClient {
    constructor(client) {
        this.client = client;
    }
    async startCheckout(req) {
        return this.client.request('POST', '/api/v1/sagas/checkout', req);
    }
}
exports.SagasClient = SagasClient;
class IdentityClient {
    constructor(client) {
        this.client = client;
    }
    async resolveBuyer(req) {
        return this.client.request('POST', '/api/v1/identity/resolve', req);
    }
}
exports.IdentityClient = IdentityClient;
class BillingClient {
    constructor(client) {
        this.client = client;
    }
    async getUsageMetrics(req) {
        return this.client.request('GET', '/api/v1/billing/usage/{tenant_id}', req);
    }
    async createTransaction(req) {
        return this.client.request('POST', '/api/v1/billing/ledger/transactions', req);
    }
    async createChargeIdempotent(req) {
        return this.client.request('POST', '/api/v1/billing/charges/idempotent', req);
    }
    async trackUsageEvent(req) {
        return this.client.request('POST', '/api/v1/billing/metering/events', req);
    }
    async splitPayment(req) {
        return this.client.request('POST', '/api/v1/billing/settlements/split', req);
    }
    async calculateTotal(req) {
        return this.client.request('POST', '/api/v1/billing/calculations/fixed', req);
    }
    async appendFinancialEvent(req) {
        return this.client.request('POST', '/api/v1/billing/events/append', req);
    }
    async dispatchWebhook(req) {
        return this.client.request('POST', '/api/v1/billing/webhooks/dispatch', req);
    }
    async calculateTax(req) {
        return this.client.request('POST', '/api/v1/billing/tax/calculate', req);
    }
    async withdrawFunds(req) {
        return this.client.request('POST', '/api/v1/billing/wallets/withdraw', req);
    }
    async convertCurrency(req) {
        return this.client.request('POST', '/api/v1/billing/fx/convert', req);
    }
    async issueVirtualIban(req) {
        return this.client.request('POST', '/api/v1/billing/ibans/issue', req);
    }
    async configurePricingPlan(req) {
        return this.client.request('POST', '/api/v1/billing/plans/configure', req);
    }
    async evaluateRisk(req) {
        return this.client.request('POST', '/api/v1/billing/risk/evaluate', req);
    }
    async logAuditAction(req) {
        return this.client.request('POST', '/api/v1/billing/audit/log', req);
    }
    async routePayment(req) {
        return this.client.request('POST', '/api/v1/billing/payments/route', req);
    }
    async submitDisputeEvidence(req) {
        return this.client.request('POST', '/api/v1/billing/disputes/handle', req);
    }
    async retryPayment(req) {
        return this.client.request('POST', '/api/v1/billing/dunning/retry', req);
    }
    async releaseEscrow(req) {
        return this.client.request('POST', '/api/v1/billing/escrow/release', req);
    }
    async executeCustomRule(req) {
        return this.client.request('POST', '/api/v1/billing/rules/execute', req);
    }
    async triggerReconciliation(req) {
        return this.client.request('POST', '/api/v1/billing/reconciliation/trigger', req);
    }
    async upgradeSubscription(req) {
        return this.client.request('POST', '/api/v1/billing/subscriptions/upgrade', req);
    }
    async requestCapitalAdvance(req) {
        return this.client.request('POST', '/api/v1/billing/capital/advance', req);
    }
    async issueVirtualCard(req) {
        return this.client.request('POST', '/api/v1/billing/cards/issue', req);
    }
    async checkTaxNexus(req) {
        return this.client.request('POST', '/api/v1/billing/tax/nexus/check', req);
    }
    async startRefundSaga(req) {
        return this.client.request('POST', '/api/v1/billing/refunds/saga/start', req);
    }
    async generateInvoicePdf(req) {
        return this.client.request('POST', '/api/v1/billing/invoices/generate_pdf', req);
    }
    async recognizeRevenue(req) {
        return this.client.request('POST', '/api/v1/billing/revenue/recognize', req);
    }
    async generateTreasuryReport(req) {
        return this.client.request('POST', '/api/v1/billing/treasury/report', req);
    }
    async initiateAchTransfer(req) {
        return this.client.request('POST', '/api/v1/billing/ach/initiate', req);
    }
    async splitOrderInvoices(req) {
        return this.client.request('POST', '/api/v1/billing/orders/split', req);
    }
    async calculateHybridPricing(req) {
        return this.client.request('POST', '/api/v1/billing/pricing/hybrid', req);
    }
    async processCryptoPayout(req) {
        return this.client.request('POST', '/api/v1/billing/payouts/crypto', req);
    }
    async verifyAuditChain(req) {
        return this.client.request('POST', '/api/v1/billing/audit/chain', req);
    }
    async tokenizeInvoice(req) {
        return this.client.request('POST', '/api/v1/billing/rwa/tokenize', req);
    }
    async swapLiquidity(req) {
        return this.client.request('POST', '/api/v1/billing/amm/swap', req);
    }
    async placeTradingOrder(req) {
        return this.client.request('POST', '/api/v1/billing/trading/order', req);
    }
    async optimizeTreasuryYield(req) {
        return this.client.request('POST', '/api/v1/billing/treasury/optimize', req);
    }
    async quoteInsurance(req) {
        return this.client.request('POST', '/api/v1/billing/insurance/quote', req);
    }
    async verifyCreditProof(req) {
        return this.client.request('POST', '/api/v1/billing/zkp/verify', req);
    }
    async signPayrollBatch(req) {
        return this.client.request('POST', '/api/v1/billing/mpc/sign', req);
    }
}
exports.BillingClient = BillingClient;
class SystemClient {
    constructor(client) {
        this.client = client;
    }
    async getOutboxMetrics(req) {
        return this.client.request('GET', '/api/v1/outbox/metrics', req);
    }
}
exports.SystemClient = SystemClient;
class MonitoringClient {
    constructor(client) {
        this.client = client;
    }
    async getActiveAnomalies(req) {
        return this.client.request('GET', '/api/v1/data/anomalies', req);
    }
}
exports.MonitoringClient = MonitoringClient;
class CleanRoomClient {
    constructor(client) {
        this.client = client;
    }
    async executeQuery(req) {
        return this.client.request('POST', '/api/v1/clean-room/query', req);
    }
}
exports.CleanRoomClient = CleanRoomClient;
class InfrastructureClient {
    constructor(client) {
        this.client = client;
    }
    async getShardStatus(req) {
        return this.client.request('POST', '/api/v1/shards/rebalance', req);
    }
}
exports.InfrastructureClient = InfrastructureClient;
class GrowthClient {
    constructor(client) {
        this.client = client;
    }
    async getChurnScores(req) {
        return this.client.request('GET', '/api/v1/growth/churn-scores?tenant_id=uuid', req);
    }
    async getRFMScore(req) {
        return this.client.request('GET', '/api/v1/growth/rfm-scores?account_id=uuid', req);
    }
    async trackReferral(req) {
        return this.client.request('POST', '/api/v1/growth/referrals', req);
    }
    async launchCampaign(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns', req);
    }
    async buildForm(req) {
        return this.client.request('POST', '/api/v1/growth/forms', req);
    }
    async updateAffiliateLedger(req) {
        return this.client.request('POST', '/api/v1/growth/affiliate-ledger', req);
    }
    async scheduleReview(req) {
        return this.client.request('POST', '/api/v1/growth/review-solicitations', req);
    }
    async distributeTicket(req) {
        return this.client.request('POST', '/api/v1/growth/event-tickets', req);
    }
}
exports.GrowthClient = GrowthClient;
class CampaignsClient {
    constructor(client) {
        this.client = client;
    }
    async triggerRecovery(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns/abandoned-cart', req);
    }
    async generateAIContent(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns/generate-copy', req);
    }
}
exports.CampaignsClient = CampaignsClient;
class QuotesClient {
    constructor(client) {
        this.client = client;
    }
    async proposeTerms(req) {
        return this.client.request('POST', '/api/v1/growth/quotes/negotiate', req);
    }
}
exports.QuotesClient = QuotesClient;
class RepsClient {
    constructor(client) {
        this.client = client;
    }
    async getNextBestActions(req) {
        return this.client.request('GET', '/api/v1/growth/reps/next-actions?rep_id=uuid', req);
    }
}
exports.RepsClient = RepsClient;
class AbmClient {
    constructor(client) {
        this.client = client;
    }
    async getAccountIntent(req) {
        return this.client.request('GET', '/api/v1/growth/abm/engagement?account_id=uuid', req);
    }
}
exports.AbmClient = AbmClient;
class SubscriptionsClient {
    constructor(client) {
        this.client = client;
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/growth/subscriptions', req);
    }
}
exports.SubscriptionsClient = SubscriptionsClient;
class SurveysClient {
    constructor(client) {
        this.client = client;
    }
    async submitNPS(req) {
        return this.client.request('POST', '/api/v1/growth/surveys/submit', req);
    }
}
exports.SurveysClient = SurveysClient;
class CommissionsClient {
    constructor(client) {
        this.client = client;
    }
    async getMonthlyEarnings(req) {
        return this.client.request('GET', '/api/v1/growth/commissions?rep_id=uuid&month=2024-05', req);
    }
}
exports.CommissionsClient = CommissionsClient;
class PromotionsClient {
    constructor(client) {
        this.client = client;
    }
    async getGeoPromos(req) {
        return this.client.request('POST', '/api/v1/growth/promotions/geo-validate', req);
    }
    async setBudgetCap(req) {
        return this.client.request('POST', '/api/v1/promotions/budget-caps', req);
    }
}
exports.PromotionsClient = PromotionsClient;
class CdpClient {
    constructor(client) {
        this.client = client;
    }
    async resolveIdentity(req) {
        return this.client.request('POST', '/api/v1/growth/cdp/resolve', req);
    }
}
exports.CdpClient = CdpClient;
class AffiliatesClient {
    constructor(client) {
        this.client = client;
    }
    async trackVisit(req) {
        return this.client.request('POST', '/api/v1/growth/affiliates/track', req);
    }
}
exports.AffiliatesClient = AffiliatesClient;
class RecommendationsClient {
    constructor(client) {
        this.client = client;
    }
    async getCrossSells(req) {
        return this.client.request('POST', '/api/v1/growth/recommendations/cross-sell', req);
    }
}
exports.RecommendationsClient = RecommendationsClient;
class MarketingClient {
    constructor(client) {
        this.client = client;
    }
    async checkEmailSuppression(req) {
        return this.client.request('POST', '/api/v1/growth/webhooks/sendgrid-events', req);
    }
}
exports.MarketingClient = MarketingClient;
class LoyaltyClient {
    constructor(client) {
        this.client = client;
    }
    async createTier(req) {
        return this.client.request('POST', '/api/v1/loyalty/tiers', req);
    }
}
exports.LoyaltyClient = LoyaltyClient;
class NotificationsClient {
    constructor(client) {
        this.client = client;
    }
    async route(req) {
        return this.client.request('POST', '/api/v1/notifications/route', req);
    }
    async smartSend(req) {
        return this.client.request('POST', '/api/v1/notifications/smart-send', req);
    }
    async dispatch(req) {
        return this.client.request('POST', '/api/v1/notifications/dispatch', req);
    }
    async getLimits(req) {
        return this.client.request('GET', '/api/v1/notifications/limits', req);
    }
    async markRead(req) {
        return this.client.request('PUT', '/api/v1/notifications/msg_123/read', req);
    }
    async sendDigestable(req) {
        return this.client.request('POST', '/api/v1/notifications/digest', req);
    }
    async getInAppFeed(req) {
        return this.client.request('GET', '/api/v1/notifications/in-app?cursor=base64_string', req);
    }
    async getTrace(req) {
        return this.client.request('GET', '/api/v1/notifications/msg_123/trace', req);
    }
    async generateAttachmentLink(req) {
        return this.client.request('POST', '/api/v1/notifications/attach', req);
    }
    async getAbTestStats(req) {
        return this.client.request('GET', '/api/v1/notifications/ab-test/stats', req);
    }
    async updateFallbackPrefs(req) {
        return this.client.request('PUT', '/api/v1/notifications/preferences/fallback', req);
    }
    async listAnomalies(req) {
        return this.client.request('GET', '/api/v1/notifications/anomalies', req);
    }
    async connectWebSocket(req) {
        return this.client.request('GET', '/api/v1/ws/notifications', req);
    }
    async getOptimalChannel(req) {
        return this.client.request('GET', '/api/v1/users/usr_1/optimal_channel', req);
    }
    async schedule(req) {
        return this.client.request('POST', '/api/v1/notifications/schedule', req);
    }
    async getFailed(req) {
        return this.client.request('GET', '/api/v1/notifications/failed', req);
    }
}
exports.NotificationsClient = NotificationsClient;
class WebsocketsClient {
    constructor(client) {
        this.client = client;
    }
    async broadcast(req) {
        return this.client.request('POST', '/api/v1/websockets/broadcast', req);
    }
}
exports.WebsocketsClient = WebsocketsClient;
class EmailsClient {
    constructor(client) {
        this.client = client;
    }
    async sendTransactional(req) {
        return this.client.request('POST', '/api/v1/emails/transactional', req);
    }
    async verifyReputation(req) {
        return this.client.request('POST', '/api/v1/emails/verify', req);
    }
    async send(req) {
        return this.client.request('POST', '/api/v1/emails/send', req);
    }
}
exports.EmailsClient = EmailsClient;
class TemplatesClient {
    constructor(client) {
        this.client = client;
    }
    async render(req) {
        return this.client.request('POST', '/api/v1/templates/render', req);
    }
    async update(req) {
        return this.client.request('PUT', '/api/v1/templates/order_confirmation', req);
    }
}
exports.TemplatesClient = TemplatesClient;
class WebhooksClient {
    constructor(client) {
        this.client = client;
    }
    async verifySignature(req) {
        return this.client.request('POST', '/api/v1/webhooks/trigger', req);
    }
    async createSubscription(req) {
        return this.client.request('POST', '/api/v1/webhooks/subscriptions', req);
    }
    async updateRedactionRules(req) {
        return this.client.request('PUT', '/api/v1/webhooks/config/redaction', req);
    }
    async generateVendorSecret(req) {
        return this.client.request('POST', '(Outbound', req);
    }
    async getFailures(req) {
        return this.client.request('GET', '/api/v1/webhooks/failures', req);
    }
}
exports.WebhooksClient = WebhooksClient;
class PushClient {
    constructor(client) {
        this.client = client;
    }
    async sendSilent(req) {
        return this.client.request('POST', '/api/v1/push/silent-sync', req);
    }
    async subscribeWeb(req) {
        return this.client.request('POST', '/api/v1/push/web/subscribe', req);
    }
}
exports.PushClient = PushClient;
class WorkflowsClient {
    constructor(client) {
        this.client = client;
    }
    async submitApproval(req) {
        return this.client.request('POST', '/api/v1/workflows/approve', req);
    }
    async evaluateOrder(req) {
        return this.client.request('POST', '/api/v1/workflows/evaluate', req);
    }
}
exports.WorkflowsClient = WorkflowsClient;
class AlertsClient {
    constructor(client) {
        this.client = client;
    }
    async triggerRestock(req) {
        return this.client.request('POST', '/api/v1/alerts/inventory-restock', req);
    }
    async triggerEscalation(req) {
        return this.client.request('POST', '/api/v1/alerts/escalate', req);
    }
    async fireEmergency(req) {
        return this.client.request('POST', '/api/v1/alerts/emergency-override', req);
    }
    async subscribeRestock(req) {
        return this.client.request('POST', '/api/v1/alerts/restock', req);
    }
}
exports.AlertsClient = AlertsClient;
class VendorsClient {
    constructor(client) {
        this.client = client;
    }
    async sendSms(req) {
        return this.client.request('POST', '/api/v1/vendors/sms-alert', req);
    }
}
exports.VendorsClient = VendorsClient;
class AuditClient {
    constructor(client) {
        this.client = client;
    }
    async getLogs(req) {
        return this.client.request('GET', '/api/v1/audit/notifications', req);
    }
    async getVendorLogs(req) {
        return this.client.request('GET', '/api/v1/marketplace/audit/v_123?action=price_change', req);
    }
}
exports.AuditClient = AuditClient;
class PreferencesClient {
    constructor(client) {
        this.client = client;
    }
    async update(req) {
        return this.client.request('PUT', '/api/v1/preferences/update', req);
    }
    async unsubscribe(req) {
        return this.client.request('POST', '/api/v1/preferences/unsubscribe', req);
    }
}
exports.PreferencesClient = PreferencesClient;
class SequencesClient {
    constructor(client) {
        this.client = client;
    }
    async enroll(req) {
        return this.client.request('POST', '/api/v1/sequences/enroll', req);
    }
}
exports.SequencesClient = SequencesClient;
class LocalizationClient {
    constructor(client) {
        this.client = client;
    }
    async translate(req) {
        return this.client.request('POST', '/api/v1/notifications/localize', req);
    }
}
exports.LocalizationClient = LocalizationClient;
class OrganizationsClient {
    constructor(client) {
        this.client = client;
    }
    async broadcast(req) {
        return this.client.request('POST', '/api/v1/organizations/broadcast', req);
    }
}
exports.OrganizationsClient = OrganizationsClient;
class IntegrationsClient {
    constructor(client) {
        this.client = client;
    }
    async sendSlackAction(req) {
        return this.client.request('POST', '/api/v1/integrations/slack/dispatch', req);
    }
    async addChatWebhook(req) {
        return this.client.request('POST', '/api/v1/integrations/slack/webhook', req);
    }
}
exports.IntegrationsClient = IntegrationsClient;
class FirehoseClient {
    constructor(client) {
        this.client = client;
    }
    async subscribeDeliveryStatus(req) {
        return this.client.request('GET', '/api/v1/firehose/status', req);
    }
}
exports.FirehoseClient = FirehoseClient;
class DevicesClient {
    constructor(client) {
        this.client = client;
    }
    async register(req) {
        return this.client.request('POST', '/api/v1/devices/register', req);
    }
}
exports.DevicesClient = DevicesClient;
class SmsClient {
    constructor(client) {
        this.client = client;
    }
    async send(req) {
        return this.client.request('POST', '/api/v1/sms/send', req);
    }
}
exports.SmsClient = SmsClient;
class TenantsClient {
    constructor(client) {
        this.client = client;
    }
    async updateLimits(req) {
        return this.client.request('PUT', '/api/v1/tenant/limits', req);
    }
}
exports.TenantsClient = TenantsClient;
class ApprovalsClient {
    constructor(client) {
        this.client = client;
    }
    async request(req) {
        return this.client.request('POST', '/api/v1/approvals/request', req);
    }
}
exports.ApprovalsClient = ApprovalsClient;
class BroadcastsClient {
    constructor(client) {
        this.client = client;
    }
    async send(req) {
        return this.client.request('POST', '/api/v1/broadcasts', req);
    }
}
exports.BroadcastsClient = BroadcastsClient;
class SuppliersClient {
    constructor(client) {
        this.client = client;
    }
    async updateAlertConfig(req) {
        return this.client.request('PUT', '/api/v1/suppliers/alerts/config', req);
    }
}
exports.SuppliersClient = SuppliersClient;
class SlaClient {
    constructor(client) {
        this.client = client;
    }
    async getBreaches(req) {
        return this.client.request('GET', '/api/v1/sla/breaches', req);
    }
    async getViolations(req) {
        return this.client.request('GET', '/api/v1/marketplace/sla/violations', req);
    }
}
exports.SlaClient = SlaClient;
class RfqClient {
    constructor(client) {
        this.client = client;
    }
    async addComment(req) {
        return this.client.request('POST', '/api/v1/rfq/quote_99/comments', req);
    }
}
exports.RfqClient = RfqClient;
class UsersClient {
    constructor(client) {
        this.client = client;
    }
    async updateTimePreferences(req) {
        return this.client.request('PUT', '/api/v1/users/usr_1/timezone', req);
    }
}
exports.UsersClient = UsersClient;
class TranslationsClient {
    constructor(client) {
        this.client = client;
    }
    async upload(req) {
        return this.client.request('POST', '/api/v1/translations/upload', req);
    }
}
exports.TranslationsClient = TranslationsClient;
class AuthClient {
    constructor(client) {
        this.client = client;
    }
    async getDevices(req) {
        return this.client.request('POST', '/api/v1/auth/login', req);
    }
    async evaluateRisk(req) {
        return this.client.request('POST', '/api/v1/auth/evaluate-mfa', req);
    }
    async initiatePasswordReset(req) {
        return this.client.request('POST', '/api/v1/auth/password-reset/initiate', req);
    }
    async switchContext(req) {
        return this.client.request('POST', '/api/v1/auth/switch-context', req);
    }
}
exports.AuthClient = AuthClient;
class TenantClient {
    constructor(client) {
        this.client = client;
    }
    async setSmtp(req) {
        return this.client.request('PUT', '/api/v1/tenant/smtp', req);
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/tenants', req);
    }
    async updateRateLimits(req) {
        return this.client.request('PUT', '/api/v1/tenant/rate-limits', req);
    }
    async initiateMigration(req) {
        return this.client.request('POST', '/api/v1/tenant/migrate', req);
    }
    async createClone(req) {
        return this.client.request('POST', '/api/v1/tenant/clone', req);
    }
    async configureByok(req) {
        return this.client.request('POST', '/api/v1/tenant/encryption-keys', req);
    }
    async getQuotas(req) {
        return this.client.request('GET', '/api/v1/tenant/quotas', req);
    }
    async setJwtConfig(req) {
        return this.client.request('POST', '/api/v1/tenant/jwt-config', req);
    }
    async updateIpAllowlist(req) {
        return this.client.request('PUT', '/api/v1/tenant/ip-allowlist', req);
    }
    async revokeAllSessions(req) {
        return this.client.request('POST', '/api/v1/tenant/revoke-all-sessions', req);
    }
}
exports.TenantClient = TenantClient;
class SiemClient {
    constructor(client) {
        this.client = client;
    }
    async setup(req) {
        return this.client.request('POST', '/api/v1/siem/setup', req);
    }
}
exports.SiemClient = SiemClient;
class CartsClient {
    constructor(client) {
        this.client = client;
    }
    async collaborate(req) {
        return this.client.request('GET', '/api/v1/quotas/current', req);
    }
}
exports.CartsClient = CartsClient;
class OpsClient {
    constructor(client) {
        this.client = client;
    }
    async getTenantTraces(req) {
        return this.client.request('GET', '/api/v1/ops/traces?tenant_id=uuid&min_duration_ms=500', req);
    }
    async getSlowQueries(req) {
        return this.client.request('GET', '/api/v1/ops/db/slow-queries', req);
    }
    async getRateLimitPredictions(req) {
        return this.client.request('GET', '/api/v1/ops/rate-limits/predictions', req);
    }
    async getMigrationStatus(req) {
        return this.client.request('POST', '/api/v1/ops/migrations/status', req);
    }
    async trackEvent(req) {
        return this.client.request('POST', '/api/v1/ops/events/track', req);
    }
    async getLogs(req) {
        return this.client.request('GET', '/api/v1/ops/logs?tenant_id=uuid&level=ERROR', req);
    }
    async getWebhookHealth(req) {
        return this.client.request('GET', '/api/v1/ops/webhooks/health', req);
    }
    async getCacheStatus(req) {
        return this.client.request('GET', '/api/v1/ops/cache/status', req);
    }
    async getPiiIncidents(req) {
        return this.client.request('GET', '/api/v1/ops/security/pii-incidents', req);
    }
    async replayDlq(req) {
        return this.client.request('POST', '/api/v1/ops/dlq/replay', req);
    }
    async getMemoryHealth(req) {
        return this.client.request('GET', '/api/v1/ops/health/memory', req);
    }
    async getDbPoolStats(req) {
        return this.client.request('GET', '/api/v1/ops/db/pool-stats', req);
    }
    async analyzeGraphqlQuery(req) {
        return this.client.request('POST', '/api/v1/ops/graphql/analyze', req);
    }
    async triggerRollback(req) {
        return this.client.request('POST', '/api/v1/ops/deployments/rollback', req);
    }
    async getReplicationLag(req) {
        return this.client.request('GET', '/api/v1/ops/db/replication-lag', req);
    }
    async getTieringPrediction(req) {
        return this.client.request('GET', '/api/v1/ops/costs/tiering-prediction', req);
    }
    async getPayloadAnomalies(req) {
        return this.client.request('GET', '/api/v1/ops/api/anomalies', req);
    }
    async getRuntimeTasks(req) {
        return this.client.request('GET', '/api/v1/ops/runtime/tasks', req);
    }
    async getQuarantinedWebhooks(req) {
        return this.client.request('GET', '/api/v1/ops/webhooks/quarantined', req);
    }
    async setDynamicLogLevel(req) {
        return this.client.request('POST', '/api/v1/ops/logs/dynamic-level', req);
    }
    async getDbLocks(req) {
        return this.client.request('GET', '/api/v1/ops/db/locks', req);
    }
    async getCircuitBreakerStatus(req) {
        return this.client.request('GET', '/api/v1/ops/circuit-breakers', req);
    }
    async getJobHeatmap(req) {
        return this.client.request('GET', '/api/v1/ops/jobs/heatmap', req);
    }
    async getLocalityAudit(req) {
        return this.client.request('GET', '/api/v1/ops/compliance/locality', req);
    }
    async getEdgeColdStarts(req) {
        return this.client.request('GET', '/api/v1/ops/edge/cold-starts', req);
    }
}
exports.OpsClient = OpsClient;
class CartClient {
    constructor(client) {
        this.client = client;
    }
    async splitMultiVendor(req) {
        return this.client.request('POST', '/api/v1/marketplace/cart/split', req);
    }
}
exports.CartClient = CartClient;
class MarketplaceClient {
    constructor(client) {
        this.client = client;
    }
    async getVendorRiskScore(req) {
        return this.client.request('GET', '/api/v1/marketplace/vendors/v_123/risk', req);
    }
}
exports.MarketplaceClient = MarketplaceClient;
class LedgerClient {
    constructor(client) {
        this.client = client;
    }
    async getVendorBalance(req) {
        return this.client.request('GET', '/api/v1/marketplace/ledger/v_123/balance', req);
    }
}
exports.LedgerClient = LedgerClient;
class StorefrontClient {
    constructor(client) {
        this.client = client;
    }
    async getVendorTheme(req) {
        return this.client.request('GET', '/api/v1/marketplace/storefront/v_cisco', req);
    }
}
exports.StorefrontClient = StorefrontClient;
class FeaturesClient {
    constructor(client) {
        this.client = client;
    }
    async isEnabled(req) {
        return this.client.request('GET', '/api/v1/tenants/features', req);
    }
}
exports.FeaturesClient = FeaturesClient;
class RolesClient {
    constructor(client) {
        this.client = client;
    }
    async getOptimizationInsights(req) {
        return this.client.request('GET', '/api/v1/roles/insights', req);
    }
}
exports.RolesClient = RolesClient;
class SsoClient {
    constructor(client) {
        this.client = client;
    }
    async configure(req) {
        return this.client.request('POST', '/api/v1/auth/sso/configure', req);
    }
    async createJitMapping(req) {
        return this.client.request('POST', '/api/v1/sso/callback', req);
    }
}
exports.SsoClient = SsoClient;
class ApiKeysClient {
    constructor(client) {
        this.client = client;
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/api-keys', req);
    }
}
exports.ApiKeysClient = ApiKeysClient;
class DelegationClient {
    constructor(client) {
        this.client = client;
    }
    async assignAdmin(req) {
        return this.client.request('POST', '/api/v1/delegations', req);
    }
}
exports.DelegationClient = DelegationClient;
class DataSharingClient {
    constructor(client) {
        this.client = client;
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/data-shares', req);
    }
}
exports.DataSharingClient = DataSharingClient;
class PlatformClient {
    constructor(client) {
        this.client = client;
    }
    async getThreatIntel(req) {
        return this.client.request('GET', '/api/v1/platform/threat-intel', req);
    }
}
exports.PlatformClient = PlatformClient;
class M2mClient {
    constructor(client) {
        this.client = client;
    }
    async assumeRole(req) {
        return this.client.request('POST', '/api/v1/auth/m2m/token', req);
    }
}
exports.M2mClient = M2mClient;
class B2BClient {
    constructor(opts) {
        const apiClient = new api_1.FabricApiClient(opts);
        this.ai = new AiClient(apiClient);
        this.voice = new VoiceClient(apiClient);
        this.customers = new CustomersClient(apiClient);
        this.edge = new EdgeClient(apiClient);
        this.digitalTwin = new DigitalTwinClient(apiClient);
        this.catalog = new CatalogClient(apiClient);
        this.insights = new InsightsClient(apiClient);
        this.sales = new SalesClient(apiClient);
        this.procurement = new ProcurementClient(apiClient);
        this.contracts = new ContractsClient(apiClient);
        this.pricing = new PricingClient(apiClient);
        this.fraud = new FraudClient(apiClient);
        this.iot = new IotClient(apiClient);
        this.search = new SearchClient(apiClient);
        this.tax = new TaxClient(apiClient);
        this.analytics = new AnalyticsClient(apiClient);
        this.inventory = new InventoryClient(apiClient);
        this.dashboards = new DashboardsClient(apiClient);
        this.exports = new ExportsClient(apiClient);
        this.warehouse = new WarehouseClient(apiClient);
        this.ml = new MlClient(apiClient);
        this.events = new EventsClient(apiClient);
        this.data = new DataClient(apiClient);
        this.compliance = new ComplianceClient(apiClient);
        this.dataQuality = new DataQualityClient(apiClient);
        this.security = new SecurityClient(apiClient);
        this.federation = new FederationClient(apiClient);
        this.compute = new ComputeClient(apiClient);
        this.orders = new OrdersClient(apiClient);
        this.segments = new SegmentsClient(apiClient);
        this.accounts = new AccountsClient(apiClient);
        this.ingest = new IngestClient(apiClient);
        this.crm = new CrmClient(apiClient);
        this.reports = new ReportsClient(apiClient);
        this.vault = new VaultClient(apiClient);
        this.finance = new FinanceClient(apiClient);
        this.dataLake = new DataLakeClient(apiClient);
        this.schema = new SchemaClient(apiClient);
        this.quotas = new QuotasClient(apiClient);
        this.transactions = new TransactionsClient(apiClient);
        this.streams = new StreamsClient(apiClient);
        this.etl = new EtlClient(apiClient);
        this.sagas = new SagasClient(apiClient);
        this.identity = new IdentityClient(apiClient);
        this.billing = new BillingClient(apiClient);
        this.system = new SystemClient(apiClient);
        this.monitoring = new MonitoringClient(apiClient);
        this.cleanRoom = new CleanRoomClient(apiClient);
        this.infrastructure = new InfrastructureClient(apiClient);
        this.growth = new GrowthClient(apiClient);
        this.campaigns = new CampaignsClient(apiClient);
        this.quotes = new QuotesClient(apiClient);
        this.reps = new RepsClient(apiClient);
        this.abm = new AbmClient(apiClient);
        this.subscriptions = new SubscriptionsClient(apiClient);
        this.surveys = new SurveysClient(apiClient);
        this.commissions = new CommissionsClient(apiClient);
        this.promotions = new PromotionsClient(apiClient);
        this.cdp = new CdpClient(apiClient);
        this.affiliates = new AffiliatesClient(apiClient);
        this.recommendations = new RecommendationsClient(apiClient);
        this.marketing = new MarketingClient(apiClient);
        this.loyalty = new LoyaltyClient(apiClient);
        this.notifications = new NotificationsClient(apiClient);
        this.websockets = new WebsocketsClient(apiClient);
        this.emails = new EmailsClient(apiClient);
        this.templates = new TemplatesClient(apiClient);
        this.webhooks = new WebhooksClient(apiClient);
        this.push = new PushClient(apiClient);
        this.workflows = new WorkflowsClient(apiClient);
        this.alerts = new AlertsClient(apiClient);
        this.vendors = new VendorsClient(apiClient);
        this.audit = new AuditClient(apiClient);
        this.preferences = new PreferencesClient(apiClient);
        this.sequences = new SequencesClient(apiClient);
        this.localization = new LocalizationClient(apiClient);
        this.organizations = new OrganizationsClient(apiClient);
        this.integrations = new IntegrationsClient(apiClient);
        this.firehose = new FirehoseClient(apiClient);
        this.devices = new DevicesClient(apiClient);
        this.sms = new SmsClient(apiClient);
        this.tenants = new TenantsClient(apiClient);
        this.approvals = new ApprovalsClient(apiClient);
        this.broadcasts = new BroadcastsClient(apiClient);
        this.suppliers = new SuppliersClient(apiClient);
        this.sla = new SlaClient(apiClient);
        this.rfq = new RfqClient(apiClient);
        this.users = new UsersClient(apiClient);
        this.translations = new TranslationsClient(apiClient);
        this.auth = new AuthClient(apiClient);
        this.tenant = new TenantClient(apiClient);
        this.siem = new SiemClient(apiClient);
        this.carts = new CartsClient(apiClient);
        this.ops = new OpsClient(apiClient);
        this.cart = new CartClient(apiClient);
        this.marketplace = new MarketplaceClient(apiClient);
        this.ledger = new LedgerClient(apiClient);
        this.storefront = new StorefrontClient(apiClient);
        this.features = new FeaturesClient(apiClient);
        this.roles = new RolesClient(apiClient);
        this.sso = new SsoClient(apiClient);
        this.apiKeys = new ApiKeysClient(apiClient);
        this.delegation = new DelegationClient(apiClient);
        this.dataSharing = new DataSharingClient(apiClient);
        this.platform = new PlatformClient(apiClient);
        this.m2m = new M2mClient(apiClient);
    }
}
exports.B2BClient = B2BClient;
