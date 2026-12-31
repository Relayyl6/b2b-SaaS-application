import { FabricApiClient } from './api';
export interface ComputeFunction {
    id: string;
    name: string;
    runtime: string;
    handler: string;
    code_location: string;
    memory_mb: number;
    timeout_sec: number;
    status: string;
    created_at: string;
}
export interface VirtualWarehouse {
    id: string;
    name: string;
    region: string;
    capacity_tier: string;
    auto_suspend_mins: number;
    cluster_count: number;
    status: string;
    created_at: string;
}
export interface IotDevice {
    id: string;
    device_type: string;
    mac_address: string;
    firmware_version: string;
    status: string;
    telemetry_interval_sec: number;
    last_heartbeat: string;
}
export declare class InfrastructureClient {
    private client;
    constructor(client: FabricApiClient);
    createFunction(req: {
        name: string;
        runtime?: string;
        handler?: string;
        code_location: string;
        memory_mb?: number;
        timeout_sec?: number;
    }): Promise<ComputeFunction>;
    listFunctions(): Promise<{
        items: ComputeFunction[];
        total: number;
    }>;
    getFunction(id: string): Promise<ComputeFunction>;
    updateFunction(id: string, req: {
        handler?: string;
        memory_mb?: number;
        status?: string;
    }): Promise<any>;
    deleteFunction(id: string): Promise<void>;
    createWarehouse(req: {
        name: string;
        region?: string;
        capacity_tier?: string;
        auto_suspend_mins?: number;
    }): Promise<VirtualWarehouse>;
    listWarehouses(): Promise<{
        items: VirtualWarehouse[];
        total: number;
    }>;
    getWarehouse(id: string): Promise<VirtualWarehouse>;
    updateWarehouse(id: string, req: {
        capacity_tier?: string;
        auto_suspend_mins?: number;
        status?: string;
    }): Promise<any>;
    deleteWarehouse(id: string): Promise<void>;
    rebalanceShards(req?: {
        target_node_id?: string;
        dry_run?: boolean;
    }): Promise<any>;
    listShards(): Promise<{
        items: any[];
        total: number;
    }>;
    getShard(id: string): Promise<any>;
    deleteShard(id: string): Promise<void>;
    createQuota(req: {
        resource_name: string;
        limit_value: number;
        reset_period?: string;
    }): Promise<any>;
    getCurrentQuota(): Promise<any>;
    getQuota(id: string): Promise<any>;
    updateQuota(id: string, req: {
        limit_value?: number;
        status?: string;
    }): Promise<any>;
    deleteQuota(id: string): Promise<void>;
    getOutboxMetrics(): Promise<any>;
    listOutboxJobs(): Promise<{
        items: any[];
        total: number;
    }>;
    getOutboxJob(id: string): Promise<any>;
    deleteOutboxJob(id: string): Promise<void>;
    getCdcStatus(): Promise<any>;
    createCdcConfig(req: {
        table_name: string;
        destination_topic: string;
        capture_mode?: string;
    }): Promise<any>;
    listCdcConfigs(): Promise<{
        items: any[];
        total: number;
    }>;
    getCdcConfig(id: string): Promise<any>;
    updateCdcConfig(id: string, req: {
        is_active?: boolean;
    }): Promise<any>;
    deleteCdcConfig(id: string): Promise<void>;
    triggerEdgeSync(req: {
        edge_node_id: string;
        sync_target: string;
        direction?: string;
    }): Promise<any>;
    listEdgeSyncJobs(): Promise<{
        items: any[];
        total: number;
    }>;
    getEdgeSyncJob(id: string): Promise<any>;
    deleteEdgeSyncJob(id: string): Promise<void>;
    triggerReplicationSync(): Promise<any>;
    createReplicationConfig(req: {
        source_region: string;
        target_region: string;
        lag_tolerance_ms?: number;
    }): Promise<any>;
    listReplicationConfigs(): Promise<{
        items: any[];
        total: number;
    }>;
    getReplicationConfig(id: string): Promise<any>;
    updateReplicationConfig(id: string, req: {
        status?: string;
    }): Promise<any>;
    deleteReplicationConfig(id: string): Promise<void>;
    recordIotTelemetry(req: {
        device_id: string;
        metrics: Record<string, any>;
        battery_pct?: number;
    }): Promise<any>;
    createIotDevice(req: {
        device_type: string;
        mac_address: string;
        firmware_version?: string;
    }): Promise<IotDevice>;
    listIotDevices(): Promise<{
        items: IotDevice[];
        total: number;
    }>;
    getIotDevice(id: string): Promise<IotDevice>;
    updateIotDevice(id: string, req: {
        firmware_version?: string;
        status?: string;
    }): Promise<any>;
    deleteIotDevice(id: string): Promise<void>;
    ingestErpInventory(req: {
        source_system: string;
        batch_id: string;
        records: any[];
    }): Promise<any>;
    listIngestJobs(): Promise<{
        items: any[];
        total: number;
    }>;
    getIngestJob(id: string): Promise<any>;
    deleteIngestJob(id: string): Promise<void>;
    getTuningRecommendations(): Promise<any>;
    createDbTuningRule(req: {
        metric_target: string;
        threshold: number;
        action_script: string;
    }): Promise<any>;
    listDbTuningRules(): Promise<{
        items: any[];
        total: number;
    }>;
    getDbTuningRule(id: string): Promise<any>;
    updateDbTuningRule(id: string, req: {
        threshold?: number;
        is_active?: boolean;
    }): Promise<any>;
    deleteDbTuningRule(id: string): Promise<void>;
}
