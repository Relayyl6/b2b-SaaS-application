import { FabricApiClient } from './api';
import { AiClient } from './client';
import { CrmClient } from './crm_client';
import { CatalogClient } from './catalog_client';
import { OrdersClient } from './orders_client';
import { InventoryClient } from './inventory_client';
export class FabricSDK {
    constructor(apiKey, baseUrl) {
        const apiClient = new FabricApiClient({ apiKey, baseUrl });
        this.ai = new AiClient(apiClient);
        this.search = this.ai;
        this.marketing = this.ai;
        this.crm = new CrmClient(apiClient);
        this.catalog = new CatalogClient(apiClient);
        this.orders = new OrdersClient(apiClient);
        this.inventory = new InventoryClient(apiClient);
    }
}
