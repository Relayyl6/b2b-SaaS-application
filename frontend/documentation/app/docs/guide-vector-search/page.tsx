import { DocsCodeBlock } from "@/components/docs-code-block"
import { TableOfContents } from "@/components/table-of-contents"

const tocItems = [
  { id: "architecture", title: "1. Architecture", level: 2 },
  { id: "generating-embeddings", title: "2. Generating Embeddings", level: 2 },
  { id: "semantic-search", title: "3. Semantic Search", level: 2 }
]

export default function GuidePage() {
  return (
    <div className="flex xl:gap-12 w-full max-w-7xl mx-auto py-10 px-8">
      <div className="flex-1 min-w-0 max-w-3xl">
        <h1 className="text-4xl font-extrabold tracking-tight mb-4">Implementing Vector Search</h1>
        <p className="text-lg text-muted-foreground mb-10">
          Leverage pgvector and ONNX Runtime for real-time semantic search capabilities across your product catalog.
        </p>

        <section id="architecture" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">1. Architecture</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            The platform natively embeds Qdrant and pgvector to handle high-dimensional vector similarity search. When a product is updated, a Tokio background worker generates embeddings via ONNX (all-MiniLM-L6-v2) and upserts them into Postgres `pgvector`.
          </p>
        </section>

        <section id="generating-embeddings" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">2. Generating Embeddings</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Embeddings are generated automatically when a product is created.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`await client.catalog.createProduct({
  name: 'Industrial Valve 3000',
  description: 'Heavy duty steel valve for high pressure environments.',
  generate_embeddings: true
});`}
          />
        </section>

        <section id="semantic-search" className="mb-12 scroll-mt-24">
          <h2 className="text-2xl font-semibold tracking-tight border-b pb-2 mb-6">3. Semantic Search</h2>
          <p className="leading-7 text-muted-foreground mb-4">
            Use natural language queries to search your catalog using cosine distance similarity.
          </p>
          <DocsCodeBlock 
            language="typescript"
            code={`const results = await client.catalog.search({
  query: 'high pressure steel valve',
  semantic_weight: 0.8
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
