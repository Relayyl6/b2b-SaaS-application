import { FabricApiClient } from './api';
import { AiClient } from './client';
import { CrmClient } from './crm_client';
import { CatalogClient } from './catalog_client';
import { OrdersClient } from './orders_client';
import { InventoryClient } from './inventory_client';

export class ECommerceSDK {
  public ai: AiClient;
  public crm: CrmClient;
  public catalog: CatalogClient;
  public orders: OrdersClient;
  public inventory: InventoryClient;

  constructor(apiKey: string, baseUrl?: string) {
    const apiClient = new FabricApiClient({ apiKey, baseUrl });
    this.ai = new AiClient(apiClient);
    this.crm = new CrmClient(apiClient);
    this.catalog = new CatalogClient(apiClient);
    this.orders = new OrdersClient(apiClient);
    this.inventory = new InventoryClient(apiClient);
  }
}
