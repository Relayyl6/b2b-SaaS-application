"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.FabricApiClient = void 0;
class FabricApiClient {
    constructor(opts) {
        this.apiKey = opts.apiKey;
        this.baseUrl = opts.baseUrl || 'http://localhost:8080';
        this.tenantId = opts.tenantId;
    }
    async request(method, path, body) {
        const headers = {
            'Content-Type': 'application/json',
            'Authorization': 'Bearer ' + this.apiKey
        };
        if (this.tenantId) {
            headers['x-tenant-id'] = this.tenantId;
        }
        const res = await fetch(this.baseUrl + path, {
            method,
            headers,
            body: body && method !== 'GET' ? JSON.stringify(body) : undefined
        });
        if (!res.ok) {
            throw new Error('API Error: ' + res.status + ' ' + res.statusText);
        }
        return res.json();
    }
}
exports.FabricApiClient = FabricApiClient;
