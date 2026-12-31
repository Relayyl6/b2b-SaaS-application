import { FabricApiClient } from './api';
import * as types from './types';

export class SupportClient {
  constructor(private client: FabricApiClient) {}

  async triageTicket(req: types.AiSupportTriageRequest): Promise<types.AiSupportTriageResponse> {
    return this.client.request('POST', '/api/v1/ai/support/triage', req);
  }

  async createSupportCategory(req: types.TicketCategory): Promise<types.CategoryCreatedResponse> {
    return this.client.request('POST', '/api/v1/ai/support/category', req);
  }

  async listSupportCategories(): Promise<types.TicketCategory[]> {
    return this.client.request('GET', '/api/v1/ai/support/categories');
  }

  async triageWebhook(req: any): Promise<types.TicketProcessedResponse> {
    return this.client.request('POST', '/api/v1/ai/support/triage/webhook', req);
  }

  async getTriageAnalytics(period?: string): Promise<types.TriageAnalyticsResponse> {
    return this.client.request('GET', `/api/v1/ai/support/triage/analytics${period ? `?period=${period}` : ''}`);
  }
}
