"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.AiClient = exports.SupportTriageClient = exports.ProcurementBotClient = exports.DigitalTwinClient = exports.FraudClient = exports.ChurnClient = exports.ForecastingClient = exports.PricingClient = void 0;
// ============================================================================
// Sub-clients for Nested Access
// ============================================================================
class PricingClient {
    constructor(client) {
        this.client = client;
    }
    async createRule(payload) {
        return this.client.request('POST', '/api/v1/ai/pricing/rules', {
            rule_name: payload.rule_name || payload.name,
            category: payload.category || payload.category_id,
            min_margin_pct: payload.min_margin_pct ?? payload.min_margin_percent,
            max_discount_pct: payload.max_discount_pct,
            is_active: payload.is_active ?? true,
        });
    }
    async listRules(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/pricing/rules${qs}`);
    }
    async getRule(id) {
        return this.client.request('GET', `/api/v1/ai/pricing/rules/${id}`);
    }
    async updateRule(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/pricing/rules/${id}`, payload);
    }
    async deleteRule(id) {
        return this.client.request('DELETE', `/api/v1/ai/pricing/rules/${id}`);
    }
    async computeDynamic(payload) {
        return this.client.request('POST', '/api/v1/ai/pricing/compute', {
            sku: payload.sku || payload.productId,
            base_cost: payload.baseCost ?? 100,
            competitor_price: payload.competitorPrice,
        });
    }
    async createVolumeRule(payload) {
        return this.client.request('POST', '/api/v1/ai/pricing/volume-rules', payload);
    }
    async listVolumeRules(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/pricing/volume-rules${qs}`);
    }
    async getVolumeRule(id) {
        return this.client.request('GET', `/api/v1/ai/pricing/volume-rules/${id}`);
    }
    async updateVolumeRule(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/pricing/volume-rules/${id}`, payload);
    }
    async deleteVolumeRule(id) {
        return this.client.request('DELETE', `/api/v1/ai/pricing/volume-rules/${id}`);
    }
}
exports.PricingClient = PricingClient;
class ForecastingClient {
    constructor(client) {
        this.client = client;
    }
    async createDemandForecast(payload) {
        return this.client.request('POST', '/api/v1/ai/demand-forecast', payload);
    }
    async listDemandForecasts(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/demand-forecasts${qs}`);
    }
    async getDemandForecast(id) {
        return this.client.request('GET', `/api/v1/ai/demand-forecasts/${id}`);
    }
    async updateDemandForecast(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/demand-forecasts/${id}`, payload);
    }
    async deleteDemandForecast(id) {
        return this.client.request('DELETE', `/api/v1/ai/demand-forecasts/${id}`);
    }
    async createInventoryForecast(payload) {
        return this.client.request('POST', '/api/v1/ai/inventory-forecast', payload);
    }
    async listInventoryForecasts(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/inventory-forecasts${qs}`);
    }
    async getInventoryForecast(id) {
        return this.client.request('GET', `/api/v1/ai/inventory-forecasts/${id}`);
    }
    async updateInventoryForecast(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/inventory-forecasts/${id}`, payload);
    }
    async deleteInventoryForecast(id) {
        return this.client.request('DELETE', `/api/v1/ai/inventory-forecasts/${id}`);
    }
}
exports.ForecastingClient = ForecastingClient;
class ChurnClient {
    constructor(client) {
        this.client = client;
    }
    async createAssessment(payload) {
        return this.client.request('POST', '/api/v1/ai/churn-risk', payload);
    }
    async listAssessments(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/churn-assessments${qs}`);
    }
    async getAssessment(id) {
        return this.client.request('GET', `/api/v1/ai/churn-assessments/${id}`);
    }
    async updateAssessment(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/churn-assessments/${id}`, payload);
    }
    async deleteAssessment(id) {
        return this.client.request('DELETE', `/api/v1/ai/churn-assessments/${id}`);
    }
}
exports.ChurnClient = ChurnClient;
class FraudClient {
    constructor(client) {
        this.client = client;
    }
    async evaluateRisk(payload) {
        return this.client.request('POST', '/api/v1/ai/fraud-risk', payload);
    }
    async createFeature(payload) {
        return this.client.request('POST', '/api/v1/ai/fraud-features', payload);
    }
    async listFeatures(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/fraud-features${qs}`);
    }
    async getFeature(id) {
        return this.client.request('GET', `/api/v1/ai/fraud-features/${id}`);
    }
    async updateFeature(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/fraud-features/${id}`, payload);
    }
    async deleteFeature(id) {
        return this.client.request('DELETE', `/api/v1/ai/fraud-features/${id}`);
    }
}
exports.FraudClient = FraudClient;
class DigitalTwinClient {
    constructor(client) {
        this.client = client;
    }
    async simulate(payload) {
        return this.client.request('POST', '/api/v1/ai/digital-twin/simulate', payload);
    }
    async listSimulations(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/digital-twin/simulations${qs}`);
    }
    async getSimulation(id) {
        return this.client.request('GET', `/api/v1/ai/digital-twin/simulations/${id}`);
    }
    async updateSimulation(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/digital-twin/simulations/${id}`, payload);
    }
    async deleteSimulation(id) {
        return this.client.request('DELETE', `/api/v1/ai/digital-twin/simulations/${id}`);
    }
}
exports.DigitalTwinClient = DigitalTwinClient;
class ProcurementBotClient {
    constructor(client) {
        this.client = client;
    }
    async createBot(payload) {
        return this.client.request('POST', '/api/v1/ai/procurement/bots', payload);
    }
    async listBots(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/procurement/bots${qs}`);
    }
    async getBot(id) {
        return this.client.request('GET', `/api/v1/ai/procurement/bots/${id}`);
    }
    async updateBot(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/procurement/bots/${id}`, payload);
    }
    async deleteBot(id) {
        return this.client.request('DELETE', `/api/v1/ai/procurement/bots/${id}`);
    }
    async configureBot(payload) {
        return this.client.request('POST', '/api/v1/ai/procurement/bots/configure', payload);
    }
    async generatePos(req) {
        return this.client.request('POST', '/api/v1/ai/procurement/generate-pos', req);
    }
}
exports.ProcurementBotClient = ProcurementBotClient;
class SupportTriageClient {
    constructor(client) {
        this.client = client;
    }
    async triage(payload) {
        return this.client.request('POST', '/api/v1/ai/support/triage', payload);
    }
    async getAnalytics() {
        return this.client.request('GET', '/api/v1/ai/support/analytics');
    }
    async createCategory(payload) {
        return this.client.request('POST', '/api/v1/ai/support/categories', payload);
    }
    async listCategories(params) {
        const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
        return this.client.request('GET', `/api/v1/ai/support/categories${qs}`);
    }
    async getCategory(id) {
        return this.client.request('GET', `/api/v1/ai/support/categories/${id}`);
    }
    async updateCategory(id, payload) {
        return this.client.request('PATCH', `/api/v1/ai/support/categories/${id}`, payload);
    }
    async deleteCategory(id) {
        return this.client.request('DELETE', `/api/v1/ai/support/categories/${id}`);
    }
}
exports.SupportTriageClient = SupportTriageClient;
// ============================================================================
// Main AiClient
// ============================================================================
class AiClient {
    constructor(client) {
        this.client = client;
        this.pricing = new PricingClient(client);
        this.forecasting = new ForecastingClient(client);
        this.churn = new ChurnClient(client);
        this.fraud = new FraudClient(client);
        this.digitalTwin = new DigitalTwinClient(client);
        this.procurement = new ProcurementBotClient(client);
        this.support = new SupportTriageClient(client);
    }
    async evaluateAbandonment(req) {
        return this.client.request('POST', '/api/v1/ai/marketing/abandonment-action', req);
    }
    async semanticSearch(req) {
        return this.client.request('POST', '/api/v1/ai/semantic-search', req);
    }
    async getDynamicPrice(req) {
        return this.client.request('POST', '/api/v1/ai/pricing', {
            product_id: req.productId,
            buyer_context_id: req.buyerId,
            bypass_cache: req.bypassCache,
        });
    }
    async getPricingRecommendation(recommendationId) {
        return this.client.request('GET', `/api/v1/ai/pricing/${recommendationId}`);
    }
    async getLatestPricing(productId) {
        return this.client.request('GET', `/api/v1/ai/pricing/product/${productId}/latest`);
    }
    async getInventoryForecast(req) {
        return this.client.request('POST', '/api/v1/ai/inventory-forecast', req);
    }
    async evaluateFraudRisk(req) {
        return this.client.request('POST', '/api/v1/ai/fraud-risk', req);
    }
    async getDemandForecast(req) {
        return this.client.request('POST', '/api/v1/ai/demand-forecast', req);
    }
    async getChurnRisk(req) {
        return this.client.request('POST', '/api/v1/ai/churn-risk', req);
    }
    async scoreImageQuality(req) {
        return this.client.request('POST', '/api/v1/ai/image-quality', req);
    }
    async getRecommendations(req) {
        return this.client.request('POST', '/api/v1/ai/recommendations', req);
    }
    async generatePos(req) {
        return this.client.request('POST', '/api/v1/ai/procurement/generate-pos', req);
    }
    async chat(message, context) {
        return this.client.request('POST', '/api/v1/ai/chat', { message, context });
    }
    async parseRfp(payload) {
        return this.client.request('POST', '/api/v1/ai/sales/rfp/parse', payload);
    }
    async negotiateContract(payload) {
        return this.client.request('POST', '/api/v1/ai/contracts/negotiate', payload);
    }
}
exports.AiClient = AiClient;
