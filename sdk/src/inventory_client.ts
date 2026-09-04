import { FabricApiClient } from './api';
import * as types from './types';

export class InventoryClient {
  constructor(private client: FabricApiClient) {}

  async getHistory(req: types.InventoryGetHistoryRequest): Promise<types.InventoryGetHistoryResponse> {
    return this.client.request('POST', '/api/v1/inventory/history', req);
  }

  async getForecast(req: types.InventoryGetForecastRequest): Promise<types.InventoryGetForecastResponse> {
    return this.client.request('POST', '/api/v1/inventory/forecast', req);
  }
}
