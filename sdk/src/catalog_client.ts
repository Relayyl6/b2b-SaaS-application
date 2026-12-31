import { FabricApiClient } from './api';

export interface Asset3D {
  id: string;
  name: string;
  source_url: string;
  target_formats: string[];
  lod_levels: number[];
  status: string;
  created_at: string;
}

export interface NeuralRenderJob {
  id: string;
  asset_id: string;
  prompt: string;
  camera_angle?: string;
  resolution?: string;
  status: string;
  render_url?: string;
  created_at: string;
}

export interface TagRule {
  id: string;
  rule_name: string;
  category: string;
  keywords: string[];
  target_tags: string[];
  is_active: boolean;
  created_at: string;
}

export interface SearchConfig {
  id: string;
  index_name: string;
  model: string;
  dimensions: number;
  metric: string;
  is_active: boolean;
  created_at: string;
}

export interface CrossSellRule {
  id: string;
  source_category: string;
  target_category: string;
  min_order_value?: number;
  boost_factor?: number;
  is_active: boolean;
  created_at: string;
}

export interface PersonalizedIndex {
  id: string;
  buyer_group_id: string;
  custom_fields?: Record<string, any>;
  status: string;
  version: string;
  created_at: string;
}

export interface PartitionPolicy {
  id: string;
  table_name: string;
  partition_strategy: string;
  partition_key: string;
  is_active: boolean;
  created_at: string;
}

export class CatalogClient {
  constructor(private client: FabricApiClient) {}

  // ── 3D Asset Processing ──────────────────────────────────────────────────
  async generate3DAsset(req: {
    name: string;
    source_url: string;
    target_formats?: string[];
    lod_levels?: number[];
  }): Promise<Asset3D> {
    return this.client.request('POST', '/api/v1/catalog/3d-assets', req);
  }

  async list3DAssets(query?: { page?: number; limit?: number }): Promise<{ items: Asset3D[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/3d-assets${qs}`);
  }

  async get3DAsset(id: string): Promise<Asset3D> {
    return this.client.request('GET', `/api/v1/catalog/3d-assets/${id}`);
  }

  async update3DAsset(id: string, req: { name?: string; status?: string; target_formats?: string[] }): Promise<Asset3D> {
    return this.client.request('PATCH', `/api/v1/catalog/3d-assets/${id}`, req);
  }

  async delete3DAsset(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/3d-assets/${id}`);
  }

  async get3DAssetStatus(id: string): Promise<{ id: string; status: string; progress: number }> {
    return this.client.request('GET', `/api/v1/catalog/3d-assets/${id}/status`);
  }

  async cancel3DAsset(id: string): Promise<{ id: string; status: string }> {
    return this.client.request('POST', `/api/v1/catalog/3d-assets/${id}/cancel`, {});
  }

  async retry3DAsset(id: string): Promise<{ id: string; status: string }> {
    return this.client.request('POST', `/api/v1/catalog/3d-assets/${id}/retry`, {});
  }

  // ── Neural Radiance Field (NeRF) Renders ─────────────────────────────────
  async createNeuralRender(req: {
    asset_id: string;
    prompt: string;
    camera_angle?: string;
    resolution?: string;
  }): Promise<NeuralRenderJob> {
    return this.client.request('POST', '/api/v1/catalog/neural-renders', req);
  }

  async listNeuralRenders(query?: { page?: number; limit?: number }): Promise<{ items: NeuralRenderJob[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/neural-renders${qs}`);
  }

  async getNeuralRender(id: string): Promise<NeuralRenderJob> {
    return this.client.request('GET', `/api/v1/catalog/neural-renders/${id}`);
  }

  async deleteNeuralRender(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/neural-renders/${id}`);
  }

  // ── Automated Tagging & Tag Rules ─────────────────────────────────────────
  async autoTagProduct(req: {
    product_id: string;
    title: string;
    description?: string;
    image_url?: string;
  }): Promise<{ product_id: string; predicted_tags: string[]; confidence_score: number }> {
    return this.client.request('POST', '/api/v1/catalog/auto-tag', req);
  }

  async autoTagImage(req: {
    image_url: string;
    threshold?: number;
  }): Promise<{ tags: string[]; confidence: number }> {
    return this.client.request('POST', '/api/v1/catalog/auto-tag-image', req);
  }

  async createTagRule(req: {
    rule_name: string;
    category: string;
    keywords: string[];
    target_tags: string[];
    is_active?: boolean;
  }): Promise<TagRule> {
    return this.client.request('POST', '/api/v1/catalog/tag-rules', req);
  }

  async listTagRules(query?: { page?: number; limit?: number }): Promise<{ items: TagRule[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/tag-rules${qs}`);
  }

  async getTagRule(id: string): Promise<TagRule> {
    return this.client.request('GET', `/api/v1/catalog/tag-rules/${id}`);
  }

  async updateTagRule(id: string, req: { keywords?: string[]; target_tags?: string[]; is_active?: boolean }): Promise<TagRule> {
    return this.client.request('PATCH', `/api/v1/catalog/tag-rules/${id}`, req);
  }

  async deleteTagRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/tag-rules/${id}`);
  }

  // ── Semantic Search & Configs ─────────────────────────────────────────────
  async semanticSearch(req: {
    query: string;
    top_k?: number;
    category_filter?: string;
    min_score?: number;
  }): Promise<{ query: string; results: any[]; total_matches: number }> {
    return this.client.request('POST', '/api/v1/catalog/semantic-search', req);
  }

  async createSearchConfig(req: {
    index_name: string;
    model: string;
    dimensions: number;
    metric?: string;
    is_active?: boolean;
  }): Promise<SearchConfig> {
    return this.client.request('POST', '/api/v1/catalog/search-configs', req);
  }

  async listSearchConfigs(query?: { page?: number; limit?: number }): Promise<{ items: SearchConfig[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/search-configs${qs}`);
  }

  async getSearchConfig(id: string): Promise<SearchConfig> {
    return this.client.request('GET', `/api/v1/catalog/search-configs/${id}`);
  }

  async updateSearchConfig(id: string, req: { model?: string; metric?: string; is_active?: boolean }): Promise<SearchConfig> {
    return this.client.request('PATCH', `/api/v1/catalog/search-configs/${id}`, req);
  }

  async deleteSearchConfig(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/search-configs/${id}`);
  }

  // ── Cross-Sells & Affinity Rules ──────────────────────────────────────────
  async listCrossSells(query?: { sku?: string; category?: string }): Promise<{ items: any[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.sku) q.set('sku', query.sku);
    if (query?.category) q.set('category', query.category);
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/cross-sells${qs}`);
  }

  async createCrossSellRule(req: {
    source_category: string;
    target_category: string;
    min_order_value?: number;
    boost_factor?: number;
    is_active?: boolean;
  }): Promise<CrossSellRule> {
    return this.client.request('POST', '/api/v1/catalog/cross-sell-rules', req);
  }

  async listCrossSellRules(query?: { page?: number; limit?: number }): Promise<{ items: CrossSellRule[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/cross-sell-rules${qs}`);
  }

  async getCrossSellRule(id: string): Promise<CrossSellRule> {
    return this.client.request('GET', `/api/v1/catalog/cross-sell-rules/${id}`);
  }

  async updateCrossSellRule(id: string, req: { min_order_value?: number; boost_factor?: number; is_active?: boolean }): Promise<CrossSellRule> {
    return this.client.request('PATCH', `/api/v1/catalog/cross-sell-rules/${id}`, req);
  }

  async deleteCrossSellRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/cross-sell-rules/${id}`);
  }

  // ── Personalized Catalogs & Buyer Indices ────────────────────────────────
  async buildPersonalizedIndex(req: {
    buyer_group_id: string;
    account_id?: string;
    pricing_tier?: string;
  }): Promise<{ id: string; status: string }> {
    return this.client.request('POST', '/api/v1/catalog/personalized-index/build', req);
  }

  async createPersonalizedIndex(req: {
    buyer_group_id: string;
    custom_fields?: Record<string, any>;
  }): Promise<PersonalizedIndex> {
    return this.client.request('POST', '/api/v1/catalog/personalized-indices', req);
  }

  async listPersonalizedIndices(query?: { page?: number; limit?: number }): Promise<{ items: PersonalizedIndex[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/personalized-indices${qs}`);
  }

  async getPersonalizedIndex(id: string): Promise<PersonalizedIndex> {
    return this.client.request('GET', `/api/v1/catalog/personalized-indices/${id}`);
  }

  async updatePersonalizedIndex(id: string, req: { custom_fields?: Record<string, any>; status?: string }): Promise<PersonalizedIndex> {
    return this.client.request('PATCH', `/api/v1/catalog/personalized-indices/${id}`, req);
  }

  async deletePersonalizedIndex(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/personalized-indices/${id}`);
  }

  // ── Multi-Tenant Table Partitioning ───────────────────────────────────────
  async configurePartitioning(req: {
    table_name: string;
    partition_strategy: string;
    partition_key: string;
  }): Promise<{ id: string; status: string }> {
    return this.client.request('POST', '/api/v1/catalog/partitioning/configure', req);
  }

  async createPartitioningPolicy(req: {
    table_name: string;
    partition_strategy: string;
    partition_key: string;
  }): Promise<PartitionPolicy> {
    return this.client.request('POST', '/api/v1/catalog/partitioning', req);
  }

  async listPartitioningPolicies(query?: { page?: number; limit?: number }): Promise<{ items: PartitionPolicy[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/catalog/partitioning${qs}`);
  }

  async getPartitioningPolicy(id: string): Promise<PartitionPolicy> {
    return this.client.request('GET', `/api/v1/catalog/partitioning/${id}`);
  }

  async updatePartitioningPolicy(id: string, req: { is_active?: boolean }): Promise<PartitionPolicy> {
    return this.client.request('PATCH', `/api/v1/catalog/partitioning/${id}`, req);
  }

  async deletePartitioningPolicy(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/catalog/partitioning/${id}`);
  }
}
