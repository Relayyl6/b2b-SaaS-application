import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "breaking-changes", title: "1. Breaking Changes", level: 2 },
  { id: "data-migration", title: "2. Data Migration", level: 2 },
  { id: "updating-sdk", title: "3. Updating SDK", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Migrating from v1 to v2</h1>
        <p className="text-lg text-muted-foreground mb-10">
          A comprehensive guide to upgrading your infrastructure to CaaS Platform v2.0.
        </p>

        <section id="breaking-changes" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Breaking Changes</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            API Keys now require the `sk_live_` or `sk_test_` prefix. The legacy REST endpoints for bulk operations have been replaced with gRPC and WebSocket streams for performance.
          </p>
        </section>

        <section id="data-migration" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Data Migration</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Use the zero-ETL Debezium CDC pipeline to continuously stream data from your v1 database to v2 while remaining online.
          </p>
        </section>

        <section id="updating-sdk" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Updating SDK</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Upgrade your TypeScript SDK to v2.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`npm install fabric-io@2.0.0`}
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
