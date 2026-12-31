import { FabricApiClient } from './api';
import * as types from './types';

// ============================================================================
// AI Domain Types
// ============================================================================

export interface PricingRule {
  id: string;
  rule_name: string;
  category?: string;
  min_margin_pct?: number;
  max_discount_pct?: number;
  is_active: boolean;
  created_at: string;
  updated_at?: string;
}

export interface VolumeRule {
  id: string;
  sku: string;
  min_quantity: number;
  discount_pct: number;
  is_active: boolean;
  created_at: string;
  updated_at?: string;
}

export interface DemandForecast {
  id: string;
  sku: string;
  period?: string;
  forecasted_units: number;
  confidence_interval?: any;
  created_at: string;
}

export interface InventoryForecast {
  id: string;
  sku: string;
  warehouse_id: string;
  projected_stockout_date?: string;
  reorder_quantity?: number;
  created_at: string;
}

export interface ChurnAssessment {
  id: string;
  customer_id: string;
  churn_probability: number;
  risk_tier?: string;
  risk_factors?: any;
  created_at: string;
}

export interface FraudFeature {
  id: string;
  feature_name: string;
  feature_value: string;
  entity_type: string;
  created_at: string;
}

export interface DigitalTwinSimulation {
  id: string;
  scenario_name: string;
  parameters: any;
  results: any;
  status: string;
  created_at: string;
}

export interface ProcurementBot {
  id: string;
  bot_name: string;
  category?: string;
  target_savings_pct?: number;
  is_active: boolean;
  created_at: string;
}

export interface SupportCategory {
  id: string;
  category_name: string;
  sla_hours?: number;
  priority_level?: string;
  created_at: string;
}

// ============================================================================
// Sub-clients for Nested Access
// ============================================================================

export class PricingClient {
  constructor(private client: FabricApiClient) {}

  async createRule(payload: { name?: string; rule_name?: string; min_margin_percent?: number; min_margin_pct?: number; max_discount_pct?: number; category_id?: string; category?: string; is_active?: boolean }): Promise<PricingRule> {
    return this.client.request('POST', '/api/v1/ai/pricing/rules', {
      rule_name: payload.rule_name || payload.name,
      category: payload.category || payload.category_id,
      min_margin_pct: payload.min_margin_pct ?? payload.min_margin_percent,
      max_discount_pct: payload.max_discount_pct,
      is_active: payload.is_active ?? true,
    });
  }

  async listRules(params?: { limit?: number; offset?: number }): Promise<{ items: PricingRule[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/pricing/rules${qs}`);
  }

  async getRule(id: string): Promise<PricingRule> {
    return this.client.request('GET', `/api/v1/ai/pricing/rules/${id}`);
  }

  async updateRule(id: string, payload: Partial<PricingRule>): Promise<PricingRule> {
    return this.client.request('PATCH', `/api/v1/ai/pricing/rules/${id}`, payload);
  }

  async deleteRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/pricing/rules/${id}`);
  }

  async computeDynamic(payload: { sku?: string; productId?: string; baseCost?: number; competitorPrice?: number; bypassCache?: boolean; buyerContextId?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/pricing/compute', {
      sku: payload.sku || payload.productId,
      base_cost: payload.baseCost ?? 100,
      competitor_price: payload.competitorPrice,
    });
  }

  async createVolumeRule(payload: { sku: string; min_quantity: number; discount_pct: number; is_active?: boolean }): Promise<VolumeRule> {
    return this.client.request('POST', '/api/v1/ai/pricing/volume-rules', payload);
  }

  async listVolumeRules(params?: { limit?: number; offset?: number }): Promise<{ items: VolumeRule[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/pricing/volume-rules${qs}`);
  }

  async getVolumeRule(id: string): Promise<VolumeRule> {
    return this.client.request('GET', `/api/v1/ai/pricing/volume-rules/${id}`);
  }

  async updateVolumeRule(id: string, payload: Partial<VolumeRule>): Promise<VolumeRule> {
    return this.client.request('PATCH', `/api/v1/ai/pricing/volume-rules/${id}`, payload);
  }

  async deleteVolumeRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/pricing/volume-rules/${id}`);
  }
}

export class ForecastingClient {
  constructor(private client: FabricApiClient) {}

  async createDemandForecast(payload: { sku: string; period?: string; forecasted_units: number; confidence_interval?: any }): Promise<DemandForecast> {
    return this.client.request('POST', '/api/v1/ai/demand-forecast', payload);
  }

  async listDemandForecasts(params?: { limit?: number; offset?: number }): Promise<{ items: DemandForecast[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/demand-forecasts${qs}`);
  }

  async getDemandForecast(id: string): Promise<DemandForecast> {
    return this.client.request('GET', `/api/v1/ai/demand-forecasts/${id}`);
  }

  async updateDemandForecast(id: string, payload: Partial<DemandForecast>): Promise<DemandForecast> {
    return this.client.request('PATCH', `/api/v1/ai/demand-forecasts/${id}`, payload);
  }

  async deleteDemandForecast(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/demand-forecasts/${id}`);
  }

  async createInventoryForecast(payload: { sku: string; warehouse_id: string; projected_stockout_date?: string; reorder_quantity?: number }): Promise<InventoryForecast> {
    return this.client.request('POST', '/api/v1/ai/inventory-forecast', payload);
  }

  async listInventoryForecasts(params?: { limit?: number; offset?: number }): Promise<{ items: InventoryForecast[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/inventory-forecasts${qs}`);
  }

  async getInventoryForecast(id: string): Promise<InventoryForecast> {
    return this.client.request('GET', `/api/v1/ai/inventory-forecasts/${id}`);
  }

  async updateInventoryForecast(id: string, payload: Partial<InventoryForecast>): Promise<InventoryForecast> {
    return this.client.request('PATCH', `/api/v1/ai/inventory-forecasts/${id}`, payload);
  }

  async deleteInventoryForecast(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/inventory-forecasts/${id}`);
  }
}

export class ChurnClient {
  constructor(private client: FabricApiClient) {}

  async createAssessment(payload: { customer_id: string; churn_probability: number; risk_tier?: string; risk_factors?: any }): Promise<ChurnAssessment> {
    return this.client.request('POST', '/api/v1/ai/churn-risk', payload);
  }

  async listAssessments(params?: { limit?: number; offset?: number }): Promise<{ items: ChurnAssessment[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/churn-assessments${qs}`);
  }

  async getAssessment(id: string): Promise<ChurnAssessment> {
    return this.client.request('GET', `/api/v1/ai/churn-assessments/${id}`);
  }

  async updateAssessment(id: string, payload: Partial<ChurnAssessment>): Promise<ChurnAssessment> {
    return this.client.request('PATCH', `/api/v1/ai/churn-assessments/${id}`, payload);
  }

  async deleteAssessment(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/churn-assessments/${id}`);
  }
}

export class FraudClient {
  constructor(private client: FabricApiClient) {}

  async evaluateRisk(payload: { transaction_id: string; user_id?: string; amount?: number; ip_address?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/fraud-risk', payload);
  }

  async createFeature(payload: { feature_name: string; feature_value: string; entity_type?: string }): Promise<FraudFeature> {
    return this.client.request('POST', '/api/v1/ai/fraud-features', payload);
  }

  async listFeatures(params?: { limit?: number; offset?: number }): Promise<{ items: FraudFeature[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/fraud-features${qs}`);
  }

  async getFeature(id: string): Promise<FraudFeature> {
    return this.client.request('GET', `/api/v1/ai/fraud-features/${id}`);
  }

  async updateFeature(id: string, payload: Partial<FraudFeature>): Promise<FraudFeature> {
    return this.client.request('PATCH', `/api/v1/ai/fraud-features/${id}`, payload);
  }

  async deleteFeature(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/fraud-features/${id}`);
  }
}

export class DigitalTwinClient {
  constructor(private client: FabricApiClient) {}

  async simulate(payload: { scenario_name: string; parameters?: any }): Promise<DigitalTwinSimulation> {
    return this.client.request('POST', '/api/v1/ai/digital-twin/simulate', payload);
  }

  async listSimulations(params?: { limit?: number; offset?: number }): Promise<{ items: DigitalTwinSimulation[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/digital-twin/simulations${qs}`);
  }

  async getSimulation(id: string): Promise<DigitalTwinSimulation> {
    return this.client.request('GET', `/api/v1/ai/digital-twin/simulations/${id}`);
  }

  async updateSimulation(id: string, payload: Partial<DigitalTwinSimulation>): Promise<DigitalTwinSimulation> {
    return this.client.request('PATCH', `/api/v1/ai/digital-twin/simulations/${id}`, payload);
  }

  async deleteSimulation(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/digital-twin/simulations/${id}`);
  }
}

export class ProcurementBotClient {
  constructor(private client: FabricApiClient) {}

  async createBot(payload: { bot_name: string; category?: string; target_savings_pct?: number; is_active?: boolean }): Promise<ProcurementBot> {
    return this.client.request('POST', '/api/v1/ai/procurement/bots', payload);
  }

  async listBots(params?: { limit?: number; offset?: number }): Promise<{ items: ProcurementBot[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/procurement/bots${qs}`);
  }

  async getBot(id: string): Promise<ProcurementBot> {
    return this.client.request('GET', `/api/v1/ai/procurement/bots/${id}`);
  }

  async updateBot(id: string, payload: Partial<ProcurementBot>): Promise<ProcurementBot> {
    return this.client.request('PATCH', `/api/v1/ai/procurement/bots/${id}`, payload);
  }

  async deleteBot(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/procurement/bots/${id}`);
  }

  async configureBot(payload: any): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/procurement/bots/configure', payload);
  }

  async generatePos(req: types.GeneratePosRequest): Promise<types.GeneratePosResponse> {
    return this.client.request('POST', '/api/v1/ai/procurement/generate-pos', req);
  }
}

export class SupportTriageClient {
  constructor(private client: FabricApiClient) {}

  async triage(payload: { ticket_id?: string; customer_id?: string; message: string; metadata?: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/support/triage', payload);
  }

  async getAnalytics(): Promise<any> {
    return this.client.request('GET', '/api/v1/ai/support/analytics');
  }

  async createCategory(payload: { category_name: string; sla_hours?: number; priority_level?: string }): Promise<SupportCategory> {
    return this.client.request('POST', '/api/v1/ai/support/categories', payload);
  }

  async listCategories(params?: { limit?: number; offset?: number }): Promise<{ items: SupportCategory[]; total: number }> {
    const qs = params ? `?limit=${params.limit || 50}&offset=${params.offset || 0}` : '';
    return this.client.request('GET', `/api/v1/ai/support/categories${qs}`);
  }

  async getCategory(id: string): Promise<SupportCategory> {
    return this.client.request('GET', `/api/v1/ai/support/categories/${id}`);
  }

  async updateCategory(id: string, payload: Partial<SupportCategory>): Promise<SupportCategory> {
    return this.client.request('PATCH', `/api/v1/ai/support/categories/${id}`, payload);
  }

  async deleteCategory(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/ai/support/categories/${id}`);
  }
}

// ============================================================================
// Main AiClient
// ============================================================================

export class AiClient {
  public pricing: PricingClient;
  public forecasting: ForecastingClient;
  public churn: ChurnClient;
  public fraud: FraudClient;
  public digitalTwin: DigitalTwinClient;
  public procurement: ProcurementBotClient;
  public support: SupportTriageClient;

  constructor(private client: FabricApiClient) {
    this.pricing = new PricingClient(client);
    this.forecasting = new ForecastingClient(client);
    this.churn = new ChurnClient(client);
    this.fraud = new FraudClient(client);
    this.digitalTwin = new DigitalTwinClient(client);
    this.procurement = new ProcurementBotClient(client);
    this.support = new SupportTriageClient(client);
  }

  async evaluateAbandonment(req: types.AiEvaluateAbandonmentRequest): Promise<types.AiEvaluateAbandonmentResponse> {
    return this.client.request('POST', '/api/v1/ai/marketing/abandonment-action', req);
  }

  async semanticSearch(req: types.AiSemanticSearchRequest): Promise<types.AiSemanticSearchResponse> {
    return this.client.request('POST', '/api/v1/ai/semantic-search', req);
  }

  async getDynamicPrice(req: { productId: string; buyerId?: string; bypassCache?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/pricing', {
      product_id: req.productId,
      buyer_context_id: req.buyerId,
      bypass_cache: req.bypassCache,
    });
  }

  async getPricingRecommendation(recommendationId: string): Promise<any> {
    return this.client.request('GET', `/api/v1/ai/pricing/${recommendationId}`);
  }

  async getLatestPricing(productId: string): Promise<any> {
    return this.client.request('GET', `/api/v1/ai/pricing/product/${productId}/latest`);
  }

  async getInventoryForecast(req: types.AiGetInventoryForecastRequest): Promise<types.AiGetInventoryForecastResponse> {
    return this.client.request('POST', '/api/v1/ai/inventory-forecast', req);
  }

  async evaluateFraudRisk(req: types.AiEvaluateFraudRiskRequest): Promise<types.AiEvaluateFraudRiskResponse> {
    return this.client.request('POST', '/api/v1/ai/fraud-risk', req);
  }

  async getDemandForecast(req: types.AiGetDemandForecastRequest): Promise<types.AiGetDemandForecastResponse> {
    return this.client.request('POST', '/api/v1/ai/demand-forecast', req);
  }

  async getChurnRisk(req: types.AiGetChurnRiskRequest): Promise<types.AiGetChurnRiskResponse> {
    return this.client.request('POST', '/api/v1/ai/churn-risk', req);
  }

  async scoreImageQuality(req: types.AiScoreImageQualityRequest): Promise<types.AiScoreImageQualityResponse> {
    return this.client.request('POST', '/api/v1/ai/image-quality', req);
  }

  async getRecommendations(req: any): Promise<types.AiGetRecommendationsResponse> {
    return this.client.request('POST', '/api/v1/ai/recommendations', req);
  }

  async generatePos(req: types.GeneratePosRequest): Promise<types.GeneratePosResponse> {
    return this.client.request('POST', '/api/v1/ai/procurement/generate-pos', req);
  }

  async chat(message: string, context?: any): Promise<{ reply: string; suggestions?: string[] }> {
    return this.client.request('POST', '/api/v1/ai/chat', { message, context });
  }

  async parseRfp(payload: { document_text: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/sales/rfp/parse', payload);
  }

  async negotiateContract(payload: { contract_id: string; parameters: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/ai/contracts/negotiate', payload);
  }
}
