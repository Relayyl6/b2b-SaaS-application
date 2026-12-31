import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "protocol-matrix", title: "Infrastructure & SRE Operations Matrix", level: 2 },
  { id: "chaos-engineering", title: "Chaos Engineering & Fault Injection", level: 2 },
  { id: "ebpf-networking", title: "eBPF Kernel Network Filtering & Flow Logs", level: 2 },
  { id: "multi-region-topology", title: "Multi-Region Active-Active Topology", level: 2 },
  { id: "canary-deployments", title: "Canary Rollouts & Automated Rollbacks", level: 2 },
  { id: "slo-error-budgets", title: "SLO Error Budgets & Burn Rate Alerts", level: 2 },
  { id: "sdk-usage", title: "TypeScript SDK SRE Client", level: 2 },
]

export default function InfrastructureApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-4">
          Infrastructure &amp; SRE API
        </h1>
        <p className="text-base sm:text-lg text-muted-foreground mb-8">
          eBPF kernel-level traffic filtering, automated chaos engineering experiments, 
          multi-region active-active topology replication, progressive canary deployments, 
          and real-time SLO error budget burn-rate tracking.
        </p>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Infrastructure &amp; SRE subsystem provides site reliability engineers and platform administrators 
            with programmatic controls over network security boundaries, resilience testing, multi-region failovers, 
            and canary rollout gates.
          </p>
          <div className="rounded-md border border-border bg-muted/50 p-4 text-sm text-muted-foreground">
            <strong className="text-foreground">Base Scope:</strong> <code>/api/v1/infra</code><br />
            <strong className="text-foreground">Authentication:</strong> Requires <code>infra:read</code>, <code>infra:write</code>, or <code>infra:admin</code> scopes<br />
            <strong className="text-foreground">SRE Primitives:</strong> eBPF, Chaos Mesh, Multi-Region Topology, Argo Rollouts, Prometheus/TimescaleDB
          </div>
        </section>

        {/* Protocol Matrix Table */}
        <section id="protocol-matrix" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Infrastructure &amp; SRE Operations Matrix</h2>
          <div className="overflow-x-auto border rounded-lg mb-6">
            <table className="w-full text-sm text-left">
              <thead className="bg-muted text-muted-foreground text-xs uppercase font-mono border-b">
                <tr>
                  <th className="py-2.5 px-4">Subsystem</th>
                  <th className="py-2.5 px-4">Base Endpoint</th>
                  <th className="py-2.5 px-4">Supported Methods</th>
                  <th className="py-2.5 px-4">Permission</th>
                </tr>
              </thead>
              <tbody className="divide-y text-muted-foreground font-mono text-xs">
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Chaos Engineering</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/infra/chaos/experiments</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">infra:admin, infra:write</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">eBPF Network Rules</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/infra/ebpf/rules</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">infra:admin, infra:write</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Multi-Region Topologies</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/infra/regions/topologies</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">infra:admin</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">Canary Deployments</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/infra/deployments/canary</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">infra:admin, infra:write</td>
                </tr>
                <tr>
                  <td className="py-2 px-4 font-sans font-medium text-foreground">SLO &amp; Error Budgets</td>
                  <td className="py-2 px-4 text-foreground">/api/v1/infra/slos/definitions</td>
                  <td className="py-2 px-4 text-emerald-500 font-bold">POST, GET, GET /&#123;id&#125;, PATCH, DELETE</td>
                  <td className="py-2 px-4">infra:read, infra:write</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* Chaos Engineering */}
        <section id="chaos-engineering" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Chaos Engineering &amp; Fault Injection
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Inject network packet loss, database connection latency, and pod failure simulations in test and staging environments:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# 1. Schedule Fault Injection Experiment (POST)
curl -X POST https://api.caas-platform.com/v1/infra/chaos/experiments \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "experiment_name": "Postgres Replica Latency Spike 300ms",
    "target_service": "inventory-management",
    "fault_type": "network_latency",
    "fault_parameters": { "latency_ms": 300, "jitter_ms": 50 },
    "duration_seconds": 600
  }'

# 2. Inspect Experiment Telemetry (GET /{id})
curl -X GET https://api.caas-platform.com/v1/infra/chaos/experiments/exp_01j982 \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"

# 3. Abort / Halt Experiment Early (DELETE /{id})
curl -X DELETE https://api.caas-platform.com/v1/infra/chaos/experiments/exp_01j982 \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"`}
          />
        </section>

        {/* eBPF Networking */}
        <section id="ebpf-networking" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            eBPF Kernel Network Filtering &amp; Flow Logs
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enforce microservice zero-trust egress and ingress isolation in the Linux kernel via Cilium and eBPF programs:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# 1. Attach Kernel Egress Filter (POST)
curl -X POST https://api.caas-platform.com/v1/infra/ebpf/rules \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "rule_name": "Block Untrusted Outbound Ports",
    "source_namespace": "tenant-runtimes",
    "action": "DROP",
    "destination_cidr": "0.0.0.0/0",
    "allowed_ports": [443, 5432, 6379]
  }'

# 2. Query Flow Log Telemetry (GET)
curl -X GET "https://api.caas-platform.com/v1/infra/ebpf/flow-logs?limit=50&action=DROP" \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"`}
          />
        </section>

        {/* Multi-Region Topology */}
        <section id="multi-region-topology" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Multi-Region Active-Active Topology
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Manage asynchronous data replication and automated DNS health-check failover routes across global cloud regions:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Establish Regional Topology Linkage (POST)
curl -X POST https://api.caas-platform.com/v1/infra/regions/topologies \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "Content-Type: application/json" \\
  -d '{
    "primary_region": "eu-central-1",
    "secondary_regions": ["us-east-1", "ap-southeast-1"],
    "replication_mode": "ASYNC_STREAMING",
    "rpo_seconds": 5,
    "rto_seconds": 30
  }'`}
          />
        </section>

        {/* Canary Deployments */}
        <section id="canary-deployments" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            Canary Rollouts &amp; Automated Rollbacks
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Progressively route live production traffic (5% &gt; 25% &gt; 100%) with automated rollbacks on HTTP 5xx error spikes:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# 1. Trigger Canary Step (POST)
curl -X POST https://api.caas-platform.com/v1/infra/deployments/canary \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "Content-Type: application/json" \\
  -d '{
    "service_name": "order-service",
    "target_image_tag": "v2.18.4-prod",
    "canary_weight_pct": 10,
    "error_rate_threshold_pct": 0.5
  }'

# 2. Trigger Instant Emergency Rollback (POST /rollbacks)
curl -X POST https://api.caas-platform.com/v1/infra/deployments/rollbacks \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "Content-Type: application/json" \\
  -d '{
    "service_name": "order-service",
    "reason": "Elevated P99 latency discovered in payment ledger step"
  }'`}
          />
        </section>

        {/* SLO Error Budgets */}
        <section id="slo-error-budgets" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            SLO Error Budgets &amp; Burn Rate Alerts
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Track multi-window multi-burn-rate alerts based on the Google SRE handbook standard:
          </p>
          <DocsCodeBlock
            language="bash"
            code={`# Query SLO Burn Rate (GET)
curl -X GET "https://api.caas-platform.com/v1/infra/slos/burn-rates?slo_name=checkout_availability_99_9" \\
  -H "Authorization: Bearer sk_live_..."`}
          />
        </section>

        {/* TypeScript SDK Usage */}
        <section id="sdk-usage" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">
            TypeScript SDK SRE Client
          </h2>
          <DocsCodeBlock
            language="typescript"
            code={`import { Fabric } from 'fabric-io';

const client = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// 1. Run a Chaos Fault Injection Experiment
const experiment = await client.infrastructure.startChaosExperiment({
  experiment_name: 'Redis Cluster Partition',
  target_service: 'inventory-management',
  fault_type: 'packet_drop',
  fault_parameters: { drop_percentage: 20 },
  duration_seconds: 300
});

// 2. Adjust eBPF Kernel Network Policy
await client.infrastructure.applyEbpfRule({
  rule_name: 'Deny Non-TLS Ingress',
  action: 'DROP',
  allowed_ports: [443]
});`}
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
