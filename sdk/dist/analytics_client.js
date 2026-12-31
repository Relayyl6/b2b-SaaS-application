"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.AnalyticsClient = void 0;
class AnalyticsClient {
    constructor(client) {
        this.client = client;
    }
    // ── Dashboards ───────────────────────────────────────────────────────────
    async createDashboard(req) {
        return this.client.request('POST', '/api/v1/analytics/dashboards', req);
    }
    async listDashboards(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/dashboards${qs}`);
    }
    async getDashboard(id) {
        return this.client.request('GET', `/api/v1/analytics/dashboards/${id}`);
    }
    async updateDashboard(id, req) {
        return this.client.request('PATCH', `/api/v1/analytics/dashboards/${id}`, req);
    }
    async deleteDashboard(id) {
        return this.client.request('DELETE', `/api/v1/analytics/dashboards/${id}`);
    }
    async subscribeDashboard(id, req) {
        return this.client.request('POST', `/api/v1/analytics/dashboards/${id}/subscribe`, req || {});
    }
    // ── Cubes ────────────────────────────────────────────────────────────────
    async createCube(req) {
        return this.client.request('POST', '/api/v1/analytics/cubes', req);
    }
    async listCubes(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/cubes${qs}`);
    }
    async getCube(id) {
        return this.client.request('GET', `/api/v1/analytics/cubes/${id}`);
    }
    async updateCube(id, req) {
        return this.client.request('PATCH', `/api/v1/analytics/cubes/${id}`, req);
    }
    async deleteCube(id) {
        return this.client.request('DELETE', `/api/v1/analytics/cubes/${id}`);
    }
    // ── Transformations ──────────────────────────────────────────────────────
    async createTransformation(req) {
        return this.client.request('POST', '/api/v1/analytics/transformations', req);
    }
    async listTransformations(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/transformations${qs}`);
    }
    async getTransformation(id) {
        return this.client.request('GET', `/api/v1/analytics/transformations/${id}`);
    }
    async updateTransformation(id, req) {
        return this.client.request('PATCH', `/api/v1/analytics/transformations/${id}`, req);
    }
    async deleteTransformation(id) {
        return this.client.request('DELETE', `/api/v1/analytics/transformations/${id}`);
    }
    // ── Views ────────────────────────────────────────────────────────────────
    async createView(req) {
        return this.client.request('POST', '/api/v1/analytics/views', req);
    }
    async listViews(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/views${qs}`);
    }
    async getView(id) {
        return this.client.request('GET', `/api/v1/analytics/views/${id}`);
    }
    async updateView(id, req) {
        return this.client.request('PATCH', `/api/v1/analytics/views/${id}`, req);
    }
    async deleteView(id) {
        return this.client.request('DELETE', `/api/v1/analytics/views/${id}`);
    }
    async getSalesSummaryView() {
        return this.client.request('GET', '/api/v1/analytics/views/sales-summary');
    }
    async deployView(req) {
        return this.client.request('POST', '/api/v1/analytics/views/deploy', req);
    }
    // ── Query Engines ────────────────────────────────────────────────────────
    async executeAdhocQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/query/adhoc', req);
    }
    async executeQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/query', req);
    }
    async executeCostAwareQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/query/cost-aware', req);
    }
    async getZeroCopyQuery() {
        return this.client.request('GET', '/api/v1/analytics/query/zero-copy');
    }
    async executeCleanRoomQuery(req) {
        return this.client.request('POST', '/api/v1/analytics/clean-room/query', req);
    }
    // ── Reports ──────────────────────────────────────────────────────────────
    async generateReport(req) {
        return this.client.request('POST', '/api/v1/analytics/reports/generate', req);
    }
    async listReports(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/reports${qs}`);
    }
    async getReport(id) {
        return this.client.request('GET', `/api/v1/analytics/reports/${id}`);
    }
    async deleteReport(id) {
        return this.client.request('DELETE', `/api/v1/analytics/reports/${id}`);
    }
    // ── RFM Segmentation ─────────────────────────────────────────────────────
    async createRfmCluster(req) {
        return this.client.request('POST', '/api/v1/analytics/rfm-clusters', req);
    }
    async listRfmClusters(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/rfm-clusters${qs}`);
    }
    async getRfmCluster(id) {
        return this.client.request('GET', `/api/v1/analytics/rfm-clusters/${id}`);
    }
    async deleteRfmCluster(id) {
        return this.client.request('DELETE', `/api/v1/analytics/rfm-clusters/${id}`);
    }
    async createRfmScore(req) {
        return this.client.request('POST', '/api/v1/analytics/rfm-scores', req);
    }
    async listRfmScores(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/rfm-scores${qs}`);
    }
    // ── LTV Cohorts ──────────────────────────────────────────────────────────
    async createLtvCohort(req) {
        return this.client.request('POST', '/api/v1/analytics/ltv-cohorts', req);
    }
    async listLtvCohorts(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/ltv-cohorts${qs}`);
    }
    // ── Streams & Sessions ───────────────────────────────────────────────────
    async getActiveCartsStream() {
        return this.client.request('GET', '/api/v1/analytics/streams/active-carts');
    }
    async recordStreamSession(req) {
        return this.client.request('POST', '/api/v1/analytics/streams/sessions', req);
    }
    async deleteStreamSession(id) {
        return this.client.request('DELETE', `/api/v1/analytics/streams/sessions/${id}`);
    }
    // ── Pricing Margins ──────────────────────────────────────────────────────
    async getPricingMargins() {
        return this.client.request('GET', '/api/v1/analytics/pricing-margins');
    }
    async createPricingMarginConfig(req) {
        return this.client.request('POST', '/api/v1/analytics/pricing-margins/configs', req);
    }
    async listPricingMarginConfigs(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/pricing-margins/configs${qs}`);
    }
    // ── Anomalies ────────────────────────────────────────────────────────────
    async detectAnomalies() {
        return this.client.request('POST', '/api/v1/analytics/anomaly-detection', {});
    }
    async createAnomalyRule(req) {
        return this.client.request('POST', '/api/v1/analytics/anomaly-detection/rules', req);
    }
    async listAnomalyRules(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/anomaly-detection/rules${qs}`);
    }
    async getActiveAnomalies() {
        return this.client.request('GET', '/api/v1/analytics/anomalies/active');
    }
    // ── Retention & CLV ──────────────────────────────────────────────────────
    async getRetentionOverview() {
        return this.client.request('GET', '/api/v1/analytics/retention');
    }
    async createRetentionConfig(req) {
        return this.client.request('POST', '/api/v1/analytics/retention/configs', req);
    }
    async getClvOverview() {
        return this.client.request('GET', '/api/v1/analytics/clv');
    }
    async createClvConfig(req) {
        return this.client.request('POST', '/api/v1/analytics/clv/configs', req);
    }
    // ── Benchmarks ───────────────────────────────────────────────────────────
    async getBenchmarkOverview() {
        return this.client.request('GET', '/api/v1/analytics/benchmark');
    }
    async createBenchmark(req) {
        return this.client.request('POST', '/api/v1/analytics/benchmarks', req);
    }
    // ── ML Feature Store ─────────────────────────────────────────────────────
    async listMlFeatures(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/ml/features${qs}`);
    }
    async createMlFeature(req) {
        return this.client.request('POST', '/api/v1/analytics/ml/features', req);
    }
    // ── Sync & Pre-Warming ───────────────────────────────────────────────────
    async triggerSync() {
        return this.client.request('POST', '/api/v1/analytics/sync', {});
    }
    async triggerCachePredict(req) {
        return this.client.request('POST', '/api/v1/analytics/cache-predict', req);
    }
    // ── Quote Conversions ────────────────────────────────────────────────────
    async createQuoteConversion(req) {
        return this.client.request('POST', '/api/v1/analytics/quote-conversions', req);
    }
    async listQuoteConversions(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/analytics/quote-conversions${qs}`);
    }
    // ── Insights ─────────────────────────────────────────────────────────────
    async getRelationshipOpportunities() {
        return this.client.request('GET', '/api/v1/analytics/insights/relationships/opportunities');
    }
}
exports.AnalyticsClient = AnalyticsClient;
