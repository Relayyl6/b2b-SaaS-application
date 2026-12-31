import { FabricApiClient } from './api';
export declare class DataClient {
    private client;
    constructor(client: FabricApiClient);
    createEtlPipeline(req: {
        name: string;
        source: string;
        destination: string;
        schedule?: string;
        batch_size?: number;
        routing_rules?: any[];
    }): Promise<any>;
    listEtlPipelines(): Promise<{
        items: any[];
        total: number;
    }>;
    getEtlPipeline(id: string): Promise<any>;
    updateEtlPipeline(id: string, req: {
        name?: string;
        schedule?: string;
        batch_size?: number;
        status?: string;
    }): Promise<any>;
    deleteEtlPipeline(id: string): Promise<void>;
    runEtlPipeline(id: string, req?: {
        dry_run?: boolean;
        incremental?: boolean;
    }): Promise<any>;
    updatePipelineRoutingRules(id: string, req: {
        routing_rules: any[];
    }): Promise<any>;
    createEventSchema(req: {
        name: string;
        event_type: string;
        schema_definition: any;
        version?: string;
    }): Promise<any>;
    listEventSchemas(): Promise<{
        items: any[];
        total: number;
    }>;
    getEventSchema(id: string): Promise<any>;
    updateEventSchema(id: string, req: {
        schema_definition?: any;
        version?: string;
    }): Promise<any>;
    deleteEventSchema(id: string): Promise<void>;
    createSchema(req: {
        entity_name: string;
        fields: any[];
        compatibility_mode?: string;
    }): Promise<any>;
    listSchemas(): Promise<{
        items: any[];
        total: number;
    }>;
    getSchema(id: string): Promise<any>;
    updateSchema(id: string, req: {
        entity_name: string;
        fields: any[];
        compatibility_mode?: string;
    }): Promise<any>;
    deleteSchema(id: string): Promise<void>;
    inferSchema(req: {
        sample_payload: any;
    }): Promise<any>;
    evolveSchema(req: {
        schema_id: string;
        new_fields: any[];
    }): Promise<any>;
    createSegment(req: {
        name: string;
        description?: string;
        criteria: any;
    }): Promise<any>;
    listSegments(): Promise<{
        items: any[];
        total: number;
    }>;
    getSegment(id: string): Promise<any>;
    updateSegment(id: string, req: {
        name?: string;
        criteria?: any;
    }): Promise<any>;
    deleteSegment(id: string): Promise<void>;
    evaluateClickstream(req: {
        session_id: string;
        event_type: string;
        path: string;
        payload?: any;
    }): Promise<any>;
    evaluateSegment(req: {
        segment_id: string;
        user_id?: string;
        account_id?: string;
    }): Promise<any>;
    exportFlight(req: {
        query: string;
        destination_table?: string;
    }): Promise<any>;
    exportParquet(req: {
        dataset: string;
        compression?: string;
    }): Promise<any>;
    triggerDatalakeExport(req: {
        dataset: string;
        compression?: string;
    }): Promise<any>;
    listDatalakeExports(): Promise<{
        items: any[];
        total: number;
    }>;
    getLineage(): Promise<any>;
    getFieldLineage(field: string): Promise<any>;
    createLineageRule(req: {
        source_table: string;
        target_table: string;
        transformation_logic: string;
    }): Promise<any>;
    createCleanseJob(req: {
        target_table: string;
        rules: any[];
    }): Promise<any>;
    runDataQualityScan(req: {
        target_dataset: string;
        assertions?: any[];
    }): Promise<any>;
    createFederatedQuery(req: {
        query: string;
        data_sources: string[];
    }): Promise<any>;
    createAnomalyDetector(req: {
        metric_name: string;
        sensitivity?: number;
    }): Promise<any>;
}
