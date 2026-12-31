import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [{"id": "rbac", "title": "1. Custom RBAC Engine", "level": 2}, {"id": "abac", "title": "2. ABAC (Attribute-Based Access)", "level": 2}]

export default function RbacDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">RBAC & ABAC</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Fine-grained permissions matrix and attribute-based access controls.
        </p>

        
        <section id="rbac" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Custom RBAC Engine</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Standard roles (Admin, Editor) fail in B2B context. We offer a completely custom permissions matrix powered by <strong>Casbin</strong>.
            You can create roles like "Inventory Manager" that can only perform specific actions.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/tenants/roles \\
  -d '{"role_name": "Inventory Manager", "permissions": ["inventory:read", "inventory:update"]}'`}
          />
        </section>

        <section id="abac" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. ABAC Engine</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Attribute-Based Access Control (ABAC) powered by AWS Cedar Policy handles complex conditional access.
            For example, you can enforce that an invoice can only be approved if the amount is less than $10,000.
          </p>
          <DocsCodeBlock 
            language="json"
            code={`{
  "policy": "permit(principal, action == Action::\"Approve\", resource) when { resource.amount < 10000 };"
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
