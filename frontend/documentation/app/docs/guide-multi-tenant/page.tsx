import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "rls-overview", title: "1. Row-Level Security (RLS)", level: 2 },
  { id: "tenant-context", title: "2. TenantContext Middleware", level: 2 },
  { id: "creating-tenant", title: "3. Creating a Tenant", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Multi-Tenant Setup</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Configure multi-tenancy using PostgreSQL Row-Level Security (RLS) and TenantContext middleware.
        </p>

        <section id="rls-overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Row-Level Security (RLS)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our free and growth tiers utilize a shared PostgreSQL pool with strict Row-Level Security (RLS). Every table is isolated by `tenant_id`.
          </p>
        </section>

        <section id="tenant-context" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. TenantContext Middleware</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All requests must pass through the API Gateway, which resolves API keys or JWTs and injects the `x-tenant-id` header. The Rust middleware then sets the `app.current_tenant_id` session variable in Postgres.
          </p>
          <DocsCodeBlock 
            language="rust"
            code={`sqlx::query("SET LOCAL app.current_tenant_id = $1")
    .bind(tenant_id)
    .execute(&mut tx)
    .await?;`}
          />
        </section>

        <section id="creating-tenant" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Creating a Tenant</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            When a tenant is created, the system provisions their scoped environment.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`await client.tenants.create({
  name: 'New Enterprise Org',
  plan: 'enterprise' // Provisions a dedicated database pool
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
