import { FabricApiClient } from './api';

export interface Dashboard {
  id: string;
  name: string;
  description?: string;
  layout?: any[];
  is_default: boolean;
  created_at: string;
}

export interface Cube {
  id: string;
  name: string;
  dimensions: string[];
  measures: string[];
  status: string;
  created_at: string;
}

export interface Transformation {
  id: string;
  name: string;
  source_cube: string;
  transformation_sql: string;
  status: string;
  created_at: string;
}

export interface AnalyticalView {
  id: string;
  name: string;
  view_sql: string;
  status: string;
  created_at: string;
}

export interface SavedReport {
  id: string;
  name: string;
  report_type: string;
  parameters?: Record<string, any>;
  created_at: string;
}

export interface RfmCluster {
  id: string;
  cluster_name: string;
  criteria: Record<string, any>;
  customer_count: number;
  created_at: string;
}

export interface RfmScore {
  id: string;
  customer_id: string;
  recency: number;
  frequency: number;
  monetary: number;
  rfm_segment: string;
  updated_at: string;
}

export interface LtvCohort {
  id: string;
  cohort_name: string;
  period: string;
  avg_ltv: number;
  retention_rate: number;
  created_at: string;
}

export interface PricingMarginConfig {
  id: string;
  category: string;
  target_margin_pct: number;
  min_margin_pct: number;
  is_active: boolean;
  created_at: string;
}

export interface AnomalyRule {
  id: string;
  metric: string;
  threshold_zscore: number;
  sensitivity: number;
  is_active: boolean;
  created_at: string;
}

export interface RetentionConfig {
  id: string;
  cohort_type: string;
  time_interval: string;
  is_active: boolean;
  created_at: string;
}

export interface ClvConfig {
  id: string;
  model: string;
  prediction_horizon_days: number;
  is_active: boolean;
  created_at: string;
}

export interface Benchmark {
  id: string;
  industry: string;
  metric_name: string;
  percentile_50: number;
  percentile_90: number;
  created_at: string;
}

export interface MlFeature {
  id: string;
  feature_name: string;
  entity_type: string;
  value_type: string;
  is_active: boolean;
  created_at: string;
}

export interface QuoteConversion {
  id: string;
  quote_id: string;
  converted: boolean;
  value: number;
  conversion_time_hours: number;
  created_at: string;
}

export class AnalyticsClient {
  constructor(private client: FabricApiClient) {}

  // ── Dashboards ───────────────────────────────────────────────────────────
  async createDashboard(req: { name: string; description?: string; layout?: any[]; is_default?: boolean }): Promise<Dashboard> {
    return this.client.request('POST', '/api/v1/analytics/dashboards', req);
  }

  async listDashboards(query?: { page?: number; limit?: number }): Promise<{ items: Dashboard[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/dashboards${qs}`);
  }

  async getDashboard(id: string): Promise<Dashboard> {
    return this.client.request('GET', `/api/v1/analytics/dashboards/${id}`);
  }

  async updateDashboard(id: string, req: { name?: string; description?: string; layout?: any[]; is_default?: boolean }): Promise<Dashboard> {
    return this.client.request('PATCH', `/api/v1/analytics/dashboards/${id}`, req);
  }

  async deleteDashboard(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/dashboards/${id}`);
  }

  async subscribeDashboard(id: string, req?: { schedule?: string; channel?: string }): Promise<any> {
    return this.client.request('POST', `/api/v1/analytics/dashboards/${id}/subscribe`, req || {});
  }

  // ── Cubes ────────────────────────────────────────────────────────────────
  async createCube(req: { name: string; dimensions: string[]; measures: string[] }): Promise<Cube> {
    return this.client.request('POST', '/api/v1/analytics/cubes', req);
  }

  async listCubes(query?: { page?: number; limit?: number }): Promise<{ items: Cube[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/cubes${qs}`);
  }

  async getCube(id: string): Promise<Cube> {
    return this.client.request('GET', `/api/v1/analytics/cubes/${id}`);
  }

  async updateCube(id: string, req: { name?: string; status?: string }): Promise<Cube> {
    return this.client.request('PATCH', `/api/v1/analytics/cubes/${id}`, req);
  }

  async deleteCube(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/cubes/${id}`);
  }

  // ── Transformations ──────────────────────────────────────────────────────
  async createTransformation(req: { name: string; source_cube: string; transformation_sql: string }): Promise<Transformation> {
    return this.client.request('POST', '/api/v1/analytics/transformations', req);
  }

  async listTransformations(query?: { page?: number; limit?: number }): Promise<{ items: Transformation[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/transformations${qs}`);
  }

  async getTransformation(id: string): Promise<Transformation> {
    return this.client.request('GET', `/api/v1/analytics/transformations/${id}`);
  }

  async updateTransformation(id: string, req: { name?: string; transformation_sql?: string; status?: string }): Promise<Transformation> {
    return this.client.request('PATCH', `/api/v1/analytics/transformations/${id}`, req);
  }

  async deleteTransformation(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/transformations/${id}`);
  }

  // ── Views ────────────────────────────────────────────────────────────────
  async createView(req: { name: string; view_sql: string }): Promise<AnalyticalView> {
    return this.client.request('POST', '/api/v1/analytics/views', req);
  }

  async listViews(query?: { page?: number; limit?: number }): Promise<{ items: AnalyticalView[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/views${qs}`);
  }

  async getView(id: string): Promise<AnalyticalView> {
    return this.client.request('GET', `/api/v1/analytics/views/${id}`);
  }

  async updateView(id: string, req: { name?: string; view_sql?: string; status?: string }): Promise<AnalyticalView> {
    return this.client.request('PATCH', `/api/v1/analytics/views/${id}`, req);
  }

  async deleteView(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/views/${id}`);
  }

  async getSalesSummaryView(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/views/sales-summary');
  }

  async deployView(req: { view_name: string; materialize?: boolean; refresh_interval?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/views/deploy', req);
  }

  // ── Query Engines ────────────────────────────────────────────────────────
  async executeAdhocQuery(req: { query: string; parameters?: any; timeout_seconds?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/query/adhoc', req);
  }

  async executeQuery(req: { query: string; parameters?: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/query', req);
  }

  async executeCostAwareQuery(req: { query: string; max_cost_usd?: number; prefer_cached?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/query/cost-aware', req);
  }

  async getZeroCopyQuery(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/query/zero-copy');
  }

  async executeCleanRoomQuery(req: { query: string; allowed_parties: string[]; differential_privacy_epsilon?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/clean-room/query', req);
  }

  // ── Reports ──────────────────────────────────────────────────────────────
  async generateReport(req: { report_type: string; date_from?: string; date_to?: string; format?: string; parameters?: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/reports/generate', req);
  }

  async listReports(query?: { page?: number; limit?: number }): Promise<{ items: SavedReport[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/reports${qs}`);
  }

  async getReport(id: string): Promise<SavedReport> {
    return this.client.request('GET', `/api/v1/analytics/reports/${id}`);
  }

  async deleteReport(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/reports/${id}`);
  }

  // ── RFM Segmentation ─────────────────────────────────────────────────────
  async createRfmCluster(req: { cluster_name: string; criteria: Record<string, any> }): Promise<RfmCluster> {
    return this.client.request('POST', '/api/v1/analytics/rfm-clusters', req);
  }

  async listRfmClusters(query?: { page?: number; limit?: number }): Promise<{ items: RfmCluster[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/rfm-clusters${qs}`);
  }

  async getRfmCluster(id: string): Promise<RfmCluster> {
    return this.client.request('GET', `/api/v1/analytics/rfm-clusters/${id}`);
  }

  async deleteRfmCluster(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/rfm-clusters/${id}`);
  }

  async createRfmScore(req: { customer_id: string; recency: number; frequency: number; monetary: number; rfm_segment?: string }): Promise<RfmScore> {
    return this.client.request('POST', '/api/v1/analytics/rfm-scores', req);
  }

  async listRfmScores(query?: { page?: number; limit?: number }): Promise<{ items: RfmScore[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/rfm-scores${qs}`);
  }

  // ── LTV Cohorts ──────────────────────────────────────────────────────────
  async createLtvCohort(req: { cohort_name: string; period: string; avg_ltv: number; retention_rate?: number }): Promise<LtvCohort> {
    return this.client.request('POST', '/api/v1/analytics/ltv-cohorts', req);
  }

  async listLtvCohorts(query?: { page?: number; limit?: number }): Promise<{ items: LtvCohort[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/ltv-cohorts${qs}`);
  }

  // ── Streams & Sessions ───────────────────────────────────────────────────
  async getActiveCartsStream(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/streams/active-carts');
  }

  async recordStreamSession(req: { session_id: string; user_id?: string; active_cart_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/streams/sessions', req);
  }

  async deleteStreamSession(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/analytics/streams/sessions/${id}`);
  }

  // ── Pricing Margins ──────────────────────────────────────────────────────
  async getPricingMargins(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/pricing-margins');
  }

  async createPricingMarginConfig(req: { category: string; target_margin_pct: number; min_margin_pct: number; is_active?: boolean }): Promise<PricingMarginConfig> {
    return this.client.request('POST', '/api/v1/analytics/pricing-margins/configs', req);
  }

  async listPricingMarginConfigs(query?: { page?: number; limit?: number }): Promise<{ items: PricingMarginConfig[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/pricing-margins/configs${qs}`);
  }

  // ── Anomalies ────────────────────────────────────────────────────────────
  async detectAnomalies(): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/anomaly-detection', {});
  }

  async createAnomalyRule(req: { metric: string; threshold_zscore: number; sensitivity?: number; is_active?: boolean }): Promise<AnomalyRule> {
    return this.client.request('POST', '/api/v1/analytics/anomaly-detection/rules', req);
  }

  async listAnomalyRules(query?: { page?: number; limit?: number }): Promise<{ items: AnomalyRule[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/anomaly-detection/rules${qs}`);
  }

  async getActiveAnomalies(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/anomalies/active');
  }

  // ── Retention & CLV ──────────────────────────────────────────────────────
  async getRetentionOverview(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/retention');
  }

  async createRetentionConfig(req: { cohort_type: string; time_interval: string; is_active?: boolean }): Promise<RetentionConfig> {
    return this.client.request('POST', '/api/v1/analytics/retention/configs', req);
  }

  async getClvOverview(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/clv');
  }

  async createClvConfig(req: { model: string; prediction_horizon_days: number; is_active?: boolean }): Promise<ClvConfig> {
    return this.client.request('POST', '/api/v1/analytics/clv/configs', req);
  }

  // ── Benchmarks ───────────────────────────────────────────────────────────
  async getBenchmarkOverview(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/benchmark');
  }

  async createBenchmark(req: { industry: string; metric_name: string; percentile_50: number; percentile_90: number }): Promise<Benchmark> {
    return this.client.request('POST', '/api/v1/analytics/benchmarks', req);
  }

  // ── ML Feature Store ─────────────────────────────────────────────────────
  async listMlFeatures(query?: { page?: number; limit?: number }): Promise<{ items: MlFeature[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/ml/features${qs}`);
  }

  async createMlFeature(req: { feature_name: string; entity_type: string; value_type?: string; is_active?: boolean }): Promise<MlFeature> {
    return this.client.request('POST', '/api/v1/analytics/ml/features', req);
  }

  // ── Sync & Pre-Warming ───────────────────────────────────────────────────
  async triggerSync(): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/sync', {});
  }

  async triggerCachePredict(req: { model_name: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/analytics/cache-predict', req);
  }

  // ── Quote Conversions ────────────────────────────────────────────────────
  async createQuoteConversion(req: { quote_id: string; converted: boolean; value: number; conversion_time_hours?: number }): Promise<QuoteConversion> {
    return this.client.request('POST', '/api/v1/analytics/quote-conversions', req);
  }

  async listQuoteConversions(query?: { page?: number; limit?: number }): Promise<{ items: QuoteConversion[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/analytics/quote-conversions${qs}`);
  }

  // ── Insights ─────────────────────────────────────────────────────────────
  async getRelationshipOpportunities(): Promise<any> {
    return this.client.request('GET', '/api/v1/analytics/insights/relationships/opportunities');
  }
}
