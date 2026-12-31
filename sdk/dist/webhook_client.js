"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.WebhookClient = void 0;
class WebhookClient {
    constructor(client) {
        this.client = client;
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/webhooks', req);
    }
    async list(params) {
        const query = new URLSearchParams();
        if (params?.limit)
            query.set('limit', params.limit.toString());
        if (params?.offset)
            query.set('offset', params.offset.toString());
        const qs = query.toString() ? `?${query.toString()}` : '';
        return this.client.request('GET', `/api/v1/webhooks${qs}`);
    }
    async get(id) {
        return this.client.request('GET', `/api/v1/webhooks/${id}`);
    }
    async update(id, req) {
        return this.client.request('PATCH', `/api/v1/webhooks/${id}`, req);
    }
    async delete(id) {
        return this.client.request('DELETE', `/api/v1/webhooks/${id}`);
    }
    async testDelivery(id) {
        return this.client.request('POST', `/api/v1/webhooks/${id}/test`);
    }
    async triggerRedelivery(id) {
        return this.client.request('POST', `/api/v1/webhooks/${id}/redeliver`);
    }
}
exports.WebhookClient = WebhookClient;
