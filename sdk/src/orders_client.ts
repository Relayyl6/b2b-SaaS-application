import { FabricApiClient } from './api';
import * as types from './types';

export class OrdersClient {
  constructor(private client: FabricApiClient) {}

  async getHistory(req: types.OrdersGetHistoryRequest): Promise<types.OrdersGetHistoryResponse> {
    return this.client.request('POST', '/api/v1/orders/history', req);
  }

  async getTrace(req: types.OrdersGetTraceRequest): Promise<types.OrdersGetTraceResponse> {
    return this.client.request('POST', '/api/v1/orders/trace', req);
  }

  async scheduleReplenishment(req: types.OrdersScheduleReplenishmentRequest): Promise<types.OrdersScheduleReplenishmentResponse> {
    return this.client.request('POST', '/api/v1/orders/replenish', req);
  }

  async sendApprovalNudge(req: types.OrdersSendApprovalNudgeRequest): Promise<types.OrdersSendApprovalNudgeResponse> {
    return this.client.request('POST', '/api/v1/orders/nudge', req);
  }
}
