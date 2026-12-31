import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "1. Overview & Tier Limits", level: 2 },
  { id: "sliding-window", title: "2. Redis Sliding Window Log Algorithm", level: 2 },
  { id: "rate-limit-response", title: "3. 429 Rate Limit Exceeded Response", level: 2 },
  { id: "usage-metering", title: "4. Monthly Usage Metering & 402 Payment Required", level: 2 },
  { id: "ip-allowlisting", title: "5. Tenant IP Allowlisting & Firewalls", level: 2 },
  { id: "client-handling", title: "6. Client Backoff & Jitter Strategies", level: 2 },
]

export default function RateLimitingDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-purple-500/10 text-purple-400 border border-purple-500/20">
            Platform Protection
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            Sliding Window Log
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            Redis Sorted Sets
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Rate Limiting &amp; Usage Metering</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Sub-millisecond API rate limiting and monthly quota metering powered by Redis. 
          Protects platform availability against noisy neighbors and DDoS attacks using a sliding window log algorithm.
        </p>

        {/* 1. Overview & Tier Limits */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview &amp; Tier Limits</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Rate limiting is enforced at the gateway and middleware layer in <code>platform/src/middleware/rate_limiter.rs</code>. 
            Limits are bound to the combination of the authenticated <code>tenant_id</code> and the caller's IP address:
          </p>

          <div className="overflow-x-auto my-6 border border-border/60 rounded-xl bg-card">
            <table className="min-w-[650px] w-full text-sm text-left border-collapse">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Pricing Tier</th>
                  <th className="px-4 py-3 font-semibold">Sliding Window Limit</th>
                  <th className="px-4 py-3 font-semibold">Monthly Quota</th>
                  <th className="px-4 py-3 font-semibold">Enforcement Action</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400 font-semibold">Free Tier</td>
                  <td className="px-4 py-3 text-muted-foreground">100 req / minute</td>
                  <td className="px-4 py-3 text-muted-foreground">10,000 requests</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">429 on bursts / 402 on monthly limit</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400 font-semibold">Growth Tier</td>
                  <td className="px-4 py-3 text-muted-foreground">1,000 req / minute</td>
                  <td className="px-4 py-3 text-muted-foreground">1,000,000 requests</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">429 on bursts / 402 on monthly limit</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400 font-semibold">Enterprise Tier</td>
                  <td className="px-4 py-3 text-emerald-400">Unlimited (Bypassed)</td>
                  <td className="px-4 py-3 text-emerald-400">Contractual / Infinite</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Zero middleware throttling</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 2. Redis Sliding Window Log Algorithm */}
        <section id="sliding-window" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Redis Sliding Window Log Algorithm</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Unlike crude fixed-window counters that allow double-bursts at the boundary of a minute, our Rust middleware 
            implements an exact <strong>Sliding Window Log</strong> using Redis Sorted Sets:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="platform/src/middleware/rate_limiter.rs"
            code={`let key = format!("rate_limit:sliding:{}:{}", tenant_id, ip);

let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
let window_size_ms = 60_000; // 1-minute window
let window_start = now.saturating_sub(window_size_ms);

// 1. Remove expired timestamps outside the 60-second window
redis::cmd("ZREMRANGEBYSCORE")
    .arg(&key).arg("-inf").arg(window_start)
    .query_async(&mut conn).await?;

// 2. Count remaining requests within active window
let current_count: u64 = redis::cmd("ZCARD")
    .arg(&key)
    .query_async(&mut conn).await?;

if current_count >= limit {
    return Ok(req.into_response(HttpResponse::TooManyRequests().json(...)));
}

// 3. Record new request timestamp
let member = format!("{}-{}", now, uuid::Uuid::new_v4());
redis::cmd("ZADD").arg(&key).arg(now).arg(member).query_async(&mut conn).await?;

// 4. Set auto-expiring TTL of 60s to prevent Redis memory leaks
redis::cmd("EXPIRE").arg(&key).arg(60).query_async(&mut conn).await?;`}
          />
        </section>

        {/* 3. 429 Rate Limit Exceeded Response */}
        <section id="rate-limit-response" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. 429 Rate Limit Exceeded Response</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            When a tenant exceeds their per-minute allocation, the API Gateway immediately rejects the call with an HTTP 429:
          </p>

          <DocsCodeBlock 
            language="json"
            filename="HTTP 429 Payload"
            code={`{
  "error": "rate_limit_exceeded",
  "message": "Per-minute API limit exceeded for your pricing tier",
  "limit": 100
}`}
          />
        </section>

        {/* 4. Monthly Usage Metering & 402 Payment Required */}
        <section id="usage-metering" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">4. Monthly Usage Metering &amp; 402 Payment Required</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            In addition to per-minute rate limiting, <code>TenantAuthMiddleware</code> tracks cumulative monthly volume 
            using persistent Redis counters:
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`# Monthly counter key structure in Redis
INCR usage:9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d:2026-11
EXPIRE usage:9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d:2026-11 5184000 # 60 days`}
          />

          <p className="leading-7 text-muted-foreground mt-4 mb-4">
            If the tenant exceeds their tier quota, the gateway halts execution and returns <code>402 Payment Required</code>:
          </p>

          <DocsCodeBlock 
            language="json"
            filename="HTTP 402 Payment Required"
            code={`{
  "error": "Payment Required",
  "message": "Usage limit exceeded for current pricing tier",
  "tier": "Free",
  "limit": 10000,
  "current_usage": 10001
}`}
          />
        </section>

        {/* 5. Tenant IP Allowlisting & Firewalls */}
        <section id="ip-allowlisting" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">5. Tenant IP Allowlisting &amp; Firewalls</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Tenants can configure network-level security boundaries. If <code>ip_whitelist_enabled</code> is set to <code>"true"</code> 
            in Redis (<code>tenant:&#123;tenant_id&#125;:security</code>), the auth middleware verifies the caller's IP against the Redis Set:
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`# Check membership in Redis Set
SISMEMBER tenant:9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d:allowed_ips "194.25.0.1"`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            If the calling IP address is not an authorized member of the set, the gateway rejects the request with 
            <code>403 Forbidden: IP address not allowed for this tenant</code>.
          </p>
        </section>

        {/* 6. Client Backoff & Jitter Strategies */}
        <section id="client-handling" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">6. Client Backoff &amp; Jitter Strategies</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            All official SDKs (<code>fabric-io</code> for TypeScript and <code>caas-platform</code> for Python) implement automatic 
            exponential backoff with full jitter to recover seamlessly from rate limit bursts:
          </p>

          <DocsCodeBlock 
            language="typescript"
            filename="SDK Automatic Retry"
            code={`import { Fabric } from 'fabric-io';

const client = new Fabric({
  apiKey: process.env.CAAS_SECRET_KEY,
  // Automatic retry configuration
  maxRetries: 3,
  retryDelayMs: 500
});

// If a 429 is encountered, the SDK automatically pauses and retries`}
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
