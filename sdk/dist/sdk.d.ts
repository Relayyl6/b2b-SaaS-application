import { AiClient } from './client';
import { CrmClient } from './crm_client';
import { CatalogClient } from './catalog_client';
import { OrdersClient } from './orders_client';
import { InventoryClient } from './inventory_client';
import { SupportClient } from './support_client';
import { SalesClient } from './sales_client';
import { RfqClient } from './rfq_client';
import { GrowthClient } from './growth_client';
import { DataClient } from './data_client';
import { CommerceClient } from './commerce_client';
import { InfrastructureClient } from './infra_client';
import { SecurityClient } from './security_client';
import { AnalyticsClient } from './analytics_client';
import { WebhookClient } from './webhook_client';
export interface FabricOptions {
    apiKey: string;
    tenantId?: string;
    environment?: 'sandbox' | 'production';
    baseUrl?: string;
}
export declare class Fabric {
    search: AiClient;
    marketing: AiClient;
    ai: AiClient;
    crm: CrmClient;
    catalog: CatalogClient;
    orders: OrdersClient;
    inventory: InventoryClient;
    support: SupportClient;
    sales: SalesClient;
    rfq: RfqClient;
    growth: GrowthClient;
    data: DataClient;
    commerce: CommerceClient;
    infrastructure: InfrastructureClient;
    security: SecurityClient;
    analytics: AnalyticsClient;
    webhooks: WebhookClient;
    constructor(options: FabricOptions);
}
