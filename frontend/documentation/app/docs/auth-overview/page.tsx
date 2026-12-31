import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "dual-auth", title: "Dual Authentication Flow", level: 2 },
  { id: "api-keys", title: "API Keys (Machine-to-Machine)", level: 2 },
  { id: "jwt", title: "JWT Bearer Tokens (User Sessions)", level: 2 },
  { id: "tenant-context", title: "Tenant Context & Scoping", level: 2 },
]

export default function AuthOverviewDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Authentication Overview</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The CaaS platform implements a dual authentication model, supporting both machine-to-machine integrations and interactive user sessions securely.
        </p>

        <section id="dual-auth" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Dual Authentication Flow</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Requests hit the Nginx API Gateway and are forwarded to the <code>TenantAuthMiddleware</code>. Depending on the headers, the platform parses either an API key or a JWT to construct the internal <code>TenantContext</code>.
          </p>
        </section>

        <section id="api-keys" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">API Keys (Machine-to-Machine)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            For backend integrations, pass your API key via the <code>X-API-Key</code> or <code>Authorization: Bearer</code> header.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -H "X-API-Key: sk_live_YOUR_KEY" https://api.caas-platform.com/v1/orders`}
          />
          <p className="leading-7 text-muted-foreground mb-4 mt-4">
            <strong>Security:</strong> The platform only stores an 8-character prefix and the SHA-256 hash of the API key in the database. The plaintext key is never persisted.
          </p>
        </section>

        <section id="jwt" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">JWT Bearer Tokens (User Sessions)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Client applications (web/mobile) use JWTs issued by the <code>user-management</code> service. 
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -H "Authorization: Bearer eyJhb..." https://api.caas-platform.com/protected/resource`}
          />
          <p className="leading-7 text-muted-foreground mb-4 mt-4">
            Tokens are cryptographically signed using HMAC-SHA256, and invalidation is handled via a Redis token blacklist cache.
          </p>
        </section>

        <section id="tenant-context" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Tenant Context & Scoping</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Certain endpoints require explicit scoping using the <code>X-Tenant-Id</code> header to prevent Cross-Tenant Data Access, ensuring Row-Level Security (RLS) policies accurately filter downstream database queries.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -H "X-API-Key: sk_live_YOUR_KEY" \\
     -H "X-Tenant-Id: ten_01H8X..." \\
     https://api.caas-platform.com/v1/orders`}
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
