"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.RfqClient = void 0;
class RfqClient {
    constructor(client) {
        this.client = client;
    }
    async create(req) {
        return this.client.request('POST', '/api/v1/commerce/rfqs', req);
    }
    async list(query) {
        return this.client.request('GET', '/api/v1/commerce/rfqs', query);
    }
    async get(id) {
        return this.client.request('GET', `/api/v1/commerce/rfqs/${id}`);
    }
    async update(id, req) {
        return this.client.request('PATCH', `/api/v1/commerce/rfqs/${id}`, req);
    }
    async submit(id, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/${id}/submit`, req);
    }
    async approve(id, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/${id}/approve`, req);
    }
    async reject(id, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/${id}/reject`, req);
    }
    async cancel(id, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/${id}/cancel`, req);
    }
    async createQuote(id, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/${id}/quotes`, req);
    }
    async submitQuote(quoteId, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/quotes/${quoteId}/submit`, req);
    }
    async acceptQuote(quoteId, req) {
        return this.client.request('POST', `/api/v1/commerce/rfqs/quotes/${quoteId}/accept`, req);
    }
    async getAuditLog(id) {
        return this.client.request('GET', `/api/v1/commerce/rfqs/${id}/audit-log`);
    }
}
exports.RfqClient = RfqClient;
