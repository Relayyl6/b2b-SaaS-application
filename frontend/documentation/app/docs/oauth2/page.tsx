import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { Mermaid } from "@/components/mermaid"

const tocItems = [
  { id: "overview", title: "1. Overview & PKCE Architecture", level: 2 },
  { id: "flow-diagram", title: "2. OAuth2 + PKCE Sequence Diagram", level: 2 },
  { id: "pkce-implementation", title: "3. Step-by-Step PKCE Implementation", level: 2 },
  { id: "token-exchange", title: "4. Token Exchange Endpoint (/oauth/token)", level: 2 },
  { id: "client-credentials", title: "5. M2M Client Credentials Grant", level: 2 },
  { id: "enterprise-sso", title: "6. Enterprise SSO (SAML 2.0 / OIDC & SCIM)", level: 2 },
]

export default function Oauth2Docs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-4xl">
        <div className="flex items-center gap-2 mb-3">
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-emerald-500/10 text-emerald-400 border border-emerald-500/20">
            OAuth 2.1 Standard
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-zinc-800 text-zinc-300 border border-zinc-700">
            RFC 7636 (PKCE)
          </span>
          <span className="px-2.5 py-1 text-xs font-semibold rounded-md bg-blue-500/10 text-blue-400 border border-blue-500/20">
            SAML &amp; SCIM 2.0
          </span>
        </div>

        <h1 className="text-4xl font-extrabold tracking-tight mb-4">OAuth2 / PKCE Flow</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Federated identity and authorization for Single-Page Apps (SPA), mobile clients, and third-party partner integrations. 
          Enforces Proof Key for Code Exchange (PKCE) to eliminate authorization code interception attacks.
        </p>

        {/* 1. Overview & PKCE Architecture */}
        <section id="overview" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview &amp; PKCE Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Traditional OAuth2 authorization code flows rely on a client secret stored securely on a server. 
            However, single-page applications (React, Vue, Next.js client components) and mobile apps (iOS, Android) cannot 
            securely store secrets. 
          </p>
          <p className="leading-7 text-muted-foreground mb-4">
            The CaaS platform enforces <strong>Proof Key for Code Exchange (PKCE, RFC 7636)</strong> using the 
            <code>S256</code> challenge method. The client generates a high-entropy <code>code_verifier</code> dynamically per login session, 
            sends its SHA-256 hash (<code>code_challenge</code>) during the authorization request, and transmits the plaintext 
            verifier during token exchange to prove identity.
          </p>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-4 mb-8">
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">No Client Secrets Required</h3>
              <p className="text-xs text-muted-foreground">Safe for public web applications, dropshipper storefronts, and mobile applications.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">S256 Mandatory</h3>
              <p className="text-xs text-muted-foreground">Insecure <code>plain</code> challenge transformations are rejected by policy.</p>
            </div>
            <div className="p-4 rounded-lg border border-border/60 bg-muted/30">
              <h3 className="font-semibold text-sm mb-1 text-foreground">RS256 Output Tokens</h3>
              <p className="text-xs text-muted-foreground">Token exchange issues standard 15-minute RS256 JWTs with full tenant RLS context.</p>
            </div>
          </div>
        </section>

        {/* 2. Flow Diagram */}
        <section id="flow-diagram" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. OAuth2 + PKCE Sequence Diagram</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The sequence diagram below illustrates the end-to-end handshake between the client application, user, and CaaS Authorization Server:
          </p>

          <Mermaid
            chart={`sequenceDiagram
    autonumber
    actor User as User
    participant Client as Client (e.g. Expo App)
    participant Auth as Auth Provider (e.g. CaaS Auth)
    
    Client->>User: Authorization Request
    User-->>Client: Authorization Grant
    Client->>Auth: Authorization Grant (code + code_verifier)
    Auth-->>Client: Access Token (RS256 JWT)
    Client->>Auth: Protected Resource (e.g. User Info)
    Auth-->>Client: 200 OK Resource Data`}
            caption="In this diagram, 'client' simply refers to the application and does not imply any specific implementation details, such as whether it runs on a server, desktop, mobile device, or other platform."
          />
        </section>

        {/* 3. Step-by-Step PKCE Implementation */}
        <section id="pkce-implementation" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Step-by-Step PKCE Implementation</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Use native Web Crypto APIs to generate the verifier and challenge in JavaScript/TypeScript:
          </p>

          <DocsCodeBlock 
            language="typescript"
            filename="pkce-auth.ts"
            code={`// 1. Generate 32 cryptographically random bytes
function generateRandomString(length = 48): string {
  const array = new Uint8Array(length);
  window.crypto.getRandomValues(array);
  return Array.from(array, dec => dec.toString(36)).join('').slice(0, length);
}

// 2. Compute SHA-256 Base64URL challenge
async function generateCodeChallenge(verifier: string): Promise<string> {
  const encoder = new TextEncoder();
  const data = encoder.encode(verifier);
  const digest = await window.crypto.subtle.digest('SHA-256', data);
  return btoa(String.fromCharCode(...new Uint8Array(digest)))
    .replace(/\\+/g, '-')
    .replace(/\\//g, '_')
    .replace(/=+$/, '');
}

// 3. Initiate Authorization Flow
async function loginWithPKCE() {
  const verifier = generateRandomString(64);
  sessionStorage.setItem('pkce_verifier', verifier);

  const challenge = await generateCodeChallenge(verifier);
  const authUrl = new URL('https://api.caas-platform.com/v1/oauth/authorize');
  authUrl.searchParams.set('response_type', 'code');
  authUrl.searchParams.set('client_id', 'client_storefront_99182');
  authUrl.searchParams.set('redirect_uri', 'https://app.mystore.com/callback');
  authUrl.searchParams.set('scope', 'orders:read catalog:read');
  authUrl.searchParams.set('code_challenge', challenge);
  authUrl.searchParams.set('code_challenge_method', 'S256');

  window.location.href = authUrl.toString();
}`}
          />
        </section>

        {/* 4. Token Exchange Endpoint */}
        <section id="token-exchange" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">4. Token Exchange Endpoint (/oauth/token)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Once redirected back with the <code>code</code> query parameter, exchange it for the token pair:
          </p>

          <DocsCodeBlock 
            language="bash"
            tabs={[
              {
                label: "cURL Token Exchange",
                lang: "bash",
                code: `curl -X POST "https://api.caas-platform.com/v1/oauth/token" \\
  -H "Content-Type: application/x-www-form-urlencoded" \\
  -d "grant_type=authorization_code" \\
  -d "client_id=client_storefront_99182" \\
  -d "code=auth_code_7c8d9e0f" \\
  -d "redirect_uri=https://app.mystore.com/callback" \\
  -d "code_verifier=4gH8jK2mN5pQ9rT1vX3zL6yA8c..."`
              },
              {
                label: "200 OK Response",
                lang: "json",
                code: `{
  "access_token": "<YOUR_ACCESS_TOKEN>",
  "token_type": "Bearer",
  "expires_in": 900,
  "refresh_token": "<YOUR_REFRESH_TOKEN>",
  "scope": "orders:read catalog:read",
  "tenant_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d"
}`
              }
            ]}
          />
        </section>

        {/* 5. M2M Client Credentials Grant */}
        <section id="client-credentials" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">5. M2M Client Credentials Grant</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            For backend daemon workflows where no user is present, the platform supports standard OAuth2 Client Credentials (RFC 6749 Section 4.4):
          </p>

          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST "https://api.caas-platform.com/v1/oauth/token" \\
  -H "Content-Type: application/x-www-form-urlencoded" \\
  -d "grant_type=client_credentials" \\
  -d "client_id=client_backend_daemon_01" \\
  -d "client_secret=sec_live_99482..." \\
  -d "scope=analytics:read etl:run"`}
          />
        </section>

        {/* 6. Enterprise SSO */}
        <section id="enterprise-sso" className="mb-14 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">6. Enterprise SSO (SAML 2.0 / OIDC &amp; SCIM)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Enterprise tenants can federate authentication with Okta, Azure AD (Entra ID), PingFederate, or Google Workspace. 
            The gateway validates the SAML Assertion signature using public certificates, maps directory groups to platform roles, 
            and mints an RS256 JWT:
          </p>

          <DocsCodeBlock 
            language="bash"
            filename="SAML Metadata Configuration"
            code={`curl -X POST "https://api.caas-platform.com/v1/tenants/sso-config" \\
  -H "X-API-Key: sk_live_YOUR_API_KEY" \\
  -H "Content-Type: application/json" \\
  -d '{
    "provider": "okta",
    "metadata_url": "https://company.okta.com/app/exk99124/sso/saml/metadata",
    "enforce_sso": true,
    "default_role": "User"
  }'`}
          />

          <p className="leading-7 text-muted-foreground mt-4 mb-2">
            Automated user lifecycle deprovisioning is managed via the SCIM 2.0 endpoint (<code>/api/v1/scim/v2/Users</code>), ensuring 
            revoked employee directory access instantly invalidates CaaS platform sessions.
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
