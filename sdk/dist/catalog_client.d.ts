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
export declare class CatalogClient {
    private client;
    constructor(client: FabricApiClient);
    generate3DAsset(req: {
        name: string;
        source_url: string;
        target_formats?: string[];
        lod_levels?: number[];
    }): Promise<Asset3D>;
    list3DAssets(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Asset3D[];
        total: number;
    }>;
    get3DAsset(id: string): Promise<Asset3D>;
    update3DAsset(id: string, req: {
        name?: string;
        status?: string;
        target_formats?: string[];
    }): Promise<Asset3D>;
    delete3DAsset(id: string): Promise<void>;
    get3DAssetStatus(id: string): Promise<{
        id: string;
        status: string;
        progress: number;
    }>;
    cancel3DAsset(id: string): Promise<{
        id: string;
        status: string;
    }>;
    retry3DAsset(id: string): Promise<{
        id: string;
        status: string;
    }>;
    createNeuralRender(req: {
        asset_id: string;
        prompt: string;
        camera_angle?: string;
        resolution?: string;
    }): Promise<NeuralRenderJob>;
    listNeuralRenders(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: NeuralRenderJob[];
        total: number;
    }>;
    getNeuralRender(id: string): Promise<NeuralRenderJob>;
    deleteNeuralRender(id: string): Promise<void>;
    autoTagProduct(req: {
        product_id: string;
        title: string;
        description?: string;
        image_url?: string;
    }): Promise<{
        product_id: string;
        predicted_tags: string[];
        confidence_score: number;
    }>;
    autoTagImage(req: {
        image_url: string;
        threshold?: number;
    }): Promise<{
        tags: string[];
        confidence: number;
    }>;
    createTagRule(req: {
        rule_name: string;
        category: string;
        keywords: string[];
        target_tags: string[];
        is_active?: boolean;
    }): Promise<TagRule>;
    listTagRules(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: TagRule[];
        total: number;
    }>;
    getTagRule(id: string): Promise<TagRule>;
    updateTagRule(id: string, req: {
        keywords?: string[];
        target_tags?: string[];
        is_active?: boolean;
    }): Promise<TagRule>;
    deleteTagRule(id: string): Promise<void>;
    semanticSearch(req: {
        query: string;
        top_k?: number;
        category_filter?: string;
        min_score?: number;
    }): Promise<{
        query: string;
        results: any[];
        total_matches: number;
    }>;
    createSearchConfig(req: {
        index_name: string;
        model: string;
        dimensions: number;
        metric?: string;
        is_active?: boolean;
    }): Promise<SearchConfig>;
    listSearchConfigs(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: SearchConfig[];
        total: number;
    }>;
    getSearchConfig(id: string): Promise<SearchConfig>;
    updateSearchConfig(id: string, req: {
        model?: string;
        metric?: string;
        is_active?: boolean;
    }): Promise<SearchConfig>;
    deleteSearchConfig(id: string): Promise<void>;
    listCrossSells(query?: {
        sku?: string;
        category?: string;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    createCrossSellRule(req: {
        source_category: string;
        target_category: string;
        min_order_value?: number;
        boost_factor?: number;
        is_active?: boolean;
    }): Promise<CrossSellRule>;
    listCrossSellRules(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: CrossSellRule[];
        total: number;
    }>;
    getCrossSellRule(id: string): Promise<CrossSellRule>;
    updateCrossSellRule(id: string, req: {
        min_order_value?: number;
        boost_factor?: number;
        is_active?: boolean;
    }): Promise<CrossSellRule>;
    deleteCrossSellRule(id: string): Promise<void>;
    buildPersonalizedIndex(req: {
        buyer_group_id: string;
        account_id?: string;
        pricing_tier?: string;
    }): Promise<{
        id: string;
        status: string;
    }>;
    createPersonalizedIndex(req: {
        buyer_group_id: string;
        custom_fields?: Record<string, any>;
    }): Promise<PersonalizedIndex>;
    listPersonalizedIndices(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: PersonalizedIndex[];
        total: number;
    }>;
    getPersonalizedIndex(id: string): Promise<PersonalizedIndex>;
    updatePersonalizedIndex(id: string, req: {
        custom_fields?: Record<string, any>;
        status?: string;
    }): Promise<PersonalizedIndex>;
    deletePersonalizedIndex(id: string): Promise<void>;
    configurePartitioning(req: {
        table_name: string;
        partition_strategy: string;
        partition_key: string;
    }): Promise<{
        id: string;
        status: string;
    }>;
    createPartitioningPolicy(req: {
        table_name: string;
        partition_strategy: string;
        partition_key: string;
    }): Promise<PartitionPolicy>;
    listPartitioningPolicies(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: PartitionPolicy[];
        total: number;
    }>;
    getPartitioningPolicy(id: string): Promise<PartitionPolicy>;
    updatePartitioningPolicy(id: string, req: {
        is_active?: boolean;
    }): Promise<PartitionPolicy>;
    deletePartitioningPolicy(id: string): Promise<void>;
}
