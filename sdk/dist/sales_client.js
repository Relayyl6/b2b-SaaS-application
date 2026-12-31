"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.SalesClient = void 0;
class SalesClient {
    constructor(client) {
        this.client = client;
    }
    /**
     * Predictive Lead Scoring for B2B Sales
     */
    async scoreLead(req) {
        return this.client.request('POST', '/api/v1/ai/sales/score-lead', req);
    }
}
exports.SalesClient = SalesClient;
