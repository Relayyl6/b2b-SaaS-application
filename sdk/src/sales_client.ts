import { FabricApiClient } from './api';
import * as types from './types';

export class SalesClient {
  constructor(private client: FabricApiClient) {}

  /**
   * Predictive Lead Scoring for B2B Sales
   */
  async scoreLead(req: types.ScoreLeadRequest): Promise<types.ScoreLeadResponse> {
    return this.client.request('POST', '/api/v1/ai/sales/score-lead', req);
  }
}
