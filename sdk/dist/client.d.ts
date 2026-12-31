import { FabricApiClient } from './api';
import * as types from './types';
export interface PricingRule {
    id: string;
    rule_name: string;
    category?: string;
    min_margin_pct?: number;
    max_discount_pct?: number;
    is_active: boolean;
    created_at: string;
    updated_at?: string;
}
export interface VolumeRule {
    id: string;
    sku: string;
    min_quantity: number;
    discount_pct: number;
    is_active: boolean;
    created_at: string;
    updated_at?: string;
}
export interface DemandForecast {
    id: string;
    sku: string;
    period?: string;
    forecasted_units: number;
    confidence_interval?: any;
    created_at: string;
}
export interface InventoryForecast {
    id: string;
    sku: string;
    warehouse_id: string;
    projected_stockout_date?: string;
    reorder_quantity?: number;
    created_at: string;
}
export interface ChurnAssessment {
    id: string;
    customer_id: string;
    churn_probability: number;
    risk_tier?: string;
    risk_factors?: any;
    created_at: string;
}
export interface FraudFeature {
    id: string;
    feature_name: string;
    feature_value: string;
    entity_type: string;
    created_at: string;
}
export interface DigitalTwinSimulation {
    id: string;
    scenario_name: string;
    parameters: any;
    results: any;
    status: string;
    created_at: string;
}
export interface ProcurementBot {
    id: string;
    bot_name: string;
    category?: string;
    target_savings_pct?: number;
    is_active: boolean;
    created_at: string;
}
export interface SupportCategory {
    id: string;
    category_name: string;
    sla_hours?: number;
    priority_level?: string;
    created_at: string;
}
export declare class PricingClient {
    private client;
    constructor(client: FabricApiClient);
    createRule(payload: {
        name?: string;
        rule_name?: string;
        min_margin_percent?: number;
        min_margin_pct?: number;
        max_discount_pct?: number;
        category_id?: string;
        category?: string;
        is_active?: boolean;
    }): Promise<PricingRule>;
    listRules(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: PricingRule[];
        total: number;
    }>;
    getRule(id: string): Promise<PricingRule>;
    updateRule(id: string, payload: Partial<PricingRule>): Promise<PricingRule>;
    deleteRule(id: string): Promise<void>;
    computeDynamic(payload: {
        sku?: string;
        productId?: string;
        baseCost?: number;
        competitorPrice?: number;
        bypassCache?: boolean;
        buyerContextId?: string;
    }): Promise<any>;
    createVolumeRule(payload: {
        sku: string;
        min_quantity: number;
        discount_pct: number;
        is_active?: boolean;
    }): Promise<VolumeRule>;
    listVolumeRules(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: VolumeRule[];
        total: number;
    }>;
    getVolumeRule(id: string): Promise<VolumeRule>;
    updateVolumeRule(id: string, payload: Partial<VolumeRule>): Promise<VolumeRule>;
    deleteVolumeRule(id: string): Promise<void>;
}
export declare class ForecastingClient {
    private client;
    constructor(client: FabricApiClient);
    createDemandForecast(payload: {
        sku: string;
        period?: string;
        forecasted_units: number;
        confidence_interval?: any;
    }): Promise<DemandForecast>;
    listDemandForecasts(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: DemandForecast[];
        total: number;
    }>;
    getDemandForecast(id: string): Promise<DemandForecast>;
    updateDemandForecast(id: string, payload: Partial<DemandForecast>): Promise<DemandForecast>;
    deleteDemandForecast(id: string): Promise<void>;
    createInventoryForecast(payload: {
        sku: string;
        warehouse_id: string;
        projected_stockout_date?: string;
        reorder_quantity?: number;
    }): Promise<InventoryForecast>;
    listInventoryForecasts(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: InventoryForecast[];
        total: number;
    }>;
    getInventoryForecast(id: string): Promise<InventoryForecast>;
    updateInventoryForecast(id: string, payload: Partial<InventoryForecast>): Promise<InventoryForecast>;
    deleteInventoryForecast(id: string): Promise<void>;
}
export declare class ChurnClient {
    private client;
    constructor(client: FabricApiClient);
    createAssessment(payload: {
        customer_id: string;
        churn_probability: number;
        risk_tier?: string;
        risk_factors?: any;
    }): Promise<ChurnAssessment>;
    listAssessments(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: ChurnAssessment[];
        total: number;
    }>;
    getAssessment(id: string): Promise<ChurnAssessment>;
    updateAssessment(id: string, payload: Partial<ChurnAssessment>): Promise<ChurnAssessment>;
    deleteAssessment(id: string): Promise<void>;
}
export declare class FraudClient {
    private client;
    constructor(client: FabricApiClient);
    evaluateRisk(payload: {
        transaction_id: string;
        user_id?: string;
        amount?: number;
        ip_address?: string;
    }): Promise<any>;
    createFeature(payload: {
        feature_name: string;
        feature_value: string;
        entity_type?: string;
    }): Promise<FraudFeature>;
    listFeatures(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: FraudFeature[];
        total: number;
    }>;
    getFeature(id: string): Promise<FraudFeature>;
    updateFeature(id: string, payload: Partial<FraudFeature>): Promise<FraudFeature>;
    deleteFeature(id: string): Promise<void>;
}
export declare class DigitalTwinClient {
    private client;
    constructor(client: FabricApiClient);
    simulate(payload: {
        scenario_name: string;
        parameters?: any;
    }): Promise<DigitalTwinSimulation>;
    listSimulations(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: DigitalTwinSimulation[];
        total: number;
    }>;
    getSimulation(id: string): Promise<DigitalTwinSimulation>;
    updateSimulation(id: string, payload: Partial<DigitalTwinSimulation>): Promise<DigitalTwinSimulation>;
    deleteSimulation(id: string): Promise<void>;
}
export declare class ProcurementBotClient {
    private client;
    constructor(client: FabricApiClient);
    createBot(payload: {
        bot_name: string;
        category?: string;
        target_savings_pct?: number;
        is_active?: boolean;
    }): Promise<ProcurementBot>;
    listBots(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: ProcurementBot[];
        total: number;
    }>;
    getBot(id: string): Promise<ProcurementBot>;
    updateBot(id: string, payload: Partial<ProcurementBot>): Promise<ProcurementBot>;
    deleteBot(id: string): Promise<void>;
    configureBot(payload: any): Promise<any>;
    generatePos(req: types.GeneratePosRequest): Promise<types.GeneratePosResponse>;
}
export declare class SupportTriageClient {
    private client;
    constructor(client: FabricApiClient);
    triage(payload: {
        ticket_id?: string;
        customer_id?: string;
        message: string;
        metadata?: any;
    }): Promise<any>;
    getAnalytics(): Promise<any>;
    createCategory(payload: {
        category_name: string;
        sla_hours?: number;
        priority_level?: string;
    }): Promise<SupportCategory>;
    listCategories(params?: {
        limit?: number;
        offset?: number;
    }): Promise<{
        items: SupportCategory[];
        total: number;
    }>;
    getCategory(id: string): Promise<SupportCategory>;
    updateCategory(id: string, payload: Partial<SupportCategory>): Promise<SupportCategory>;
    deleteCategory(id: string): Promise<void>;
}
export declare class AiClient {
    private client;
    pricing: PricingClient;
    forecasting: ForecastingClient;
    churn: ChurnClient;
    fraud: FraudClient;
    digitalTwin: DigitalTwinClient;
    procurement: ProcurementBotClient;
    support: SupportTriageClient;
    constructor(client: FabricApiClient);
    evaluateAbandonment(req: types.AiEvaluateAbandonmentRequest): Promise<types.AiEvaluateAbandonmentResponse>;
    semanticSearch(req: types.AiSemanticSearchRequest): Promise<types.AiSemanticSearchResponse>;
    getDynamicPrice(req: {
        productId: string;
        buyerId?: string;
        bypassCache?: boolean;
    }): Promise<any>;
    getPricingRecommendation(recommendationId: string): Promise<any>;
    getLatestPricing(productId: string): Promise<any>;
    getInventoryForecast(req: types.AiGetInventoryForecastRequest): Promise<types.AiGetInventoryForecastResponse>;
    evaluateFraudRisk(req: types.AiEvaluateFraudRiskRequest): Promise<types.AiEvaluateFraudRiskResponse>;
    getDemandForecast(req: types.AiGetDemandForecastRequest): Promise<types.AiGetDemandForecastResponse>;
    getChurnRisk(req: types.AiGetChurnRiskRequest): Promise<types.AiGetChurnRiskResponse>;
    scoreImageQuality(req: types.AiScoreImageQualityRequest): Promise<types.AiScoreImageQualityResponse>;
    getRecommendations(req: any): Promise<types.AiGetRecommendationsResponse>;
    generatePos(req: types.GeneratePosRequest): Promise<types.GeneratePosResponse>;
    chat(message: string, context?: any): Promise<{
        reply: string;
        suggestions?: string[];
    }>;
    parseRfp(payload: {
        document_text: string;
    }): Promise<any>;
    negotiateContract(payload: {
        contract_id: string;
        parameters: any;
    }): Promise<any>;
}
