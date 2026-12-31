import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "overview", title: "1. Overview & RS256 Architecture", level: 2 },
  { id: "token-structure", title: "2. Claims Structure & Token Anatomy", level: 2 },
  { id: "jwks-verification", title: "3. Gateway JWKS Verification (Zero-Trust)", level: 2 },
  { id: "lifetimes-refresh", title: "4. Token Lifetimes & Dual-Token Refresh", level: 2 },
  { id: "mfa-stepup", title: "5. MFA Verification & Step-Up Auth", level: 2 },
  { id: "revocation", title: "6. Real-Time Revocation via Redis Blocklist", level: 2 },
]

export default function JwtDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-purple-500/10 text-purple-400 border border-purple-500/20">
            User Sessions
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            RS256 Asymmetric
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/20">
            JWKS Verified
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">JWT &amp; Bearer Tokens</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Stateless, horizontally scalable user session tokens cryptographically signed using RS256 RSA keypairs. 
          Carries embedded tenant isolation IDs, RBAC roles, pricing tiers, and real-time Redis revocation checks.
        </p>

        {/* 1. Overview & RS256 Architecture */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview &amp; RS256 Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The CaaS platform utilizes asymmetric <strong>RS256 (RSA Signature with SHA-256)</strong> for all user authentication tokens. 
            The <code>user-management</code> microservice holds the private RSA key (`JWT_PRIVATE_KEY`) to sign tokens during signin, 
            while the API Gateway and microservices verify incoming tokens using the public JSON Web Key Set (`jwks.json`).
          </p>
          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Asymmetric Security</h3>
              <p className="text-xs text-muted-foreground">Only the isolated auth service holds the private key; gateway and workers only have public JWKs.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">15-Min Short Lifetimes</h3>
              <p className="text-xs text-muted-foreground">Access tokens expire in 15 minutes, drastically limiting the window of exposure if intercepted.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">Embedded RLS Context</h3>
              <p className="text-xs text-muted-foreground"><code>tenant_id</code> and <code>tier</code> are parsed directly from the token, preventing database lookups.</p>
            </div>
          </div>
        </section>

        {/* 2. Claims Structure */}
        <section id="token-structure" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Claims Structure &amp; Token Anatomy</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The JWT payload strictly reflects the Rust struct definitions in <code>user-management/src/models.rs</code> and <code>platform/src/middleware/tenant_middleware.rs</code>:
          </p>

          <DocsCodeBlock 
            language="json"
            filename="JWT Payload (Decoded)"
            code={`{
  "sub": "4c94b7c2-19e3-4f9e-a89c-512019a84210",
  "role": "TenantAdmin",
  "tenant_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d",
  "tier": "Growth",
  "mfa_verified": true,
  "exp": 1795641600
}`}
          />

          <div className="overflow-x-auto my-6 border border-border/60 rounded-xl bg-card">
            <table className="min-w-[650px] w-full text-sm text-left border-collapse">
              <thead className="bg-muted/50 border-b border-border/60 text-xs uppercase tracking-wider text-muted-foreground">
                <tr>
                  <th className="px-4 py-3 font-semibold">Claim</th>
                  <th className="px-4 py-3 font-semibold">Type</th>
                  <th className="px-4 py-3 font-semibold">Description</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-border/40 font-mono text-xs">
                <tr>
                  <td className="px-4 py-3 text-purple-400">sub</td>
                  <td className="px-4 py-3 text-muted-foreground">Uuid</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">The unique UUID identifier of the authenticated user.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">role</td>
                  <td className="px-4 py-3 text-muted-foreground">UserRole enum</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">RBAC role: <code>Admin</code>, <code>TenantAdmin</code>, or <code>User</code>.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">tenant_id</td>
                  <td className="px-4 py-3 text-muted-foreground">Uuid</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">The tenant organization boundary. Used directly by PostgreSQL RLS.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">tier</td>
                  <td className="px-4 py-3 text-muted-foreground">PricingTier enum</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Subscription tier (<code>Free</code>, <code>Growth</code>, <code>Enterprise</code>) governing rate limits.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">mfa_verified</td>
                  <td className="px-4 py-3 text-muted-foreground">boolean</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Indicates whether multi-factor step-up authentication has been fulfilled.</td>
                </tr>
                <tr>
                  <td className="px-4 py-3 text-purple-400">exp</td>
                  <td className="px-4 py-3 text-muted-foreground">integer (timestamp)</td>
                  <td className="px-4 py-3 font-sans text-muted-foreground">Unix timestamp when the token expires (15 min for access, 7 days for refresh).</td>
                </tr>
              </tbody>
            </table>
          </div>
        </section>

        {/* 3. Gateway JWKS Verification */}
        <section id="jwks-verification" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Gateway JWKS Verification (Zero-Trust)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The API Gateway enforces a strict zero-trust verification model. Tokens must declare a valid <code>kid</code> (Key ID) 
            matching the platform's public key (e.g. <code>caas_prod_key_001</code>). If no matching key is found in <code>jwks.json</code>, 
            the request is rejected with <code>401 Unauthorized</code>:
          </p>

          <DocsCodeBlock 
            language="rust"
            filename="user-management/src/auth.rs"
            code={`// RS256 header with explicit Key ID
let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
header.kid = Some("caas_prod_key_001".to_string());

let access_exp = chrono::Utc::now()
    .checked_add_signed(chrono::Duration::minutes(15))
    .unwrap()
    .timestamp() as usize;

let access_token = encode(&header, &access_claims, &encoding_key)?;`}
          />
        </section>

        {/* 4. Lifetimes & Dual-Token Refresh */}
        <section id="lifetimes-refresh" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">4. Token Lifetimes &amp; Dual-Token Refresh</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Upon successful authentication, the server mints a dual-token pair:
          </p>
          <ul className="list-disc pl-6 space-y-2 text-muted-foreground mb-6">
            <li><strong>Access Token:</strong> Valid for <strong>15 minutes</strong>. Used to authorize requests via <code>Authorization: Bearer &lt;token&gt;</code>.</li>
            <li><strong>Refresh Token:</strong> Valid for <strong>7 days</strong>. Exchanged at the public endpoint <code>/api/v1/users/refresh</code> to receive a fresh access token without re-entering credentials.</li>
          </ul>

          <DocsCodeBlock 
            language="bash"
            tabs={[
              {
                label: "Refresh Request",
                lang: "bash",
                code: `curl -X POST "https://api.caas-platform.com/v1/users/refresh" \\
  -H "Content-Type: application/json" \\
  -d '{
    "refresh_token": "<YOUR_REFRESH_TOKEN>"
  }'`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "access_token": "<YOUR_ACCESS_TOKEN>",
  "refresh_token": "<YOUR_REFRESH_TOKEN>",
  "expires_in": 900,
  "token_type": "Bearer"
}`
              }
            ]}
          />
        </section>

        {/* 5. MFA Step-Up */}
        <section id="mfa-stepup" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">5. MFA Verification &amp; Step-Up Auth</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The <code>TenantAuthMiddleware</code> automatically enforces Step-Up Multi-Factor Authentication on sensitive endpoints:
          </p>
          <ul className="list-disc pl-6 space-y-1 text-muted-foreground mb-4 font-mono text-xs">
            <li>/api/v1/payments/*</li>
            <li>/api/v1/users/security/*</li>
            <li>/api/v1/tenants/billing/*</li>
          </ul>
          <p className="leading-7 text-muted-foreground mb-4">
            If the user has MFA enabled in Redis (<code>user:&#123;user_id&#125;:security.mfa_enabled = "true"</code>) but the incoming token has 
            <code>mfa_verified = false</code>, the gateway halts execution and returns <code>403 Forbidden: MFA required for this route</code>.
          </p>
        </section>

        {/* 6. Real-Time Revocation via Redis */}
        <section id="revocation" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">6. Real-Time Revocation via Redis Blocklist</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            When a user logs out or an admin terminates a session, the token is added to a Redis blocklist key:
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`# Key format in Redis with TTL matching remaining token lifespan
SET revoked_token:eyJhbGciOiJSUzI1NiIs... "revoked" EX 900`}
          />

          <p className="leading-7 text-muted-foreground mt-4">
            The Actix middleware checks <code>EXISTS revoked_token:&#123;token&#125;</code> before parsing the cryptographic signature. 
            If found, it returns immediate rejection:
          </p>

          <DocsCodeBlock 
            language="json"
            code={`{
  "error": "Unauthorized",
  "message": "Token revoked"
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
