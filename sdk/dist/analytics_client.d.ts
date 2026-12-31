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
export declare class AnalyticsClient {
    private client;
    constructor(client: FabricApiClient);
    createDashboard(req: {
        name: string;
        description?: string;
        layout?: any[];
        is_default?: boolean;
    }): Promise<Dashboard>;
    listDashboards(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Dashboard[];
        total: number;
    }>;
    getDashboard(id: string): Promise<Dashboard>;
    updateDashboard(id: string, req: {
        name?: string;
        description?: string;
        layout?: any[];
        is_default?: boolean;
    }): Promise<Dashboard>;
    deleteDashboard(id: string): Promise<void>;
    subscribeDashboard(id: string, req?: {
        schedule?: string;
        channel?: string;
    }): Promise<any>;
    createCube(req: {
        name: string;
        dimensions: string[];
        measures: string[];
    }): Promise<Cube>;
    listCubes(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Cube[];
        total: number;
    }>;
    getCube(id: string): Promise<Cube>;
    updateCube(id: string, req: {
        name?: string;
        status?: string;
    }): Promise<Cube>;
    deleteCube(id: string): Promise<void>;
    createTransformation(req: {
        name: string;
        source_cube: string;
        transformation_sql: string;
    }): Promise<Transformation>;
    listTransformations(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Transformation[];
        total: number;
    }>;
    getTransformation(id: string): Promise<Transformation>;
    updateTransformation(id: string, req: {
        name?: string;
        transformation_sql?: string;
        status?: string;
    }): Promise<Transformation>;
    deleteTransformation(id: string): Promise<void>;
    createView(req: {
        name: string;
        view_sql: string;
    }): Promise<AnalyticalView>;
    listViews(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: AnalyticalView[];
        total: number;
    }>;
    getView(id: string): Promise<AnalyticalView>;
    updateView(id: string, req: {
        name?: string;
        view_sql?: string;
        status?: string;
    }): Promise<AnalyticalView>;
    deleteView(id: string): Promise<void>;
    getSalesSummaryView(): Promise<any>;
    deployView(req: {
        view_name: string;
        materialize?: boolean;
        refresh_interval?: string;
    }): Promise<any>;
    executeAdhocQuery(req: {
        query: string;
        parameters?: any;
        timeout_seconds?: number;
    }): Promise<any>;
    executeQuery(req: {
        query: string;
        parameters?: any;
    }): Promise<any>;
    executeCostAwareQuery(req: {
        query: string;
        max_cost_usd?: number;
        prefer_cached?: boolean;
    }): Promise<any>;
    getZeroCopyQuery(): Promise<any>;
    executeCleanRoomQuery(req: {
        query: string;
        allowed_parties: string[];
        differential_privacy_epsilon?: number;
    }): Promise<any>;
    generateReport(req: {
        report_type: string;
        date_from?: string;
        date_to?: string;
        format?: string;
        parameters?: any;
    }): Promise<any>;
    listReports(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: SavedReport[];
        total: number;
    }>;
    getReport(id: string): Promise<SavedReport>;
    deleteReport(id: string): Promise<void>;
    createRfmCluster(req: {
        cluster_name: string;
        criteria: Record<string, any>;
    }): Promise<RfmCluster>;
    listRfmClusters(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: RfmCluster[];
        total: number;
    }>;
    getRfmCluster(id: string): Promise<RfmCluster>;
    deleteRfmCluster(id: string): Promise<void>;
    createRfmScore(req: {
        customer_id: string;
        recency: number;
        frequency: number;
        monetary: number;
        rfm_segment?: string;
    }): Promise<RfmScore>;
    listRfmScores(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: RfmScore[];
        total: number;
    }>;
    createLtvCohort(req: {
        cohort_name: string;
        period: string;
        avg_ltv: number;
        retention_rate?: number;
    }): Promise<LtvCohort>;
    listLtvCohorts(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: LtvCohort[];
        total: number;
    }>;
    getActiveCartsStream(): Promise<any>;
    recordStreamSession(req: {
        session_id: string;
        user_id?: string;
        active_cart_id?: string;
    }): Promise<any>;
    deleteStreamSession(id: string): Promise<void>;
    getPricingMargins(): Promise<any>;
    createPricingMarginConfig(req: {
        category: string;
        target_margin_pct: number;
        min_margin_pct: number;
        is_active?: boolean;
    }): Promise<PricingMarginConfig>;
    listPricingMarginConfigs(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: PricingMarginConfig[];
        total: number;
    }>;
    detectAnomalies(): Promise<any>;
    createAnomalyRule(req: {
        metric: string;
        threshold_zscore: number;
        sensitivity?: number;
        is_active?: boolean;
    }): Promise<AnomalyRule>;
    listAnomalyRules(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: AnomalyRule[];
        total: number;
    }>;
    getActiveAnomalies(): Promise<any>;
    getRetentionOverview(): Promise<any>;
    createRetentionConfig(req: {
        cohort_type: string;
        time_interval: string;
        is_active?: boolean;
    }): Promise<RetentionConfig>;
    getClvOverview(): Promise<any>;
    createClvConfig(req: {
        model: string;
        prediction_horizon_days: number;
        is_active?: boolean;
    }): Promise<ClvConfig>;
    getBenchmarkOverview(): Promise<any>;
    createBenchmark(req: {
        industry: string;
        metric_name: string;
        percentile_50: number;
        percentile_90: number;
    }): Promise<Benchmark>;
    listMlFeatures(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: MlFeature[];
        total: number;
    }>;
    createMlFeature(req: {
        feature_name: string;
        entity_type: string;
        value_type?: string;
        is_active?: boolean;
    }): Promise<MlFeature>;
    triggerSync(): Promise<any>;
    triggerCachePredict(req: {
        model_name: string;
    }): Promise<any>;
    createQuoteConversion(req: {
        quote_id: string;
        converted: boolean;
        value: number;
        conversion_time_hours?: number;
    }): Promise<QuoteConversion>;
    listQuoteConversions(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: QuoteConversion[];
        total: number;
    }>;
    getRelationshipOpportunities(): Promise<any>;
}
