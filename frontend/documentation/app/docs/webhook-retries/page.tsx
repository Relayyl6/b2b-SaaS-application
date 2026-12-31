import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "schedule", title: "Retry Schedule", level: 2 },
  { id: "best-practices", title: "Best Practices", level: 2 },
]

export default function WebhookRetriesDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Webhook Retries</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Understand how the CaaS Platform handles failed webhook deliveries and the exponential backoff schedule.
        </p>

        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Network issues, server downtime, or application errors can occasionally cause a webhook delivery to fail. 
            The platform considers any HTTP response status outside the <code>200-299</code> range as a failure.
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            When a delivery fails, the platform automatically schedules a retry using an exponential backoff strategy, 
            attempting delivery up to a maximum of <strong>10 times</strong>.
          </p>
        </section>

        <section id="schedule" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Retry Schedule</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Failed webhooks are retried according to the following schedule based on the number of previous failed attempts:
          </p>
          
          <div className="border rounded-lg overflow-hidden my-6">
            <table className="w-full text-sm text-left">
              <thead className="bg-muted">
                <tr>
                  <th className="px-4 py-3 font-medium">Attempt</th>
                  <th className="px-4 py-3 font-medium">Delay Before Retry</th>
                </tr>
              </thead>
              <tbody className="divide-y">
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">1st failure (0 previous retries)</td>
                  <td className="px-4 py-3 font-mono">30 seconds</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">2nd failure (1 previous retry)</td>
                  <td className="px-4 py-3 font-mono">60 seconds</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">3rd failure (2 previous retries)</td>
                  <td className="px-4 py-3 font-mono">5 minutes</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">4th failure (3 previous retries)</td>
                  <td className="px-4 py-3 font-mono">15 minutes</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">5th failure (4 previous retries)</td>
                  <td className="px-4 py-3 font-mono">1 hour</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-muted-foreground">6th to 10th failure</td>
                  <td className="px-4 py-3 font-mono">2 hours</td>
                </tr>
              </tbody>
            </table>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            If the 10th retry attempt fails, the platform marks the webhook delivery as failed permanently and ceases retrying.
          </p>
        </section>

        <section id="best-practices" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">Best Practices</h2>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground">
            <li><strong>Idempotency:</strong> Because network timeouts can cause a webhook to be delivered more than once (e.g., if we didn't receive your 200 OK in time), ensure your webhook handler is idempotent. You can use the <code>id</code> field or a combination of event data to track already-processed webhooks.</li>
            <li><strong>Respond quickly:</strong> The webhook dispatcher enforces a 10-second timeout. Always return a 2xx status code immediately before performing heavy asynchronous processing.</li>
            <li><strong>Monitor errors:</strong> Ensure you log and monitor incoming webhook errors in your system to avoid silently dropping events when your endpoints fail consistently.</li>
          </ul>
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
