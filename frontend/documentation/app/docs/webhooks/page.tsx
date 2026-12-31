import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "registering", title: "Registering Webhooks", level: 2 },
  { id: "managing", title: "Managing Webhooks", level: 2 },
]

export default function WebhooksDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Webhooks</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Listen to real-time events across the CaaS Platform using webhooks.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Webhooks allow your application to receive real-time HTTP POST notifications when events occur in your tenant.
            Instead of polling the API to check for updates, the platform actively pushes data to your configured endpoint URL.
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            Common use cases for webhooks include updating local database records when an order is created, 
            triggering a downstream fulfillment process when a payment succeeds, or alerting administrators when inventory runs low.
          </p>
        </section>

        <section id="registering" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Registering Webhooks</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            To start receiving events, you must register a webhook endpoint via the API. You will need to provide an <code>endpoint_url</code>,
            a <code>secret</code> for signing the payloads, and an array of <code>events</code> you wish to subscribe to.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/webhooks \\
  -H "Content-Type: application/json" \\
  -H "Authorization: Bearer YOUR_TENANT_API_KEY" \\
  -d '{
    "endpoint_url": "https://your-domain.com/webhooks/caas",
    "secret": "<YOUR_WEBHOOK_SECRET>",
    "events": ["order.created", "payment.success"]
  }'`}
          />
          <p className="leading-7 text-muted-foreground mt-4 mb-4">
            The API will return the created registration object:
          </p>
          <DocsCodeBlock 
            language="json"
            code={`{
  "id": "123e4567-e89b-12d3-a456-426614174000",
  "tenant_id": "987fcdeb-51a2-43d7-9012-3456789abcde",
  "endpoint_url": "https://your-domain.com/webhooks/caas",
  "secret": "<YOUR_WEBHOOK_SECRET>",
  "events": ["order.created", "payment.success"],
  "enabled": true,
  "created_at": "2026-09-14T10:00:00Z",
  "updated_at": "2026-09-14T10:00:00Z"
}`}
          />
        </section>

        <section id="managing" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Managing Webhooks</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            You can list all configured webhooks for your tenant, or delete them when they are no longer needed. 
            Deleting a webhook sets its <code>enabled</code> status to false.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`# List webhooks
curl -X GET https://api.caas-platform.com/v1/webhooks \\
  -H "Authorization: Bearer YOUR_TENANT_API_KEY"

# Delete a webhook
curl -X DELETE https://api.caas-platform.com/v1/webhooks/123e4567-e89b-12d3-a456-426614174000 \\
  -H "Authorization: Bearer YOUR_TENANT_API_KEY"`}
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
