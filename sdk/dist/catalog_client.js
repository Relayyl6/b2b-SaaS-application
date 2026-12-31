"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.CatalogClient = void 0;
class CatalogClient {
    constructor(client) {
        this.client = client;
    }
    // ── 3D Asset Processing ──────────────────────────────────────────────────
    async generate3DAsset(req) {
        return this.client.request('POST', '/api/v1/catalog/3d-assets', req);
    }
    async list3DAssets(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/3d-assets${qs}`);
    }
    async get3DAsset(id) {
        return this.client.request('GET', `/api/v1/catalog/3d-assets/${id}`);
    }
    async update3DAsset(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/3d-assets/${id}`, req);
    }
    async delete3DAsset(id) {
        return this.client.request('DELETE', `/api/v1/catalog/3d-assets/${id}`);
    }
    async get3DAssetStatus(id) {
        return this.client.request('GET', `/api/v1/catalog/3d-assets/${id}/status`);
    }
    async cancel3DAsset(id) {
        return this.client.request('POST', `/api/v1/catalog/3d-assets/${id}/cancel`, {});
    }
    async retry3DAsset(id) {
        return this.client.request('POST', `/api/v1/catalog/3d-assets/${id}/retry`, {});
    }
    // ── Neural Radiance Field (NeRF) Renders ─────────────────────────────────
    async createNeuralRender(req) {
        return this.client.request('POST', '/api/v1/catalog/neural-renders', req);
    }
    async listNeuralRenders(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/neural-renders${qs}`);
    }
    async getNeuralRender(id) {
        return this.client.request('GET', `/api/v1/catalog/neural-renders/${id}`);
    }
    async deleteNeuralRender(id) {
        return this.client.request('DELETE', `/api/v1/catalog/neural-renders/${id}`);
    }
    // ── Automated Tagging & Tag Rules ─────────────────────────────────────────
    async autoTagProduct(req) {
        return this.client.request('POST', '/api/v1/catalog/auto-tag', req);
    }
    async autoTagImage(req) {
        return this.client.request('POST', '/api/v1/catalog/auto-tag-image', req);
    }
    async createTagRule(req) {
        return this.client.request('POST', '/api/v1/catalog/tag-rules', req);
    }
    async listTagRules(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/tag-rules${qs}`);
    }
    async getTagRule(id) {
        return this.client.request('GET', `/api/v1/catalog/tag-rules/${id}`);
    }
    async updateTagRule(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/tag-rules/${id}`, req);
    }
    async deleteTagRule(id) {
        return this.client.request('DELETE', `/api/v1/catalog/tag-rules/${id}`);
    }
    // ── Semantic Search & Configs ─────────────────────────────────────────────
    async semanticSearch(req) {
        return this.client.request('POST', '/api/v1/catalog/semantic-search', req);
    }
    async createSearchConfig(req) {
        return this.client.request('POST', '/api/v1/catalog/search-configs', req);
    }
    async listSearchConfigs(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/search-configs${qs}`);
    }
    async getSearchConfig(id) {
        return this.client.request('GET', `/api/v1/catalog/search-configs/${id}`);
    }
    async updateSearchConfig(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/search-configs/${id}`, req);
    }
    async deleteSearchConfig(id) {
        return this.client.request('DELETE', `/api/v1/catalog/search-configs/${id}`);
    }
    // ── Cross-Sells & Affinity Rules ──────────────────────────────────────────
    async listCrossSells(query) {
        const q = new URLSearchParams();
        if (query?.sku)
            q.set('sku', query.sku);
        if (query?.category)
            q.set('category', query.category);
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/cross-sells${qs}`);
    }
    async createCrossSellRule(req) {
        return this.client.request('POST', '/api/v1/catalog/cross-sell-rules', req);
    }
    async listCrossSellRules(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/cross-sell-rules${qs}`);
    }
    async getCrossSellRule(id) {
        return this.client.request('GET', `/api/v1/catalog/cross-sell-rules/${id}`);
    }
    async updateCrossSellRule(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/cross-sell-rules/${id}`, req);
    }
    async deleteCrossSellRule(id) {
        return this.client.request('DELETE', `/api/v1/catalog/cross-sell-rules/${id}`);
    }
    // ── Personalized Catalogs & Buyer Indices ────────────────────────────────
    async buildPersonalizedIndex(req) {
        return this.client.request('POST', '/api/v1/catalog/personalized-index/build', req);
    }
    async createPersonalizedIndex(req) {
        return this.client.request('POST', '/api/v1/catalog/personalized-indices', req);
    }
    async listPersonalizedIndices(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/personalized-indices${qs}`);
    }
    async getPersonalizedIndex(id) {
        return this.client.request('GET', `/api/v1/catalog/personalized-indices/${id}`);
    }
    async updatePersonalizedIndex(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/personalized-indices/${id}`, req);
    }
    async deletePersonalizedIndex(id) {
        return this.client.request('DELETE', `/api/v1/catalog/personalized-indices/${id}`);
    }
    // ── Multi-Tenant Table Partitioning ───────────────────────────────────────
    async configurePartitioning(req) {
        return this.client.request('POST', '/api/v1/catalog/partitioning/configure', req);
    }
    async createPartitioningPolicy(req) {
        return this.client.request('POST', '/api/v1/catalog/partitioning', req);
    }
    async listPartitioningPolicies(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/catalog/partitioning${qs}`);
    }
    async getPartitioningPolicy(id) {
        return this.client.request('GET', `/api/v1/catalog/partitioning/${id}`);
    }
    async updatePartitioningPolicy(id, req) {
        return this.client.request('PATCH', `/api/v1/catalog/partitioning/${id}`, req);
    }
    async deletePartitioningPolicy(id) {
        return this.client.request('DELETE', `/api/v1/catalog/partitioning/${id}`);
    }
}
exports.CatalogClient = CatalogClient;
