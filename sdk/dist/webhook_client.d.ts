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
export declare class WebhookClient {
    private client;
    constructor(client: FabricApiClient);
    create(req: CreateWebhookRequest): Promise<WebhookSubscription>;
    list(params?: {
        limit?: number;
        offset?: number;
    }): Promise<WebhookListResponse>;
    get(id: string): Promise<WebhookSubscription>;
    update(id: string, req: UpdateWebhookRequest): Promise<WebhookSubscription>;
    delete(id: string): Promise<void>;
    testDelivery(id: string): Promise<{
        delivered: boolean;
        latency_ms: number;
    }>;
    triggerRedelivery(id: string): Promise<{
        success: boolean;
        message: string;
    }>;
}
