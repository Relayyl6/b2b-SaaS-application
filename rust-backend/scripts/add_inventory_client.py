import os

types_add = '''
export interface InventoryGetHistoryRequest { product_id: string; }
export interface InventoryGetHistoryResponse { history: any[]; }

export interface InventoryGetForecastRequest { product_id: string; days: number; }
export interface InventoryGetForecastResponse { forecast: any[]; }
'''
with open('../sdk/src/types.ts', 'a', encoding='utf-8') as f:
    f.write(types_add)

inv_client = '''import { FabricApiClient } from './api';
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
'''
open('../sdk/src/inventory_client.ts', 'w', encoding='utf-8').write(inv_client)

sdk_path = '../sdk/src/sdk.ts'
sdk = open(sdk_path, encoding='utf-8').read()
sdk = sdk.replace("import { OrdersClient } from './orders_client';", "import { OrdersClient } from './orders_client';\nimport { InventoryClient } from './inventory_client';")
sdk = sdk.replace("public orders: OrdersClient;", "public orders: OrdersClient;\n  public inventory: InventoryClient;")
sdk = sdk.replace("this.orders = new OrdersClient(apiClient);", "this.orders = new OrdersClient(apiClient);\n    this.inventory = new InventoryClient(apiClient);")
open(sdk_path, 'w', encoding='utf-8').write(sdk)

with open('../sdk/src/index.ts', 'a', encoding='utf-8') as f:
    f.write("\nexport * from './inventory_client';\n")
