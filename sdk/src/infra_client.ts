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

export class InfrastructureClient {
  constructor(private client: FabricApiClient) {}

  // ── Compute Functions ──────────────────────────────────────────────────
  async createFunction(req: { name: string; runtime?: string; handler?: string; code_location: string; memory_mb?: number; timeout_sec?: number }): Promise<ComputeFunction> {
    return this.client.request('POST', '/api/v1/infrastructure/compute/functions', req);
  }

  async listFunctions(): Promise<{ items: ComputeFunction[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/compute/functions');
  }

  async getFunction(id: string): Promise<ComputeFunction> {
    return this.client.request('GET', `/api/v1/infrastructure/compute/functions/${id}`);
  }

  async updateFunction(id: string, req: { handler?: string; memory_mb?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/compute/functions/${id}`, req);
  }

  async deleteFunction(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/compute/functions/${id}`);
  }

  // ── Warehouses ─────────────────────────────────────────────────────────
  async createWarehouse(req: { name: string; region?: string; capacity_tier?: string; auto_suspend_mins?: number }): Promise<VirtualWarehouse> {
    return this.client.request('POST', '/api/v1/infrastructure/warehouses', req);
  }

  async listWarehouses(): Promise<{ items: VirtualWarehouse[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/warehouses');
  }

  async getWarehouse(id: string): Promise<VirtualWarehouse> {
    return this.client.request('GET', `/api/v1/infrastructure/warehouses/${id}`);
  }

  async updateWarehouse(id: string, req: { capacity_tier?: string; auto_suspend_mins?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/warehouses/${id}`, req);
  }

  async deleteWarehouse(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/warehouses/${id}`);
  }

  // ── Shards & Quotas ────────────────────────────────────────────────────
  async rebalanceShards(req?: { target_node_id?: string; dry_run?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/shards/rebalance', req || {});
  }

  async listShards(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/shards');
  }

  async getShard(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/shards/${id}`);
  }

  async deleteShard(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/shards/${id}`);
  }

  async createQuota(req: { resource_name: string; limit_value: number; reset_period?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/quotas', req);
  }

  async getCurrentQuota(): Promise<any> {
    return this.client.request('GET', '/api/v1/infrastructure/quotas/current');
  }

  async getQuota(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/quotas/${id}`);
  }

  async updateQuota(id: string, req: { limit_value?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/quotas/${id}`, req);
  }

  async deleteQuota(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/quotas/${id}`);
  }

  // ── Outbox Engine ──────────────────────────────────────────────────────
  async getOutboxMetrics(): Promise<any> {
    return this.client.request('GET', '/api/v1/infrastructure/outbox/metrics');
  }

  async listOutboxJobs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/outbox/jobs');
  }

  async getOutboxJob(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/outbox/jobs/${id}`);
  }

  async deleteOutboxJob(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/outbox/jobs/${id}`);
  }

  // ── CDC & Edge Sync ────────────────────────────────────────────────────
  async getCdcStatus(): Promise<any> {
    return this.client.request('GET', '/api/v1/infrastructure/cdc/status');
  }

  async createCdcConfig(req: { table_name: string; destination_topic: string; capture_mode?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/cdc/configs', req);
  }

  async listCdcConfigs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/cdc/configs');
  }

  async getCdcConfig(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/cdc/configs/${id}`);
  }

  async updateCdcConfig(id: string, req: { is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/cdc/configs/${id}`, req);
  }

  async deleteCdcConfig(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/cdc/configs/${id}`);
  }

  async triggerEdgeSync(req: { edge_node_id: string; sync_target: string; direction?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/edge/sync', req);
  }

  async listEdgeSyncJobs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/edge/sync/jobs');
  }

  async getEdgeSyncJob(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/edge/sync/jobs/${id}`);
  }

  async deleteEdgeSyncJob(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/edge/sync/jobs/${id}`);
  }

  // ── Replication & IoT ──────────────────────────────────────────────────
  async triggerReplicationSync(): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/replication/sync', {});
  }

  async createReplicationConfig(req: { source_region: string; target_region: string; lag_tolerance_ms?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/replication/configs', req);
  }

  async listReplicationConfigs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/replication/configs');
  }

  async getReplicationConfig(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/replication/configs/${id}`);
  }

  async updateReplicationConfig(id: string, req: { status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/replication/configs/${id}`, req);
  }

  async deleteReplicationConfig(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/replication/configs/${id}`);
  }

  async recordIotTelemetry(req: { device_id: string; metrics: Record<string, any>; battery_pct?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/iot/telemetry', req);
  }

  async createIotDevice(req: { device_type: string; mac_address: string; firmware_version?: string }): Promise<IotDevice> {
    return this.client.request('POST', '/api/v1/infrastructure/iot/devices', req);
  }

  async listIotDevices(): Promise<{ items: IotDevice[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/iot/devices');
  }

  async getIotDevice(id: string): Promise<IotDevice> {
    return this.client.request('GET', `/api/v1/infrastructure/iot/devices/${id}`);
  }

  async updateIotDevice(id: string, req: { firmware_version?: string; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/iot/devices/${id}`, req);
  }

  async deleteIotDevice(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/iot/devices/${id}`);
  }

  // ── ERP Ingest & DB Tuning ─────────────────────────────────────────────
  async ingestErpInventory(req: { source_system: string; batch_id: string; records: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/ingest/erp/inventory', req);
  }

  async listIngestJobs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/ingest/jobs');
  }

  async getIngestJob(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/ingest/jobs/${id}`);
  }

  async deleteIngestJob(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/ingest/jobs/${id}`);
  }

  async getTuningRecommendations(): Promise<any> {
    return this.client.request('GET', '/api/v1/infrastructure/db/tuning-recommendations');
  }

  async createDbTuningRule(req: { metric_target: string; threshold: number; action_script: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/infrastructure/db/tuning-rules', req);
  }

  async listDbTuningRules(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/infrastructure/db/tuning-rules');
  }

  async getDbTuningRule(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/infrastructure/db/tuning-rules/${id}`);
  }

  async updateDbTuningRule(id: string, req: { threshold?: number; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/infrastructure/db/tuning-rules/${id}`, req);
  }

  async deleteDbTuningRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/infrastructure/db/tuning-rules/${id}`);
  }
}
