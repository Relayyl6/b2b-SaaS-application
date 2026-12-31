"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.Fabric = void 0;
const api_1 = require("./api");
const client_1 = require("./client");
const crm_client_1 = require("./crm_client");
const catalog_client_1 = require("./catalog_client");
const orders_client_1 = require("./orders_client");
const inventory_client_1 = require("./inventory_client");
const support_client_1 = require("./support_client");
const sales_client_1 = require("./sales_client");
const rfq_client_1 = require("./rfq_client");
const growth_client_1 = require("./growth_client");
const data_client_1 = require("./data_client");
const commerce_client_1 = require("./commerce_client");
const infra_client_1 = require("./infra_client");
const security_client_1 = require("./security_client");
const analytics_client_1 = require("./analytics_client");
const webhook_client_1 = require("./webhook_client");
class Fabric {
    constructor(options) {
        const baseUrl = options.baseUrl || (options.environment === 'production' ? 'https://api.caas-platform.com/v1' : 'http://localhost:8080');
        const apiClient = new api_1.FabricApiClient({ apiKey: options.apiKey, baseUrl, tenantId: options.tenantId });
        this.ai = new client_1.AiClient(apiClient);
        this.search = this.ai;
        this.marketing = this.ai;
        this.crm = new crm_client_1.CrmClient(apiClient);
        this.catalog = new catalog_client_1.CatalogClient(apiClient);
        this.orders = new orders_client_1.OrdersClient(apiClient);
        this.inventory = new inventory_client_1.InventoryClient(apiClient);
        this.support = new support_client_1.SupportClient(apiClient);
        this.sales = new sales_client_1.SalesClient(apiClient);
        this.rfq = new rfq_client_1.RfqClient(apiClient);
        this.growth = new growth_client_1.GrowthClient(apiClient);
        this.data = new data_client_1.DataClient(apiClient);
        this.commerce = new commerce_client_1.CommerceClient(apiClient);
        this.infrastructure = new infra_client_1.InfrastructureClient(apiClient);
        this.security = new security_client_1.SecurityClient(apiClient);
        this.analytics = new analytics_client_1.AnalyticsClient(apiClient);
        this.webhooks = new webhook_client_1.WebhookClient(apiClient);
    }
}
exports.Fabric = Fabric;
