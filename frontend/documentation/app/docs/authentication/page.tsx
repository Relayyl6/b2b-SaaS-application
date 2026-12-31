import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Badge } from "@/components/ui/badge"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "jwt-auth", title: "JWT Authentication", level: 2 },
  { id: "api-key-auth", title: "API Key Authentication", level: 2 },
  { id: "key-types", title: "Key Types (sk_ vs pk_)", level: 3 },
  { id: "scopes", title: "Scopes & Permissions", level: 3 },
  { id: "best-practices", title: "Security Best Practices", level: 2 },
]

export default function AuthenticationDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      
      {/* Main Content */}
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Authentication</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Learn how to authenticate requests to the CaaS Platform APIs using JWTs and API Keys.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform secures all endpoints using an identity-aware gateway. Depending on your integration architecture, you will authenticate using either short-lived JWTs (for user-facing frontend applications) or long-lived API Keys (for backend server-to-server integrations).
          </p>
        </section>

        <section id="jwt-auth" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">JWT Authentication</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            If you are building a custom frontend, use JWTs. Tokens are passed in the <code className="bg-muted px-1.5 py-0.5 rounded text-sm">Authorization</code> header as a Bearer token.
          </p>
          <DocsCodeBlock 
            tabs={[
              { label: "cURL", lang: "bash", code: `curl -X GET https://api.caas-platform.com/v1/users/me \\\n  -H "Authorization: Bearer <YOUR_JWT_TOKEN>"` },
              { label: "JavaScript", lang: "javascript", code: `fetch("https://api.caas-platform.com/v1/users/me", {\n  headers: { "Authorization": "Bearer eyJhbGci..." }\n})` },
              { label: "Rust", lang: "rust", code: `let client = reqwest::Client::new();\nlet res = client.get("https://api.caas-platform.com/v1/users/me")\n  .bearer_auth("eyJhbGci...")\n  .send().await?;` }
            ]}
          />
        </section>

        <section id="api-key-auth" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">API Key Authentication</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            For backend integrations, provide your API key in the <code className="bg-muted px-1.5 py-0.5 rounded text-sm">X-API-Key</code> header. Additionally, you must always provide the target <code className="bg-muted px-1.5 py-0.5 rounded text-sm">x-tenant-id</code> header so the gateway can route and isolate your data using Row-Level Security.
          </p>

          <DocsCodeBlock 
            tabs={[
              { label: "cURL", lang: "bash", code: `curl -X POST https://api.caas-platform.com/v1/products \\\n  -H "X-API-Key: sk_live_YOUR_API_KEY" \\\n  -H "x-tenant-id: 123e4567-e89b-12d3-a456-426614174000" \\\n  -H "Content-Type: application/json" \\\n  -d '{"name": "Premium Widget", "price": 99.99}'` },
              { label: "Node.js SDK", lang: "javascript", code: `import { Fabric } from "fabric-io";\n\nconst client = new Fabric({ apiKey: "sk_live_...", tenantId: "123..." });\nawait client.catalog.create({ name: "Premium Widget", price: 99.99 });` }
            ]}
          />

          <h3 id="key-types" className="text-xl font-semibold mt-10 mb-4 scroll-mt-24">Key Types</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            When you generate keys in the Tenant Management dashboard, you can create two types:
          </p>
          <ul className="list-disc pl-6 space-y-2 mb-6 text-muted-foreground">
            <li><strong>Secret Keys (<code className="text-foreground">sk_live_...</code>)</strong>: Have full write permissions or granular admin scopes. <strong>Never expose these in a browser.</strong></li>
            <li><strong>Publishable Keys (<code className="text-foreground">pk_live_...</code>)</strong>: Strictly read-only. Safe to use in client-side applications to fetch public product catalogs.</li>
          </ul>

          <h3 id="scopes" className="text-xl font-semibold mt-10 mb-4 scroll-mt-24">Scopes & Permissions</h3>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform enforces strict ABAC (Attribute-Based Access Control). Your API key must contain the correct scope for the endpoint.
          </p>
          
          <div className="border rounded-lg overflow-hidden my-6">
            <table className="w-full text-sm text-left">
              <thead className="bg-muted">
                <tr>
                  <th className="px-4 py-3 font-medium">Scope</th>
                  <th className="px-4 py-3 font-medium">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y">
                <tr>
                  <td className="px-4 py-3 font-mono text-primary">catalog:read</td>
                  <td className="px-4 py-3 text-muted-foreground">List and search products.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 font-mono text-primary">catalog:write</td>
                  <td className="px-4 py-3 text-muted-foreground">Create and edit products.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 font-mono text-primary">orders:write</td>
                  <td className="px-4 py-3 text-muted-foreground">Create and modify orders.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 font-mono text-primary">*</td>
                  <td className="px-4 py-3 text-muted-foreground">Wildcard access (Admin only).</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        <section id="best-practices" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Security Best Practices</h2>
          
          <div className="bg-destructive/10 border border-destructive/20 rounded-lg p-4 my-6">
            <h4 className="text-destructive font-semibold mb-2 flex items-center">
              <svg className="w-4 h-4 mr-2" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
              </svg>
              Critical Security Warning
            </h4>
            <p className="text-sm text-destructive/90">
              Never commit your <code className="font-mono">sk_live_</code> keys to Git, and never expose them in frontend client code (React, Vue, mobile apps). If a key is compromised, instantly revoke it in the dashboard.
            </p>
          </div>
        </section>

      </div>

      {/* Right Sidebar - Table of Contents */}
      <div className="hidden xl:block w-64 shrink-0">
        <div className="sticky top-12 pt-4">
          <TableOfContents items={tocItems} />
        </div>
      </div>

    </div>
  )
}
