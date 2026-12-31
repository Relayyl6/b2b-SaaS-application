import { FabricApiClient } from './api';

export class DataClient {
  constructor(private client: FabricApiClient) {}

  // ── ETL Pipelines ──────────────────────────────────────────────────────
  async createEtlPipeline(req: { name: string; source: string; destination: string; schedule?: string; batch_size?: number; routing_rules?: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/etl/pipelines', req);
  }

  async listEtlPipelines(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/data/etl/pipelines');
  }

  async getEtlPipeline(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/data/etl/pipelines/${id}`);
  }

  async updateEtlPipeline(id: string, req: { name?: string; schedule?: string; batch_size?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/data/etl/pipelines/${id}`, req);
  }

  async deleteEtlPipeline(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/data/etl/pipelines/${id}`);
  }

  async runEtlPipeline(id: string, req?: { dry_run?: boolean; incremental?: boolean }): Promise<any> {
    return this.client.request('POST', `/api/v1/data/etl/pipelines/${id}/run`, req || {});
  }

  async updatePipelineRoutingRules(id: string, req: { routing_rules: any[] }): Promise<any> {
    return this.client.request('PUT', `/api/v1/data/etl/pipelines/${id}/routing-rules`, req);
  }

  // ── Event Schemas ──────────────────────────────────────────────────────
  async createEventSchema(req: { name: string; event_type: string; schema_definition: any; version?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/events/schema', req);
  }

  async listEventSchemas(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/data/events/schema');
  }

  async getEventSchema(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/data/events/schema/${id}`);
  }

  async updateEventSchema(id: string, req: { schema_definition?: any; version?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/data/events/schema/${id}`, req);
  }

  async deleteEventSchema(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/data/events/schema/${id}`);
  }

  // ── Schema Registry ────────────────────────────────────────────────────
  async createSchema(req: { entity_name: string; fields: any[]; compatibility_mode?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/schemas', req);
  }

  async listSchemas(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/data/schemas');
  }

  async getSchema(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/data/schemas/${id}`);
  }

  async updateSchema(id: string, req: { entity_name: string; fields: any[]; compatibility_mode?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/data/schemas/${id}`, req);
  }

  async deleteSchema(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/data/schemas/${id}`);
  }

  async inferSchema(req: { sample_payload: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/schema/infer', req);
  }

  async evolveSchema(req: { schema_id: string; new_fields: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/schema/evolve', req);
  }

  // ── Segments ───────────────────────────────────────────────────────────
  async createSegment(req: { name: string; description?: string; criteria: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/segments', req);
  }

  async listSegments(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/data/segments');
  }

  async getSegment(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/data/segments/${id}`);
  }

  async updateSegment(id: string, req: { name?: string; criteria?: any }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/data/segments/${id}`, req);
  }

  async deleteSegment(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/data/segments/${id}`);
  }

  async evaluateClickstream(req: { session_id: string; event_type: string; path: string; payload?: any }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/segments/clickstream', req);
  }

  async evaluateSegment(req: { segment_id: string; user_id?: string; account_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/segments/evaluate', req);
  }

  // ── Exports & Data Lake ────────────────────────────────────────────────
  async exportFlight(req: { query: string; destination_table?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/exports/flight', req);
  }

  async exportParquet(req: { dataset: string; compression?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/exports/parquet', req);
  }

  async triggerDatalakeExport(req: { dataset: string; compression?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/datalake/export', req);
  }

  async listDatalakeExports(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/data/datalake/exports');
  }

  // ── Lineage & Rules ────────────────────────────────────────────────────
  async getLineage(): Promise<any> {
    return this.client.request('GET', '/api/v1/data/lineage');
  }

  async getFieldLineage(field: string): Promise<any> {
    return this.client.request('GET', `/api/v1/data/lineage/${field}`);
  }

  async createLineageRule(req: { source_table: string; target_table: string; transformation_logic: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/lineage/rules', req);
  }

  // ── Data Quality & Cleanse ─────────────────────────────────────────────
  async createCleanseJob(req: { target_table: string; rules: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/cleanse', req);
  }

  async runDataQualityScan(req: { target_dataset: string; assertions?: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/data-quality/scan', req);
  }

  // ── Federated Queries & Anomalies ──────────────────────────────────────
  async createFederatedQuery(req: { query: string; data_sources: string[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/federated-queries', req);
  }

  async createAnomalyDetector(req: { metric_name: string; sensitivity?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/data/anomalies', req);
  }
}
