import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [{"id": "byok", "title": "1. KMS Envelope Encryption", "level": 2}, {"id": "phi", "title": "2. PHI Column Encryption", "level": 2}, {"id": "pqc", "title": "3. Post-Quantum Cryptography", "level": 2}]

export default function EncryptionDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Encryption & BYOK</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Advanced cryptographic protections including Envelope Encryption and PQC.
        </p>

        
        <section id="byok" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. AWS KMS Envelope Encryption (BYOK)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            To satisfy GDPR and SOC 2 requirements, we allow enterprises to control their own master keys (Bring Your Own Key).
            Data keys are generated per tenant and encrypted by the customer's AWS KMS ARN.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/security/kms-key \\
  -d '{"arn": "arn:aws:kms:region:account:key/uuid", "rotation_days": 90}'`}
          />
        </section>

        <section id="phi" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. HIPAA PHI Column Encryption</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Protected Health Information (PHI) is encrypted at the application level before being sent to PostgreSQL.
            Even if a database snapshot is exposed, the underlying fields remain AES-GCM encrypted.
          </p>
        </section>

        <section id="pqc" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Post-Quantum Cryptography (PQC)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Future-proof your sensitive data against "Store Now, Decrypt Later" attacks.
            You can enforce Hybrid TLS (X25519 + Kyber768) on all ingress traffic to your tenant's API routes.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/security/pqc-config \\
  -d '{"force_pqc": true}'`}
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
