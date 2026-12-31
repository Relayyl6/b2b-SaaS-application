import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "1. Hybrid Multi-Tenancy Architecture", level: 2 },
  { id: "extraction-pipeline", title: "2. Tenant Context Extraction Pipeline", level: 2 },
  { id: "gateway-forwarding", title: "3. Gateway Header Propagation", level: 2 },
  { id: "rls-enforcement", title: "4. PostgreSQL Row-Level Security (RLS)", level: 2 },
  { id: "hierarchical-tenants", title: "5. Hierarchical Organizations (ltree)", level: 2 },
  { id: "rust-extractor", title: "6. Rust Backend Extractor (TenantContext)", level: 2 },
]

export default function TenantScopingDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/20">
            PostgreSQL 16 RLS
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            Zero Data Commingling
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            Hierarchical ltree
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Tenant Scoping &amp; Row-Level Security</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The mathematical isolation guarantees of the CaaS platform. Combines Actix-Web middleware context resolution, 
          gateway header propagation, and PostgreSQL 16 Row-Level Security policies to prevent cross-tenant data leakage.
        </p>

        {/* 1. Hybrid Multi-Tenancy Architecture */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Hybrid Multi-Tenancy Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform implements a hybrid multi-tenancy model tailored to customer scale and regulatory compliance mandates:
          </p>
          <div className="grid grid-cols-1 md:grid-cols-2 gap-4 mb-8">
            <div className="p-5 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-base mb-1 text-foreground">Free &amp; Growth Tiers: Shared Pool with RLS</h3>
              <p className="text-xs text-muted-foreground leading-relaxed">
                Tenants share a pooled PostgreSQL database cluster. Logical isolation is strictly enforced at the query engine level 
                via PostgreSQL Row-Level Security (RLS) policies. Every SQL query automatically restricts row visibility to the active session tenant.
              </p>
            </div>
            <div className="p-5 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-base mb-1 text-foreground">Enterprise Tier: Dedicated Database Pool</h3>
              <p className="text-xs text-muted-foreground leading-relaxed">
                Enterprise tenants are assigned dedicated connection pools, isolated database instances, or independent schemas. 
                Guarantees zero physical commingling of customer data for strict HIPAA, PCI-DSS Level 1, and SOC 2 Type II compliance.
              </p>
            </div>
          </div>
        </section>

        {/* 2. Tenant Context Extraction Pipeline */}
        <section id="extraction-pipeline" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Tenant Context Extraction Pipeline</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every request entering the platform is processed by <code>TenantAuthMiddleware</code> in <code>platform/src/middleware/tenant_middleware.rs</code>:
          </p>
          <ol className="list-decimal pl-6 space-y-3 text-muted-foreground mb-6">
            <li>
              <strong>API Key Extraction:</strong> Reads <code>X-API-Key</code> or <code>Authorization: Bearer sk_...</code>. 
              Looks up the key in Redis to extract the verified <code>tenant_id</code> and permissions list.
            </li>
            <li>
              <strong>JWT Extraction:</strong> If an API key is not present, verifies the RS256 signature using the JWKS public key. 
              Extracts the <code>tenant_id</code> claim directly from the token payload.
            </li>
            <li>
              <strong>Deterministic Fallback:</strong> If a legacy user token lacks an explicit <code>tenant_id</code>, 
              the middleware generates a deterministic UUID v5 derived from the user UUID (<code>Uuid::new_v5(&amp;Uuid::NAMESPACE_OID, sub.as_bytes())</code>).
            </li>
          </ol>
        </section>

        {/* 3. Gateway Header Propagation */}
        <section id="gateway-forwarding" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Gateway Header Propagation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The API Gateway (<code>api-gateway/src/main.rs</code>) strips all client-supplied spoofed headers and injects verified, 
            cryptographically validated identity headers before proxying requests to downstream microservices:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="api-gateway/src/main.rs"
            code={`// Propagate cryptographically validated context headers downstream
if let Some(tenant_id) = req.headers().get("x-tenant-id") {
    forwarded_req = forwarded_req.insert_header(("x-tenant-id", tenant_id.clone()));
}
if let Some(user_id) = req.headers().get("x-user-id") {
    forwarded_req = forwarded_req.insert_header(("x-user-id", user_id.clone()));
}
if let Some(trace_id) = req.headers().get("x-request-id") {
    forwarded_req = forwarded_req.insert_header(("x-request-id", trace_id.clone()));
}`}
          />
        </section>

        {/* 4. PostgreSQL Row-Level Security (RLS) */}
        <section id="rls-enforcement" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">4. PostgreSQL Row-Level Security (RLS)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every transaction opened by our SQLx database connection pools executes <code>SET LOCAL app.current_tenant_id = $1</code> 
            before running application logic. The database engine filters all rows automatically:
          </p>

          <DocsCodeBlock 
            language="sql"
            filename="migrations/001_enable_rls.sql"
            code={`-- 1. Enable Row-Level Security on table
ALTER TABLE orders ENABLE ROW LEVEL SECURITY;
ALTER TABLE orders FORCE ROW LEVEL SECURITY;

-- 2. Define tenant isolation policy
CREATE POLICY tenant_isolation_policy ON orders
    FOR ALL
    USING (tenant_id = current_setting('app.current_tenant_id', true)::uuid)
    WITH CHECK (tenant_id = current_setting('app.current_tenant_id', true)::uuid);`}
          />

          <p className="leading-7 text-muted-foreground mt-4 mb-4">
            In Rust services, database transactions bind the session context dynamically:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="order-service/src/db.rs"
            code={`let mut tx = pool.begin().await?;

// Apply session RLS barrier
sqlx::query("SET LOCAL app.current_tenant_id = $1")
    .bind(tenant_context.tenant_id)
    .execute(&mut tx)
    .await?;

// Any subsequent query is restricted to tenant_context.tenant_id
let orders = sqlx::query_as::<_, Order>("SELECT * FROM orders")
    .fetch_all(&mut tx)
    .await?;

tx.commit().await?;`}
          />
        </section>

        {/* 5. Hierarchical Organizations */}
        <section id="hierarchical-tenants" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">5. Hierarchical Organizations (ltree)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enterprise clients often operate complex corporate structures (Parent Holdings &gt; Regional Subsidiaries &gt; Local Operating Units). 
            The platform utilizes PostgreSQL's <code>ltree</code> extension to model hierarchical trees:
          </p>

          <DocsCodeBlock 
            language="sql"
            filename="Hierarchy Query"
            code={`-- Query orders for parent organization and all descendant subsidiaries
SELECT * FROM orders 
WHERE tenant_path <@ 'holding_corp.emea_division.germany_gmbh';`}
          />
        </section>

        {/* 6. Rust Backend Extractor */}
        <section id="rust-extractor" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">6. Rust Backend Extractor (TenantContext)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            In any microservice handler, the validated <code>TenantContext</code> can be extracted directly as an Actix parameter:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="handlers.rs"
            code={`pub async fn list_orders(
    tenant_ctx: TenantContext,
    query: web::Query<OrderFilter>,
    pool: web::Data<PgPool>,
) -> Result<HttpResponse, ApiError> {
    println!("Request from Tenant: {}", tenant_ctx.tenant_id);
    println!("Pricing Tier: {:?}", tenant_ctx.tier);
    println!("Auth Method: {:?}", tenant_ctx.auth_method);

    // Business logic with automatic tenant boundary
    Ok(HttpResponse::Ok().json(orders))
}`}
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
