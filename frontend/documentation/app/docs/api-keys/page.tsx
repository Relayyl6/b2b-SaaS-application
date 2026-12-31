import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "1. Overview & Architecture", level: 2 },
  { id: "key-anatomy", title: "2. Key Anatomy & Formats", level: 2 },
  { id: "hashing-security", title: "3. Cryptographic Storage & SHA-256", level: 2 },
  { id: "authentication-headers", title: "4. Header Transmission & Validation", level: 2 },
  { id: "permissions-scoping", title: "5. Granular Permissions & Scoping", level: 2 },
  { id: "key-rotation", title: "6. Zero-Downtime Key Rotation", level: 2 },
  { id: "secret-scanning", title: "7. GitHub Secret Scanning & Revocation", level: 2 },
]

export default function ApiKeysDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-amber-500/10 text-amber-400 border border-amber-500/20">
            Machine-to-Machine
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            SHA-256 Hashed
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            Sub-Millisecond Redis Validation
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">API Keys Authentication</h1>
        <p className="text-lg text-muted-foreground mb-10">
          The primary authentication primitive for backend services, automation daemons, and programmatic API integrations. 
          Features scoped tenant isolation, base58 cryptographic entropy, SHA-256 storage, and real-time Redis verification.
        </p>

        {/* 1. Overview & Architecture */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview &amp; Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            API Keys provide long-lived credentials for server-to-server communication without requiring user interaction. 
            When a request reaches the API Gateway, the <code>TenantAuthMiddleware</code> inspects the credentials, resolves 
            the associated tenant metadata from the Redis cache in &lt;1ms, verifies active status, and injects the 
            authenticated <code>TenantContext</code> for downstream services.
          </p>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">SHA-256 at Rest</h3>
              <p className="text-xs text-muted-foreground">Plaintext keys are displayed once upon creation and never stored in the database.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Base58 Entropy</h3>
              <p className="text-xs text-muted-foreground">Generated from 32 cryptographically random bytes encoded with base58 to eliminate ambiguous glyphs.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Redis Fast-Path</h3>
              <p className="text-xs text-muted-foreground">Cached under <code>api_key:&#123;key&#125;</code> for instant validation with zero database query overhead.</p>
            </div>
          </div>
        </section>

        {/* 2. Key Anatomy & Formats */}
        <section id="key-anatomy" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Key Anatomy &amp; Formats</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Our key generation pipeline in <code>tenant-management/src/auth.rs</code> assembles keys using a structured, human-readable prefix 
            followed by high-entropy base58 random data:
          </p>

          <DocsCodeBlock 
            language="bash"
            filename="Key Format"
            code={`# Secret Key (Live Production)
sk_live_YOUR_SECRET_KEY_HERE

# Secret Key (Sandbox / Testing)
sk_test_YOUR_SANDBOX_KEY_HERE

# Publishable Key (Client-Side Browser Storefronts)
pk_live_YOUR_PUBLISHABLE_KEY_HERE

# Restricted Scoped Key (Specific Microservice Permissions)
rk_live_YOUR_RESTRICTED_KEY_HERE`}
          />

          <div className="overflow-x-auto my-6 border border-border/60 rounded-xl bg-card">
            <table className="min-w-[650px] w-full text-sm text-left border-collapse">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Prefix Segment</th>
                  <th className="px-4 py-3 font-semibold">Allowed Values</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">key_type</td>
                  <td className="px-4 py-3 text-muted-foreground">sk (Secret), pk (Publishable), rk (Restricted)</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Designates access authority and exposure risk.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">environment</td>
                  <td className="px-4 py-3 text-muted-foreground">live, test</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Routes to production data or isolated sandbox test data.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">random_entropy</td>
                  <td className="px-4 py-3 text-muted-foreground">26 characters (Base58)</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Excludes ambiguous characters (0, O, I, l) to prevent transcription bugs.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">prefix index</td>
                  <td className="px-4 py-3 text-muted-foreground">First 10 characters (e.g. sk_live_7c)</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Stored in SQL for fast index lookup and UI identification.</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 3. Cryptographic Storage & SHA-256 */}
        <section id="hashing-security" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Cryptographic Storage &amp; SHA-256</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Unlike user passwords (which use <strong>Argon2</strong> for high-cost dictionary defense), API Keys possess 192+ bits of 
            pure entropy and require high-frequency sub-millisecond gateway validation. Therefore, API keys are stored as <strong>SHA-256</strong> hashes:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="tenant-management/src/auth.rs"
            code={`pub fn generate_api_key(key_type: &str, environment: &str) -> ApiKey {
    let mut rng = rand::thread_rng();
    let random_bytes: Vec<u8> = (0..32).map(|_| rng.gen::<u8>()).collect();
    let random_part = bs58::encode(&random_bytes).into_string();

    let plaintext = format!("{}_{}_{}", key_type, environment, &random_part[..26]);

    // Compute SHA-256 hash for permanent DB storage
    let mut hasher = Sha256::new();
    hasher.update(plaintext.as_bytes());
    let hash = format!("{:x}", hasher.finalize());

    // First 10 chars indexed for identification without leaking secret
    let prefix = plaintext[..10].to_string();

    ApiKey { plaintext, prefix, hash }
}`}
          />
        </section>

        {/* 4. Header Transmission & Validation */}
        <section id="authentication-headers" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">4. Header Transmission &amp; Validation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The API Gateway accepts API keys in either the <code>X-API-Key</code> custom header or the standard <code>Authorization: Bearer</code> header:
          </p>

          <DocsCodeBlock 
            language="bash"
            tabs={[
              {
                label: "X-API-Key Header (Recommended)",
                lang: "bash",
                code: `curl -X GET "https://api.caas-platform.com/v1/orders" \\
  -H "X-API-Key: sk_live_YOUR_SECRET_KEY_HERE" \\
  -H "Content-Type: application/json"`
              },
              {
                label: "Bearer Header",
                lang: "bash",
                code: `curl -X GET "https://api.caas-platform.com/v1/orders" \\
  -H "Authorization: Bearer sk_live_YOUR_SECRET_KEY_HERE" \\
  -H "Content-Type: application/json"`
              },
              {
                label: "401 Invalid Key Response",
                lang: "json",
                code: `{
  "error": "Unauthorized",
  "message": "Invalid API key"
}`
              },
              {
                label: "401 Inactive Key Response",
                lang: "json",
                code: `{
  "error": "Unauthorized",
  "message": "API key inactive"
}`
              }
            ]}
          />
        </section>

        {/* 5. Granular Permissions & Scoping */}
        <section id="permissions-scoping" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">5. Granular Permissions &amp; Scoping</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Each API key carries an explicit list of permissions stored in the <code>ApiKeyRecord</code>. 
            The <code>RequirePermission</code> Actix middleware checks incoming requests against these permissions:
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`# Generate restricted key for inventory sync daemon
curl -X POST "https://api.caas-platform.com/v1/tenants/9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d/keys" \\
  -H "Authorization: Bearer sk_live_admin_..." \\
  -H "Content-Type: application/json" \\
  -d '{
    "name": "Warehouse Scanner Daemon",
    "key_type": "rk",
    "environment": "live",
    "permissions": ["inventory:read", "inventory:reserve", "catalog:read"]
  }'`}
          />
        </section>

        {/* 6. Zero-Downtime Key Rotation */}
        <section id="key-rotation" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">6. Zero-Downtime Key Rotation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Keys can be rotated without service interruption by providing an <code>overlap_hours</code> window. 
            During this window, both the existing key and the new replacement key authenticate concurrently:
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST "https://api.caas-platform.com/v1/tenants/api-keys/rotate" \\
  -H "X-API-Key: sk_live_YOUR_CURRENT_KEY" \\
  -H "Content-Type: application/json" \\
  -d '{
    "old_key_prefix": "sk_live_5g",
    "overlap_hours": 48
  }'`}
          />
        </section>

        {/* 7. Secret Scanning */}
        <section id="secret-scanning" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">7. GitHub Secret Scanning &amp; Revocation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform is integrated with GitHub Secret Scanning using standard regex patterns for <code>sk_live_...</code> and <code>rk_live_...</code>. 
            When a leaked credential is detected in a public repository:
          </p>
          <ol className="list-decimal pl-6 space-y-2 text-muted-foreground">
            <li>GitHub issues an authenticated HMAC-SHA256 webhook to <code>/api/v1/webhooks/security/github-scanning</code>.</li>
            <li>Our Rust event listener updates the database record to <code>is_active = false</code>.</li>
            <li>The key is immediately evicted from the Redis cache, returning <code>401 Unauthorized: API key inactive</code> in under 5 milliseconds.</li>
            <li>An automated security notification is dispatched to the tenant's admin team.</li>
          </ol>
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
