import { FabricApiClient } from './api';
import * as types from './types';

export class AiClient {
  constructor(private client: FabricApiClient) {}

  async semanticSearch(req: types.AiSemanticSearchRequest): Promise<types.AiSemanticSearchResponse> {
    return this.client.request('POST', '/api/v1/ai/semantic-search', req);
  }
  async getDynamicPrice(req: types.AiGetDynamicPriceRequest): Promise<types.AiGetDynamicPriceResponse> {
    return this.client.request('POST', '/api/v1/ai/dynamic-price', req);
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
  async getRecommendations(req: types.AiGetRecommendationsRequest): Promise<types.AiGetRecommendationsResponse> {
    return this.client.request('POST', '/api/v1/ai/recommendations', req);
  }
}
