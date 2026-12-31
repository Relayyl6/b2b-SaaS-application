import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "outbox-pattern", title: "1. Outbox Pattern", level: 2 },
  { id: "retry-policy", title: "2. Retry Policy", level: 2 },
  { id: "dlq", title: "3. Dead Letter Queue", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Handling Webhook Retries</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Configure the durable outbox pattern and Dead Letter Queues (DLQ) for guaranteed webhook delivery.
        </p>

        <section id="outbox-pattern" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Outbox Pattern</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All webhooks use the Transactional Outbox Pattern to guarantee message delivery. Events are written to the database in the same transaction as the domain state change, then published to Redis Streams asynchronously.
          </p>
        </section>

        <section id="retry-policy" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Retry Policy</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            If a webhook fails, the platform automatically retries with exponential backoff. You can configure the retry schedule.
          </p>
          <DocsCodeBlock 
            language="json"
            code={`{
  "retry_policy": {
    "max_attempts": 5,
    "backoff_multiplier": 2.0,
    "initial_interval_ms": 1000
  }
}`}
          />
        </section>

        <section id="dlq" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Dead Letter Queue</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            After max attempts, failed webhooks are routed to a DLQ (Dead Letter Queue) where they can be manually inspected and replayed.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X GET https://api.caas-platform.com/v1/webhooks/dlq \\
  -H "x-tenant-id: YOUR_TENANT_ID"`}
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
