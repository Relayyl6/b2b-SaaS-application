import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "import", title: "Importing the Collection", level: 2 },
  { id: "environments", title: "Setting Variables", level: 2 },
  { id: "testing", title: "Running Tests", level: 2 },
]

export default function PostmanDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Postman Collection</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The CaaS Postman collection is automatically generated from our OpenAPI 3.0 specification.
        </p>

        <section id="import" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Importing the Collection</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            You can import our API directly into Postman using our OpenAPI endpoint.
          </p>
          <DocsCodeBlock 
            language="text"
            code={`URL: https://api.caas-platform.com/api-docs/openapi.json`}
          />
          <p className="leading-7 text-muted-foreground mb-4 mt-4">
            In Postman, click <strong>Import</strong> and paste the URL above.
          </p>
        </section>

        <section id="environments" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Setting Variables</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Configure your Postman Environment with the following variables to authorize requests globally:
          </p>
          <ul className="list-disc pl-6 space-y-3 text-muted-foreground mb-6">
            <li><code>baseUrl</code>: <code>https://api.caas-platform.com</code></li>
            <li><code>jwt</code>: (Optional) Your Bearer Token for user-level endpoints.</li>
            <li><code>apiKey</code>: Your secret key (<code>sk_live_...</code>).</li>
            <li><code>tenantId</code>: Your unique Tenant UUID.</li>
          </ul>
        </section>

        <section id="testing" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Running Tests</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our Postman collection includes pre-request scripts that automatically inject your <code>apiKey</code> into the <code>X-API-Key</code> header and the <code>tenantId</code> into the <code>X-Tenant-Id</code> header.
          </p>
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
