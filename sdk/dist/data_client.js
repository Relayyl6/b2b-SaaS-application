"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.DataClient = void 0;
class DataClient {
    constructor(client) {
        this.client = client;
    }
    // ── ETL Pipelines ──────────────────────────────────────────────────────
    async createEtlPipeline(req) {
        return this.client.request('POST', '/api/v1/data/etl/pipelines', req);
    }
    async listEtlPipelines() {
        return this.client.request('GET', '/api/v1/data/etl/pipelines');
    }
    async getEtlPipeline(id) {
        return this.client.request('GET', `/api/v1/data/etl/pipelines/${id}`);
    }
    async updateEtlPipeline(id, req) {
        return this.client.request('PATCH', `/api/v1/data/etl/pipelines/${id}`, req);
    }
    async deleteEtlPipeline(id) {
        return this.client.request('DELETE', `/api/v1/data/etl/pipelines/${id}`);
    }
    async runEtlPipeline(id, req) {
        return this.client.request('POST', `/api/v1/data/etl/pipelines/${id}/run`, req || {});
    }
    async updatePipelineRoutingRules(id, req) {
        return this.client.request('PUT', `/api/v1/data/etl/pipelines/${id}/routing-rules`, req);
    }
    // ── Event Schemas ──────────────────────────────────────────────────────
    async createEventSchema(req) {
        return this.client.request('POST', '/api/v1/data/events/schema', req);
    }
    async listEventSchemas() {
        return this.client.request('GET', '/api/v1/data/events/schema');
    }
    async getEventSchema(id) {
        return this.client.request('GET', `/api/v1/data/events/schema/${id}`);
    }
    async updateEventSchema(id, req) {
        return this.client.request('PATCH', `/api/v1/data/events/schema/${id}`, req);
    }
    async deleteEventSchema(id) {
        return this.client.request('DELETE', `/api/v1/data/events/schema/${id}`);
    }
    // ── Schema Registry ────────────────────────────────────────────────────
    async createSchema(req) {
        return this.client.request('POST', '/api/v1/data/schemas', req);
    }
    async listSchemas() {
        return this.client.request('GET', '/api/v1/data/schemas');
    }
    async getSchema(id) {
        return this.client.request('GET', `/api/v1/data/schemas/${id}`);
    }
    async updateSchema(id, req) {
        return this.client.request('PATCH', `/api/v1/data/schemas/${id}`, req);
    }
    async deleteSchema(id) {
        return this.client.request('DELETE', `/api/v1/data/schemas/${id}`);
    }
    async inferSchema(req) {
        return this.client.request('POST', '/api/v1/data/schema/infer', req);
    }
    async evolveSchema(req) {
        return this.client.request('POST', '/api/v1/data/schema/evolve', req);
    }
    // ── Segments ───────────────────────────────────────────────────────────
    async createSegment(req) {
        return this.client.request('POST', '/api/v1/data/segments', req);
    }
    async listSegments() {
        return this.client.request('GET', '/api/v1/data/segments');
    }
    async getSegment(id) {
        return this.client.request('GET', `/api/v1/data/segments/${id}`);
    }
    async updateSegment(id, req) {
        return this.client.request('PATCH', `/api/v1/data/segments/${id}`, req);
    }
    async deleteSegment(id) {
        return this.client.request('DELETE', `/api/v1/data/segments/${id}`);
    }
    async evaluateClickstream(req) {
        return this.client.request('POST', '/api/v1/data/segments/clickstream', req);
    }
    async evaluateSegment(req) {
        return this.client.request('POST', '/api/v1/data/segments/evaluate', req);
    }
    // ── Exports & Data Lake ────────────────────────────────────────────────
    async exportFlight(req) {
        return this.client.request('POST', '/api/v1/data/exports/flight', req);
    }
    async exportParquet(req) {
        return this.client.request('POST', '/api/v1/data/exports/parquet', req);
    }
    async triggerDatalakeExport(req) {
        return this.client.request('POST', '/api/v1/data/datalake/export', req);
    }
    async listDatalakeExports() {
        return this.client.request('GET', '/api/v1/data/datalake/exports');
    }
    // ── Lineage & Rules ────────────────────────────────────────────────────
    async getLineage() {
        return this.client.request('GET', '/api/v1/data/lineage');
    }
    async getFieldLineage(field) {
        return this.client.request('GET', `/api/v1/data/lineage/${field}`);
    }
    async createLineageRule(req) {
        return this.client.request('POST', '/api/v1/data/lineage/rules', req);
    }
    // ── Data Quality & Cleanse ─────────────────────────────────────────────
    async createCleanseJob(req) {
        return this.client.request('POST', '/api/v1/data/cleanse', req);
    }
    async runDataQualityScan(req) {
        return this.client.request('POST', '/api/v1/data/data-quality/scan', req);
    }
    // ── Federated Queries & Anomalies ──────────────────────────────────────
    async createFederatedQuery(req) {
        return this.client.request('POST', '/api/v1/data/federated-queries', req);
    }
    async createAnomalyDetector(req) {
        return this.client.request('POST', '/api/v1/data/anomalies', req);
    }
}
exports.DataClient = DataClient;
