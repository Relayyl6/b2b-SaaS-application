import { FabricApiClient } from './api';
import * as types from './types';

export class CrmClient {
  constructor(private client: FabricApiClient) {}

  async scoreLead(req: types.CrmScoreLeadRequest): Promise<types.CrmScoreLeadResponse> {
    return this.client.request('POST', '/api/v1/crm/score-lead', req);
  }
  async triggerCartRecovery(req: types.CrmTriggerCartRecoveryRequest): Promise<types.CrmTriggerCartRecoveryResponse> {
    return this.client.request('POST', '/api/v1/crm/cart-recovery', req);
  }
  async analyzeCsat(req: types.CrmAnalyzeCsatRequest): Promise<types.CrmAnalyzeCsatResponse> {
    return this.client.request('POST', '/api/v1/crm/analyze-csat', req);
  }

  async predictChurn(req: types.CrmPredictChurnRequest): Promise<types.CrmPredictChurnResponse> {
    return this.client.request('POST', '/api/v1/crm/predict-churn', req);
  }
}
