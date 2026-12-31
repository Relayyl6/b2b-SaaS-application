import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [{"id": "ip-allowlist", "title": "1. IP Allowlists", "level": 2}, {"id": "ml-detection", "title": "2. ML Anomaly Detection", "level": 2}, {"id": "rasp", "title": "3. RASP (Runtime Protection)", "level": 2}]

export default function IpAllowlistDocs() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">IP Allowlist & ML Anomaly Detection</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Restrict access by IP address and deploy real-time ML to block threats.
        </p>

        
        <section id="ip-allowlist" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. IP Allowlists</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Lock down your API keys and administrative panels so they can only be accessed from known corporate IP ranges.
            This prevents unauthorized access even if credentials are compromised.
          </p>
        </section>

        <section id="ml-detection" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. ML Anomaly Detection</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Using ONNX Runtime natively in Rust, our platform continuously analyzes API access patterns.
            It can instantly detect and block credential stuffing, slow-loris attacks, and data exfiltration patterns.
          </p>
          <DocsCodeBlock 
            language="bash"
            code={`curl -X POST https://api.caas-platform.com/v1/security/anomaly-model \\
  -d '{"model_version": "v2.1", "sensitivity": 0.85}'`}
          />
        </section>

        <section id="rasp" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Runtime Application Self-Protection (RASP)</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            We deploy eBPF-based tracing on our worker nodes. This detects anomalous system calls (like unauthorized shell spawning) in real-time, preventing zero-day remote code execution (RCE) exploits.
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
