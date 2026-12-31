import { FabricApiClient } from './api';

export interface WebhookSubscription {
  id: string;
  url: string;
  status: 'active' | 'inactive' | 'disabled';
  events?: string[];
  secret?: string;
  created_at: string;
  updated_at?: string;
}

export interface CreateWebhookRequest {
  url: string;
  events?: string[];
  secret?: string;
}

export interface UpdateWebhookRequest {
  url?: string;
  status?: string;
}

export interface WebhookListResponse {
  items: WebhookSubscription[];
  total: number;
}

export class WebhookClient {
  constructor(private client: FabricApiClient) {}

  async create(req: CreateWebhookRequest): Promise<WebhookSubscription> {
    return this.client.request('POST', '/api/v1/webhooks', req);
  }

  async list(params?: { limit?: number; offset?: number }): Promise<WebhookListResponse> {
    const query = new URLSearchParams();
    if (params?.limit) query.set('limit', params.limit.toString());
    if (params?.offset) query.set('offset', params.offset.toString());
    const qs = query.toString() ? `?${query.toString()}` : '';
    return this.client.request('GET', `/api/v1/webhooks${qs}`);
  }

  async get(id: string): Promise<WebhookSubscription> {
    return this.client.request('GET', `/api/v1/webhooks/${id}`);
  }

  async update(id: string, req: UpdateWebhookRequest): Promise<WebhookSubscription> {
    return this.client.request('PATCH', `/api/v1/webhooks/${id}`, req);
  }

  async delete(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/webhooks/${id}`);
  }

  async testDelivery(id: string): Promise<{ delivered: boolean; latency_ms: number }> {
    return this.client.request('POST', `/api/v1/webhooks/${id}/test`);
  }

  async triggerRedelivery(id: string): Promise<{ success: boolean; message: string }> {
    return this.client.request('POST', `/api/v1/webhooks/${id}/redeliver`);
  }
}
