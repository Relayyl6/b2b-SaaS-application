import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "tenants", title: "Tenant Management", level: 2 },
  { id: "api-keys", title: "API Keys", level: 2 },
  { id: "custom-fields", title: "Custom Fields", level: 2 },
]

export default function TenantsApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-3xl sm:text-4xl font-extrabold tracking-tight mb-4">Tenants API</h1>
        <p className="text-base sm:text-lg text-muted-foreground mb-8">
          Provision workspaces, manage API keys, and define custom data schemas.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The Tenants API is the foundational administrative layer. It handles the core multi-tenant provisioning, API key rotation for server-to-server auth, and schema extensibility via custom fields.
          </p>
          <div className="bg-muted p-4 rounded-md mb-4">
            <h4 className="font-medium">Authentication</h4>
            <p className="text-sm">Requires <code>tenants:write</code>, <code>tenants:read</code>, or <code>api_keys:write</code> scopes. Primarily restricted to platform admins and tenant admins.</p>
          </div>
        </section>

        <section id="tenants" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Tenant Provisioning &amp; Configuration</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Create and configure billing plans for tenants.
          </p>
          <DocsCodeBlock language="bash" code={`POST /v1/tenants
GET /v1/tenants
GET /v1/tenants/{tenant_id}
PUT /v1/tenants/{tenant_id}
DELETE /v1/tenants/{tenant_id}`} />
        </section>

        <section id="api-keys" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">API Keys</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Generate and revoke HMAC-hashed API keys for your tenant integrations.
          </p>
          <h3 className="text-lg font-medium mb-2">Generate Key</h3>
          <DocsCodeBlock language="bash" code={`POST /v1/tenants/{tenant_id}/keys`} />
          <DocsCodeBlock language="json" code={`{
  "name": "Production Storefront",
  "scopes": ["catalog:read", "orders:write"]
}`} />
          <h3 className="text-lg font-medium mt-4 mb-2">List & Revoke</h3>
          <DocsCodeBlock language="bash" code={`GET /v1/tenants/{tenant_id}/keys
DELETE /v1/tenants/{tenant_id}/keys/{key_id}`} />
        </section>

        <section id="custom-fields" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Custom Fields</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Extend platform entities (e.g. Products, Users, Orders) by defining custom JSON schemas.
          </p>
          <h3 className="text-lg font-medium mb-2">Create Custom Field</h3>
          <DocsCodeBlock language="bash" code={`POST /v1/tenants/fields`} />
          <DocsCodeBlock language="json" code={`{
  "entity_type": "product",
  "field_name": "warranty_months",
  "field_type": "number",
  "is_required": false
}`} />
          <h3 className="text-lg font-medium mt-4 mb-2">Get Entity Fields</h3>
          <DocsCodeBlock language="bash" code={`GET /v1/tenants/fields/{entity_type}`} />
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
