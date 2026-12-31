"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.InventoryClient = void 0;
class InventoryClient {
    constructor(client) {
        this.client = client;
    }
    async getHistory(req) {
        return this.client.request('POST', '/api/v1/inventory/history', req);
    }
    async getForecast(req) {
        return this.client.request('POST', '/api/v1/inventory/forecast', req);
    }
}
exports.InventoryClient = InventoryClient;
