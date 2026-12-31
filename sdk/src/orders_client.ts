import { FabricApiClient } from './api';
import * as types from './types';

export class OrdersClient {
  constructor(private client: FabricApiClient) {}

  async getHistory(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/orders/history', req);
  }

  async getTrace(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/orders/trace', req);
  }

  async scheduleReplenishment(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/orders/replenish', req);
  }

  async sendApprovalNudge(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/orders/nudge', req);
  }
}
