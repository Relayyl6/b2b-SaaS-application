import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Database, GitMerge, FileSpreadsheet, Server, RefreshCw, BarChart2, HardDrive } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "cdc-architecture", title: "CDC & Lakehouse Streaming Architecture", level: 2 },
  { id: "cdc-streaming", title: "Debezium Change Data Capture (CDC)", level: 2 },
  { id: "clickhouse-sync", title: "ClickHouse Continuous Synchronization", level: 2 },
  { id: "schema-registry", title: "Schema Registry & Evolution Rules", level: 2 },
  { id: "polars-queries", title: "Polars In-Memory DataFrame Queries", level: 2 },
  { id: "parquet-datalake", title: "Snappy Parquet Data Lake & Compaction", level: 2 },
]

export default function DataEngineeringApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Badge */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-cyan-500/10 text-cyan-400 border border-cyan-500/20 flex items-center gap-1.5">
              <Database className="h-3 w-3" />
              <span>Real-Time Data Pipeline</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            Data Engineering &amp; CDC API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Zero-ETL streaming pipelines, automated schema evolution, Apache Arrow Flight &amp; Parquet data lake exports, 
            Debezium CDC monitoring, and in-memory analytical queries powered by embedded Polars engines.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Data Engineering subsystem acts as the high-throughput bridge connecting transactional PostgreSQL tables 
            with real-time analytical engines, ClickHouse columnar clusters, and S3 Parquet lakes without ETL batch overhead.
          </p>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-6">
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-cyan-400 font-bold text-lg mb-1">&lt;100ms WAL Lag</div>
              <div className="text-xs text-muted-foreground">Debezium CDC reads Postgres write-ahead logs with zero row-lock overhead</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-purple-400 font-bold text-lg mb-1">Polars Engine</div>
              <div className="text-xs text-muted-foreground">Vectorized multithreaded query planner executes analytical queries in RAM</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-emerald-400 font-bold text-lg mb-1">ClickHouse Sync</div>
              <div className="text-xs text-muted-foreground">Sub-second continuous streaming into ReplacingMergeTree columnar tables</div>
            </div>
          </div>
        </section>

        {/* Expo-Style Diagram: CDC & Lakehouse Streaming Architecture */}
        <section id="cdc-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            CDC &amp; Lakehouse Streaming Architecture
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            Continuous zero-copy replication flow from OLTP writes to analytical engines:
          </p>

          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              <div className="grid grid-cols-3 gap-4 mb-4">
                {/* Box 1: OLTP PostgreSQL */}
                <div className="rounded-xl border border-zinc-700 bg-zinc-900/90 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-zinc-200 mb-1 flex items-center justify-center gap-1.5">
                    <Database className="h-3.5 w-3.5 text-blue-400" />
                    <span>PostgreSQL 16 OLTP</span>
                  </div>
                  <div className="text-[11px] text-zinc-400 font-mono">
                    Transactions, Row Locks,<br />
                    Write-Ahead Log (WAL)
                  </div>
                </div>

                {/* Box 2: Debezium CDC + RabbitMQ */}
                <div className="rounded-xl border border-cyan-500/50 bg-cyan-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-cyan-400 mb-1 flex items-center justify-center gap-1.5">
                    <RefreshCw className="h-3.5 w-3.5 text-cyan-400" />
                    <span>Debezium CDC Bus</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Schema Registry Validation<br />
                    Zero-Loss Event Streaming
                  </div>
                </div>

                {/* Box 3: Columnar Store & Parquet Lake */}
                <div className="rounded-xl border border-purple-500/50 bg-purple-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-purple-400 mb-1 flex items-center justify-center gap-1.5">
                    <BarChart2 className="h-3.5 w-3.5 text-purple-400" />
                    <span>ClickHouse &amp; Parquet</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Vectorized Aggregations<br />
                    Polars In-Memory Analytics
                  </div>
                </div>
              </div>

              {/* Data Flow */}
              <div className="bg-zinc-900/40 rounded-xl p-3 border border-zinc-800 text-[11px] font-mono space-y-2">
                <div className="flex items-center justify-between text-zinc-400">
                  <span>1. Commit WAL:</span>
                  <span className="text-zinc-300">Transaction commits to orders/inventory table &rarr; WAL slot notified</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>2. Schema Validation:</span>
                  <span className="text-cyan-300">Debezium checks Avro/JSON contract against Schema Registry</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>3. Micro-Batch Flush:</span>
                  <span className="text-purple-300">5-second flush interval into ClickHouse ReplacingMergeTree &amp; S3 Parquet</span>
                </div>
              </div>

            </div>
          </div>
        </section>

        {/* 1. CDC Streaming */}
        <section id="cdc-streaming" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-cyan-500/10 text-cyan-400 font-mono text-xs font-bold border border-cyan-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Debezium Change Data Capture (CDC)
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Stream row mutations directly from PostgreSQL write-ahead logs (WAL) to RabbitMQ and ClickHouse with sub-100ms replication lag:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// 1. Provision Change Data Capture Connector
const connector = await fabric.data.createCdcConnector({
  connector_name: 'orders_wal_streamer',
  source_table: 'orders',
  target_topic: 'cdc.commerce.orders',
  snapshot_mode: 'INITIAL_ONLY',
  slot_name: 'slot_tenant_orders_01'
});

console.log('CDC Connector Attached:', connector.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/data/cdc/connectors \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "connector_name": "orders_wal_streamer",
    "source_table": "orders",
    "target_topic": "cdc.commerce.orders",
    "snapshot_mode": "INITIAL_ONLY",
    "slot_name": "slot_tenant_orders_01"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "cdc_conn_998124",
  "connector_name": "orders_wal_streamer",
  "source_table": "orders",
  "target_topic": "cdc.commerce.orders",
  "replication_lag_ms": 14,
  "status": "RUNNING",
  "created_at": "2026-11-25T15:10:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. ClickHouse Continuous Synchronization */}
        <section id="clickhouse-sync" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              ClickHouse Continuous Synchronization
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage high-frequency columnar sync jobs with partition pruning and ReplacingMergeTree deduplication:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Establish High-Frequency Columnar Sync Job
const syncJob = await fabric.data.createClickhouseSyncJob({
  job_name: 'financial_ledger_columnar_sync',
  source_table: 'inventory_ledgers',
  target_clickhouse_table: 'analytics.fact_inventory_movements',
  batch_size: 10000,
  flush_interval_seconds: 5
});

console.log('Replication Job ID:', syncJob.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/data/clickhouse/sync-jobs \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "job_name": "financial_ledger_columnar_sync",
    "source_table": "inventory_ledgers",
    "target_clickhouse_table": "analytics.fact_inventory_movements",
    "batch_size": 10000,
    "flush_interval_seconds": 5
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "ch_sync_4819",
  "job_name": "financial_ledger_columnar_sync",
  "target_table": "analytics.fact_inventory_movements",
  "batch_size": 10000,
  "flush_interval_seconds": 5,
  "rows_replicated": 0,
  "status": "STREAMING"
}`
              }
            ]}
          />
        </section>

        {/* 3. Schema Registry */}
        <section id="schema-registry" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Schema Registry &amp; Evolution Rules
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Enforce backward and forward compatibility rules on JSONB payloads and Protobuf schemas:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Register Schema Contract with Backward Transitive Compatibility
const schema = await fabric.data.registerSchema({
  subject: 'events.checkout.completed-value',
  schema_type: 'JSONSCHEMA',
  compatibility_mode: 'BACKWARD_TRANSITIVE',
  schema_definition: JSON.stringify({
    type: 'object',
    properties: {
      order_id: { type: 'string' },
      total_amount_cents: { type: 'number' }
    },
    required: ['order_id', 'total_amount_cents']
  })
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/data/schema-registry/schemas \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "subject": "events.checkout.completed-value",
    "schema_type": "JSONSCHEMA",
    "compatibility_mode": "BACKWARD_TRANSITIVE",
    "schema_definition": "{\\"type\\":\\"object\\",\\"properties\\":{\\"order_id\\":{\\"type\\":\\"string\\"},\\"total_amount_cents\\":{\\"type\\":\\"number\\"}}}"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "sch_01j9874",
  "subject": "events.checkout.completed-value",
  "version": 1,
  "compatibility_mode": "BACKWARD_TRANSITIVE",
  "status": "REGISTERED"
}`
              }
            ]}
          />
        </section>

        {/* 4. Polars In-Memory Queries */}
        <section id="polars-queries" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Polars In-Memory DataFrame Queries
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Execute vectorized analytical queries over partitioned datasets using Rust Polars lazy execution graphs:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Execute Vectorized Aggregation Query in Polars RAM
const query = await fabric.data.executePolarsQuery({
  query_name: 'supplier_lead_time_percentiles',
  dataset: 'logistics_shipments',
  aggregation_expr: 'col("transit_days").quantile(0.95).alias("p95_transit")',
  group_by: ['supplier_id', 'origin_country']
});

console.log('Results:', query.results);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/data/polars/queries \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "query_name": "supplier_lead_time_percentiles",
    "dataset": "logistics_shipments",
    "aggregation_expr": "col(\\"transit_days\\").quantile(0.95).alias(\\"p95_transit\\")",
    "group_by": ["supplier_id", "origin_country"]
  }'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "query_id": "pol_qry_01j9881",
  "execution_time_ms": 3.8,
  "row_count": 2,
  "results": [
    { "supplier_id": "sup_frankfurt_machining", "origin_country": "DE", "p95_transit": 2.1 },
    { "supplier_id": "sup_malmo_valves", "origin_country": "SE", "p95_transit": 3.4 }
  ]
}`
              }
            ]}
          />
        </section>

        {/* 5. Snappy Parquet Data Lake */}
        <section id="parquet-datalake" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Snappy Parquet Data Lake &amp; Compaction
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Compact micro-partitioned Parquet files in object storage into optimized 512MB columnar row groups:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Trigger Automated Lakehouse Compaction Job
const compaction = await fabric.data.triggerLakeCompaction({
  table_name: 'fact_daily_orders',
  partition_date: '2026-11-20',
  compression_codec: 'SNAPPY'
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/data/lake/compaction-jobs \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "table_name": "fact_daily_orders",
    "partition_date": "2026-11-20",
    "compression_codec": "SNAPPY"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "compaction_job_id": "cmp_01j98924",
  "table_name": "fact_daily_orders",
  "files_compacted": 142,
  "output_file_size_bytes": 536870912,
  "compression_ratio": "4.2:1",
  "status": "COMPACTED"
}`
              }
            ]}
          />
        </section>

      </div>

      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-12 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>
    </div>
  )
}
