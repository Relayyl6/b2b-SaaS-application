import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"
import { ShieldCheck, Key, Lock, FileCheck, Globe, Database } from "lucide-react"

const tocItems = [
  { id: "overview", title: "Overview", level: 2 },
  { id: "encryption-architecture", title: "KMS Envelope Encryption Diagram", level: 2 },
  { id: "envelope-encryption", title: "KMS Envelope Column Encryption", level: 2 },
  { id: "vault-tokenization", title: "Zero-Trust Ephemeral Vault Tokenization", level: 2 },
  { id: "pii-masking", title: "Automated PII Anonymization & Masking", level: 2 },
  { id: "compliance-retention", title: "Statutory Retention Schedules", level: 2 },
  { id: "identity-graph", title: "Cross-Device Identity Resolution Graph", level: 2 },
  { id: "data-residency", title: "Sovereign Jurisdictional Data Residency", level: 2 },
]

export default function SecurityApiDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-6 sm:py-8 md:py-10 px-4 sm:px-6 md:px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        
        {/* Title & Badge */}
        <div className="mb-8">
          <div className="flex items-center gap-2 mb-3">
            <span className="px-2.5 py-1 rounded-full text-xs font-mono font-medium bg-emerald-500/10 text-emerald-400 border border-emerald-500/20 flex items-center gap-1.5">
              <ShieldCheck className="h-3 w-3" />
              <span>Zero-Trust Security &amp; Compliance</span>
            </span>
          </div>
          <h1 className="text-3xl sm:text-4xl md:text-5xl font-extrabold tracking-tight mb-4 text-foreground">
            Security &amp; Compliance API
          </h1>
          <p className="text-base sm:text-lg text-muted-foreground leading-relaxed">
            Post-Quantum KMS envelope column encryption, ephemeral zero-trust vault tokenization, 
            automated GDPR/CCPA PII masking, cross-device identity resolution, and jurisdictional sovereign data residency.
          </p>
        </div>

        {/* Overview */}
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            Overview
          </h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Security and compliance policies are first-class primitives in the CaaS platform. 
            Cryptographic key linkages, data retention schedules, zero-trust tokens, and territorial data boundaries 
            can be provisioned, queried, dynamically reconfigured, and revoked in real time with tenant Row-Level Security (RLS).
          </p>

          <div className="grid grid-cols-1 sm:grid-cols-3 gap-3 my-6">
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-emerald-400 font-bold text-lg mb-1">AES-256-GCM</div>
              <div className="text-xs text-muted-foreground">KMS-anchored envelope encryption with per-tenant data encryption keys</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-purple-400 font-bold text-lg mb-1">TTL Vault</div>
              <div className="text-xs text-muted-foreground">Ephemeral single-use tokenization for high-risk tax and bank identifiers</div>
            </div>
            <div className="p-4 rounded-xl border border-zinc-800 bg-[#101317]">
              <div className="text-blue-400 font-bold text-lg mb-1">Strict Sovereignty</div>
              <div className="text-xs text-muted-foreground">Enforces EU/GDPR geographical boundaries preventing inter-region egress</div>
            </div>
          </div>
        </section>

        {/* Expo-Style Architecture Diagram (Matching Expo Screenshot 6) */}
        <section id="encryption-architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-bold tracking-tight border-b border-border pb-2 mb-4">
            KMS Envelope Encryption Diagram
          </h2>
          <p className="leading-7 text-muted-foreground mb-6 text-sm">
            Visual flow of zero-trust envelope column encryption and key isolation:
          </p>

          {/* Handcrafted Visual Box Architecture Diagram matching Expo Docs Screenshot 6 */}
          <div className="rounded-2xl border border-zinc-800 bg-[#0d0f12] p-5 sm:p-6 mb-6 overflow-x-auto shadow-2xl">
            <div className="min-w-[560px]">
              
              <div className="grid grid-cols-3 gap-4 mb-4">
                {/* Box 1: Client Application */}
                <div className="rounded-xl border border-zinc-700 bg-zinc-900/90 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-zinc-200 mb-1 flex items-center justify-center gap-1.5">
                    <Key className="h-3.5 w-3.5 text-blue-400" />
                    <span>Client Application</span>
                  </div>
                  <div className="text-[11px] text-zinc-400 font-mono">
                    Plaintext Sensitive Data<br />
                    <code>bank_iban: DE289...</code>
                  </div>
                </div>

                {/* Box 2: CaaS Security Gateway */}
                <div className="rounded-xl border border-emerald-500/50 bg-emerald-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-emerald-400 mb-1 flex items-center justify-center gap-1.5">
                    <Lock className="h-3.5 w-3.5 text-emerald-400" />
                    <span>CaaS Crypto Gateway</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Envelope Encryption Engine<br />
                    AES-256-GCM + Kyber KEM
                  </div>
                </div>

                {/* Box 3: Cloud Hardware KMS */}
                <div className="rounded-xl border border-purple-500/50 bg-purple-950/20 p-4 text-center">
                  <div className="font-bold text-xs font-mono text-purple-400 mb-1 flex items-center justify-center gap-1.5">
                    <ShieldCheck className="h-3.5 w-3.5 text-purple-400" />
                    <span>Hardware HSM / KMS</span>
                  </div>
                  <div className="text-[11px] text-zinc-300 font-mono">
                    Master Key (KEK)<br />
                    Generates 256-bit DEK
                  </div>
                </div>
              </div>

              {/* Data Flow Arrows */}
              <div className="bg-zinc-900/40 rounded-xl p-3 border border-zinc-800 text-[11px] font-mono space-y-2">
                <div className="flex items-center justify-between text-zinc-400">
                  <span>1. Client &rarr; Gateway:</span>
                  <span className="text-zinc-300">Transmit payload over TLS 1.3 with Bearer token</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>2. Gateway &harr; Cloud KMS:</span>
                  <span className="text-purple-300">Request GenerateDataKey(MasterKeyId) &rarr; Returns Plaintext DEK + Encrypted DEK</span>
                </div>
                <div className="flex items-center justify-between text-zinc-400">
                  <span>3. Gateway &rarr; PostgreSQL:</span>
                  <span className="text-emerald-300">Encrypt column with DEK &rarr; Store ciphertext + Encrypted DEK + nonce in DB</span>
                </div>
              </div>

            </div>
            <div className="mt-4 pt-3 border-t border-zinc-800/80 text-[11px] text-zinc-500">
              * The plaintext Data Encryption Key (DEK) is zeroized in memory immediately following encryption, guaranteeing zero cold-storage leakage.
            </div>
          </div>
        </section>

        {/* 1. KMS Envelope Column Encryption */}
        <section id="envelope-encryption" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-emerald-500/10 text-emerald-400 font-mono text-xs font-bold border border-emerald-500/30">
              1
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              KMS Envelope Column Encryption
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Protect sensitive columns (IBANs, tax IDs, credit lines) with AES-256-GCM envelope encryption anchored in hardware security modules:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `import { Fabric } from 'fabric-io';

const fabric = new Fabric({ apiKey: process.env.CAAS_API_KEY });

// Configure Column-Level Envelope Encryption
const config = await fabric.security.configureColumnEncryption({
  table_name: 'suppliers',
  column_name: 'bank_account_iban',
  kms_key_id: 'arn:aws:kms:eu-central-1:123456789012:key/bc41a9-prod-hsm',
  algorithm: 'AES_256_GCM'
});

console.log('Encryption Policy Attached:', config.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/encryption/columns \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "table_name": "suppliers",
    "column_name": "bank_account_iban",
    "kms_key_id": "arn:aws:kms:eu-central-1:123456789012:key/bc41a9-prod-hsm",
    "algorithm": "AES_256_GCM"
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "enc_iban_01j9824",
  "table_name": "suppliers",
  "column_name": "bank_account_iban",
  "algorithm": "AES_256_GCM",
  "key_rotation_interval_days": 90,
  "status": "ACTIVE_ENCRYPTING",
  "created_at": "2026-11-25T14:40:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 2. Zero-Trust Vault Tokenization */}
        <section id="vault-tokenization" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-purple-500/10 text-purple-400 font-mono text-xs font-bold border border-purple-500/30">
              2
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Zero-Trust Ephemeral Vault Tokenization
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Tokenize high-risk customer secrets and tax identifiers into single-use or TTL-bound opaque tokens:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Generate Ephemeral Vault Token with 1 Hour TTL
const token = await fabric.security.tokenizeVault({
  token_type: 'tax_id',
  secret_payload: 'DE289102941',
  ttl_seconds: 3600
});

console.log('Opaque Vault Token:', token.token_id); // 'tok_vlt_99182a'`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/vault/tokenize \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "token_type": "tax_id",
    "secret_payload": "DE289102941",
    "ttl_seconds": 3600
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "token_id": "tok_vlt_99182a",
  "token_type": "tax_id",
  "ttl_seconds": 3600,
  "fingerprint_sha256": "<SHA256_FINGERPRINT_HEX>",
  "expires_at": "2026-11-25T15:40:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 3. PII Masking */}
        <section id="pii-masking" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-blue-500/10 text-blue-400 font-mono text-xs font-bold border border-blue-500/30">
              3
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Automated PII Anonymization &amp; Masking
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Execute batch GDPR "Right to be Forgotten" and CCPA data obfuscation pipelines across operational and warehouse stores:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Trigger GDPR Right-to-be-Forgotten Masking Job
const job = await fabric.security.createMaskingJob({
  subject_id: 'usr_9918204',
  masking_strategy: 'K_ANONYMITY_SALTED_HASH',
  target_entities: ['orders', 'billing_addresses', 'support_tickets']
});

console.log('Masking Pipeline Job ID:', job.job_id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/compliance/mask/jobs \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "subject_id": "usr_9918204",
    "masking_strategy": "K_ANONYMITY_SALTED_HASH",
    "target_entities": ["orders", "billing_addresses", "support_tickets"]
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "job_id": "job_mask_881924",
  "subject_id": "usr_9918204",
  "status": "PROCESSING",
  "affected_tables": ["orders", "billing_addresses", "support_tickets"],
  "estimated_completion_ms": 450,
  "created_at": "2026-11-25T14:45:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 4. Statutory Retention Schedules */}
        <section id="compliance-retention" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-amber-500/10 text-amber-400 font-mono text-xs font-bold border border-amber-500/30">
              4
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Statutory Retention Schedules
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Define immutability windows and automatic deletion TTLs for financial ledgers, invoices, and audit trails:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Provision Statutory Retention Schedule (7 Years)
const policy = await fabric.security.createRetentionPolicy({
  policy_name: 'Invoices 7-Year Statutory Archive',
  entity_type: 'invoices',
  retention_days: 2555
});

console.log('Policy ID:', policy.id);`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/compliance/retention \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "policy_name": "Invoices 7-Year Statutory Archive",
    "entity_type": "invoices",
    "retention_days": 2555
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "pol_inv_7yr_01",
  "policy_name": "Invoices 7-Year Statutory Archive",
  "entity_type": "invoices",
  "retention_days": 2555,
  "immutable": true,
  "created_at": "2026-11-25T14:48:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 5. Cross-Device Identity Resolution Graph */}
        <section id="identity-graph" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-sky-500/10 text-sky-400 font-mono text-xs font-bold border border-sky-500/30">
              5
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Cross-Device Identity Resolution Graph
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Link anonymous browser sessions, customer IDs, and corporate purchasing accounts into a unified deterministic identity graph.
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Unify Identity Graph Node
const profile = await fabric.security.unifyIdentityProfile({
  canonical_user_id: 'usr_alpha_99',
  linked_identifiers: ['anon_sess_4981', 'buyer@acmecorp.com'],
  trust_score: 0.98
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/identity/profiles \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "canonical_user_id": "usr_alpha_99",
    "linked_identifiers": ["anon_sess_4981", "buyer@acmecorp.com"],
    "trust_score": 0.98
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "profile_id": "idg_usr_alpha_99",
  "canonical_user_id": "usr_alpha_99",
  "linked_identifiers_count": 2,
  "trust_score": 0.98,
  "updated_at": "2026-11-25T14:50:00Z"
}`
              }
            ]}
          />
        </section>

        {/* 6. Sovereign Jurisdictional Data Residency */}
        <section id="data-residency" className="mb-14 scroll-mt-24">
          <div className="flex items-center gap-2 mb-2">
            <span className="flex items-center justify-center h-6 w-6 rounded-full bg-rose-500/10 text-rose-400 font-mono text-xs font-bold border border-rose-500/30">
              6
            </span>
            <h2 className="text-2xl font-bold tracking-tight text-foreground">
              Sovereign Jurisdictional Data Residency
            </h2>
          </div>
          <p className="leading-7 text-muted-foreground mb-4">
            Enforce strict geographical routing so that European or localized tenant rows never leave designated cloud regions:
          </p>

          <DocsCodeBlock
            tabs={[
              {
                label: "TypeScript SDK",
                lang: "typescript",
                code: `// Enforce German Sovereign Data Residency
const policy = await fabric.security.createResidencyPolicy({
  jurisdiction: 'EU_GERMANY',
  allowed_regions: ['eu-central-1'],
  enforce_strict_isolation: true
});`
              },
              {
                label: "cURL Request",
                lang: "bash",
                code: `curl -X POST https://api.caas-platform.com/v1/security/residency/policies \\
  -H "Authorization: Bearer sk_live_..." \\
  -H "x-tenant-id: 9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d" \\
  -H "Content-Type: application/json" \\
  -d '{
    "jurisdiction": "EU_GERMANY",
    "allowed_regions": ["eu-central-1"],
    "enforce_strict_isolation": true
  }'`
              },
              {
                label: "201 Created Response",
                lang: "json",
                code: `{
  "id": "pol_res_de_01",
  "jurisdiction": "EU_GERMANY",
  "allowed_regions": ["eu-central-1"],
  "enforce_strict_isolation": true,
  "active_enforcement": true,
  "created_at": "2026-11-25T14:52:00Z"
}`
              }
            ]}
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
