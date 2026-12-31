"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.SupportClient = void 0;
class SupportClient {
    constructor(client) {
        this.client = client;
    }
    async triageTicket(req) {
        return this.client.request('POST', '/api/v1/ai/support/triage', req);
    }
    async createSupportCategory(req) {
        return this.client.request('POST', '/api/v1/ai/support/category', req);
    }
    async listSupportCategories() {
        return this.client.request('GET', '/api/v1/ai/support/categories');
    }
    async triageWebhook(req) {
        return this.client.request('POST', '/api/v1/ai/support/triage/webhook', req);
    }
    async getTriageAnalytics(period) {
        return this.client.request('GET', `/api/v1/ai/support/triage/analytics${period ? `?period=${period}` : ''}`);
    }
}
exports.SupportClient = SupportClient;
