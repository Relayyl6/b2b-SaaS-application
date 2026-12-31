import { FabricApiClient } from './api';
import * as types from './types';

export class InventoryClient {
  constructor(private client: FabricApiClient) {}

  async getHistory(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/inventory/history', req);
  }

  async getForecast(req: any): Promise<any> {
    return this.client.request('POST', '/api/v1/inventory/forecast', req);
  }
}
