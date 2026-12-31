"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.OrdersClient = void 0;
class OrdersClient {
    constructor(client) {
        this.client = client;
    }
    async getHistory(req) {
        return this.client.request('POST', '/api/v1/orders/history', req);
    }
    async getTrace(req) {
        return this.client.request('POST', '/api/v1/orders/trace', req);
    }
    async scheduleReplenishment(req) {
        return this.client.request('POST', '/api/v1/orders/replenish', req);
    }
    async sendApprovalNudge(req) {
        return this.client.request('POST', '/api/v1/orders/nudge', req);
    }
}
exports.OrdersClient = OrdersClient;
