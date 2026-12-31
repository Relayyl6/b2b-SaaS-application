"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.InfrastructureClient = void 0;
class InfrastructureClient {
    constructor(client) {
        this.client = client;
    }
    // ── Compute Functions ──────────────────────────────────────────────────
    async createFunction(req) {
        return this.client.request('POST', '/api/v1/infrastructure/compute/functions', req);
    }
    async listFunctions() {
        return this.client.request('GET', '/api/v1/infrastructure/compute/functions');
    }
    async getFunction(id) {
        return this.client.request('GET', `/api/v1/infrastructure/compute/functions/${id}`);
    }
    async updateFunction(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/compute/functions/${id}`, req);
    }
    async deleteFunction(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/compute/functions/${id}`);
    }
    // ── Warehouses ─────────────────────────────────────────────────────────
    async createWarehouse(req) {
        return this.client.request('POST', '/api/v1/infrastructure/warehouses', req);
    }
    async listWarehouses() {
        return this.client.request('GET', '/api/v1/infrastructure/warehouses');
    }
    async getWarehouse(id) {
        return this.client.request('GET', `/api/v1/infrastructure/warehouses/${id}`);
    }
    async updateWarehouse(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/warehouses/${id}`, req);
    }
    async deleteWarehouse(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/warehouses/${id}`);
    }
    // ── Shards & Quotas ────────────────────────────────────────────────────
    async rebalanceShards(req) {
        return this.client.request('POST', '/api/v1/infrastructure/shards/rebalance', req || {});
    }
    async listShards() {
        return this.client.request('GET', '/api/v1/infrastructure/shards');
    }
    async getShard(id) {
        return this.client.request('GET', `/api/v1/infrastructure/shards/${id}`);
    }
    async deleteShard(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/shards/${id}`);
    }
    async createQuota(req) {
        return this.client.request('POST', '/api/v1/infrastructure/quotas', req);
    }
    async getCurrentQuota() {
        return this.client.request('GET', '/api/v1/infrastructure/quotas/current');
    }
    async getQuota(id) {
        return this.client.request('GET', `/api/v1/infrastructure/quotas/${id}`);
    }
    async updateQuota(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/quotas/${id}`, req);
    }
    async deleteQuota(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/quotas/${id}`);
    }
    // ── Outbox Engine ──────────────────────────────────────────────────────
    async getOutboxMetrics() {
        return this.client.request('GET', '/api/v1/infrastructure/outbox/metrics');
    }
    async listOutboxJobs() {
        return this.client.request('GET', '/api/v1/infrastructure/outbox/jobs');
    }
    async getOutboxJob(id) {
        return this.client.request('GET', `/api/v1/infrastructure/outbox/jobs/${id}`);
    }
    async deleteOutboxJob(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/outbox/jobs/${id}`);
    }
    // ── CDC & Edge Sync ────────────────────────────────────────────────────
    async getCdcStatus() {
        return this.client.request('GET', '/api/v1/infrastructure/cdc/status');
    }
    async createCdcConfig(req) {
        return this.client.request('POST', '/api/v1/infrastructure/cdc/configs', req);
    }
    async listCdcConfigs() {
        return this.client.request('GET', '/api/v1/infrastructure/cdc/configs');
    }
    async getCdcConfig(id) {
        return this.client.request('GET', `/api/v1/infrastructure/cdc/configs/${id}`);
    }
    async updateCdcConfig(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/cdc/configs/${id}`, req);
    }
    async deleteCdcConfig(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/cdc/configs/${id}`);
    }
    async triggerEdgeSync(req) {
        return this.client.request('POST', '/api/v1/infrastructure/edge/sync', req);
    }
    async listEdgeSyncJobs() {
        return this.client.request('GET', '/api/v1/infrastructure/edge/sync/jobs');
    }
    async getEdgeSyncJob(id) {
        return this.client.request('GET', `/api/v1/infrastructure/edge/sync/jobs/${id}`);
    }
    async deleteEdgeSyncJob(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/edge/sync/jobs/${id}`);
    }
    // ── Replication & IoT ──────────────────────────────────────────────────
    async triggerReplicationSync() {
        return this.client.request('POST', '/api/v1/infrastructure/replication/sync', {});
    }
    async createReplicationConfig(req) {
        return this.client.request('POST', '/api/v1/infrastructure/replication/configs', req);
    }
    async listReplicationConfigs() {
        return this.client.request('GET', '/api/v1/infrastructure/replication/configs');
    }
    async getReplicationConfig(id) {
        return this.client.request('GET', `/api/v1/infrastructure/replication/configs/${id}`);
    }
    async updateReplicationConfig(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/replication/configs/${id}`, req);
    }
    async deleteReplicationConfig(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/replication/configs/${id}`);
    }
    async recordIotTelemetry(req) {
        return this.client.request('POST', '/api/v1/infrastructure/iot/telemetry', req);
    }
    async createIotDevice(req) {
        return this.client.request('POST', '/api/v1/infrastructure/iot/devices', req);
    }
    async listIotDevices() {
        return this.client.request('GET', '/api/v1/infrastructure/iot/devices');
    }
    async getIotDevice(id) {
        return this.client.request('GET', `/api/v1/infrastructure/iot/devices/${id}`);
    }
    async updateIotDevice(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/iot/devices/${id}`, req);
    }
    async deleteIotDevice(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/iot/devices/${id}`);
    }
    // ── ERP Ingest & DB Tuning ─────────────────────────────────────────────
    async ingestErpInventory(req) {
        return this.client.request('POST', '/api/v1/infrastructure/ingest/erp/inventory', req);
    }
    async listIngestJobs() {
        return this.client.request('GET', '/api/v1/infrastructure/ingest/jobs');
    }
    async getIngestJob(id) {
        return this.client.request('GET', `/api/v1/infrastructure/ingest/jobs/${id}`);
    }
    async deleteIngestJob(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/ingest/jobs/${id}`);
    }
    async getTuningRecommendations() {
        return this.client.request('GET', '/api/v1/infrastructure/db/tuning-recommendations');
    }
    async createDbTuningRule(req) {
        return this.client.request('POST', '/api/v1/infrastructure/db/tuning-rules', req);
    }
    async listDbTuningRules() {
        return this.client.request('GET', '/api/v1/infrastructure/db/tuning-rules');
    }
    async getDbTuningRule(id) {
        return this.client.request('GET', `/api/v1/infrastructure/db/tuning-rules/${id}`);
    }
    async updateDbTuningRule(id, req) {
        return this.client.request('PATCH', `/api/v1/infrastructure/db/tuning-rules/${id}`, req);
    }
    async deleteDbTuningRule(id) {
        return this.client.request('DELETE', `/api/v1/infrastructure/db/tuning-rules/${id}`);
    }
}
exports.InfrastructureClient = InfrastructureClient;
