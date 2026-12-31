import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [{"id": "overview", "title": "1. Overview", "level": 2}, {"id": "merkle-tree", "title": "2. Merkle Tree Anchoring", "level": 2}, {"id": "verification", "title": "3. Cryptographic Verification", "level": 2}]

export default function AuditLogsDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Audit Logs</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Immutable, blockchain-anchored audit trails for maximum compliance.
        </p>

        
        <section id="overview" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Overview</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Every mutating action (POST, PUT, DELETE) within the platform is recorded.
            These audit logs are essential for PCI-DSS Level 1 compliance and incident forensics.
          </p>
        </section>

        <section id="merkle-tree" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Merkle Tree Anchoring</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            To prevent log tampering by rogue admins, audit records are hashed into a Merkle tree periodically.
            The root hash is published to the Ethereum blockchain, mathematically proving the log's integrity.
          </p>
        </section>

        <section id="verification" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Cryptographic Verification</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Compliance officers can use our SDK to verify the audit trail against the public blockchain transaction hash.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`const result = await client.security.verifyAuditTrail({
  txHash: "0xabc"
});`}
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
