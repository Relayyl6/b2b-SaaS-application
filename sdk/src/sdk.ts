import { FabricApiClient } from './api';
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

export class Fabric {
  public search: AiClient;
  public marketing: AiClient;

  public ai: AiClient;
  public crm: CrmClient;
  public catalog: CatalogClient;
  public orders: OrdersClient;
  public inventory: InventoryClient;
  public support: SupportClient;
  public sales: SalesClient;
  public rfq: RfqClient;
  public growth: GrowthClient;
  public data: DataClient;
  public commerce: CommerceClient;
  public infrastructure: InfrastructureClient;
  public security: SecurityClient;
  public analytics: AnalyticsClient;
  public webhooks: WebhookClient;

  constructor(options: FabricOptions) {
    const baseUrl = options.baseUrl || (options.environment === 'production' ? 'https://api.caas-platform.com/v1' : 'http://localhost:8080');
    const apiClient = new FabricApiClient({ apiKey: options.apiKey, baseUrl, tenantId: options.tenantId });
    this.ai = new AiClient(apiClient);
    this.search = this.ai;
    this.marketing = this.ai;
    this.crm = new CrmClient(apiClient);
    this.catalog = new CatalogClient(apiClient);
    this.orders = new OrdersClient(apiClient);
    this.inventory = new InventoryClient(apiClient);
    this.support = new SupportClient(apiClient);
    this.sales = new SalesClient(apiClient);
    this.rfq = new RfqClient(apiClient);
    this.growth = new GrowthClient(apiClient);
    this.data = new DataClient(apiClient);
    this.commerce = new CommerceClient(apiClient);
    this.infrastructure = new InfrastructureClient(apiClient);
    this.security = new SecurityClient(apiClient);
    this.analytics = new AnalyticsClient(apiClient);
    this.webhooks = new WebhookClient(apiClient);
  }
}
