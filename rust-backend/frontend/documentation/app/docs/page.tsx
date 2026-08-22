import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Book, Code, Terminal, Box, Play, FileText, ChevronRight, Zap } from "lucide-react"
import Link from "next/link"

export default function DocsPage() {
  return (
    <div className="flex-1 min-h-screen bg-background">
      <div className="max-w-5xl mx-auto py-12 px-8">
        
        {/* Header Section */}
        <div className="mb-12 space-y-4">
          <h1 className="text-4xl font-extrabold tracking-tight lg:text-5xl">
            Platform Documentation
          </h1>
          <p className="text-xl text-muted-foreground">
            Everything you need to integrate, scale, and manage your B2B operations on the CaaS Platform.
          </p>
        </div>

        {/* Quick Links Section */}
        <div className="grid gap-6 md:grid-cols-2 lg:grid-cols-3 mb-16">
          <Card className="hover:border-primary/50 transition-colors cursor-pointer">
            <CardHeader className="pb-3">
              <Box className="h-8 w-8 text-primary mb-2" />
              <CardTitle>Getting Started</CardTitle>
              <CardDescription>Set up your tenant workspace and explore the unified dashboard.</CardDescription>
            </CardHeader>
          </Card>
          <Card className="hover:border-primary/50 transition-colors cursor-pointer">
            <CardHeader className="pb-3">
              <Code className="h-8 w-8 text-blue-500 mb-2" />
              <CardTitle>REST APIs</CardTitle>
              <CardDescription>Integrate directly with our high-throughput Rust microservices.</CardDescription>
            </CardHeader>
          </Card>
          <Card className="hover:border-primary/50 transition-colors cursor-pointer">
            <CardHeader className="pb-3">
              <Zap className="h-8 w-8 text-amber-500 mb-2" />
              <CardTitle>Webhooks</CardTitle>
              <CardDescription>Listen to real-time events via our Redis Pub/Sub stream bridge.</CardDescription>
            </CardHeader>
          </Card>
        </div>

        {/* Main Content Area */}
        <div className="grid grid-cols-1 md:grid-cols-3 gap-12">
          
          {/* Content Column */}
          <div className="md:col-span-2 space-y-12">
            
            <section className="space-y-4">
              <h2 className="text-2xl font-semibold tracking-tight border-b pb-2">Architecture Overview</h2>
              <p className="leading-7 text-muted-foreground">
                The platform is built on an event-driven microservices architecture powered by Rust, Actix-Web, and Postgres. 
                Whether you are a Dropshipper looking to synchronize inventory or a Supplier pushing catalog updates, 
                our APIs are designed to handle planet-scale throughput.
              </p>
              
              <div className="bg-muted/50 rounded-lg p-4 font-mono text-sm border mt-4">
                <div className="flex items-center text-muted-foreground mb-2">
                  <Terminal className="w-4 h-4 mr-2" />
                  <span>Example Request (cURL)</span>
                </div>
                <code className="text-foreground">
                  curl -X GET https://api.caas-platform.com/v1/products \ <br/>
                  &nbsp;&nbsp;-H "Authorization: Bearer sk_live_..." \ <br/>
                  &nbsp;&nbsp;-H "x-tenant-id: drop_123"
                </code>
              </div>
            </section>

            <section className="space-y-4">
              <h2 className="text-2xl font-semibold tracking-tight border-b pb-2">Core Services</h2>
              <div className="grid gap-4">
                <Link href="#" className="group flex items-center justify-between p-4 rounded-lg border bg-card hover:bg-accent/50 transition-all">
                  <div>
                    <h3 className="font-medium group-hover:text-primary transition-colors">Product Catalog API</h3>
                    <p className="text-sm text-muted-foreground">Semantic search, vector embeddings, and variant management.</p>
                  </div>
                  <ChevronRight className="text-muted-foreground group-hover:text-primary transition-colors" />
                </Link>
                <Link href="#" className="group flex items-center justify-between p-4 rounded-lg border bg-card hover:bg-accent/50 transition-all">
                  <div>
                    <h3 className="font-medium group-hover:text-primary transition-colors">Order & Fulfillment API</h3>
                    <p className="text-sm text-muted-foreground">Distributed sagas, inventory reservation, and planet-scale CRDTs.</p>
                  </div>
                  <ChevronRight className="text-muted-foreground group-hover:text-primary transition-colors" />
                </Link>
                <Link href="#" className="group flex items-center justify-between p-4 rounded-lg border bg-card hover:bg-accent/50 transition-all">
                  <div>
                    <h3 className="font-medium group-hover:text-primary transition-colors">Tenant Management API</h3>
                    <p className="text-sm text-muted-foreground">API Keys, audit logs, and third-party integrations.</p>
                  </div>
                  <ChevronRight className="text-muted-foreground group-hover:text-primary transition-colors" />
                </Link>
              </div>
            </section>
          </div>

          {/* Right Sidebar */}
          <div className="space-y-8">
            <div>
              <h3 className="font-semibold mb-4">Popular Guides</h3>
              <ul className="space-y-3">
                <li><Link href="#" className="text-sm text-muted-foreground hover:text-foreground transition-colors flex items-center"><FileText className="w-4 h-4 mr-2" /> Syncing Shopify Inventory</Link></li>
                <li><Link href="#" className="text-sm text-muted-foreground hover:text-foreground transition-colors flex items-center"><FileText className="w-4 h-4 mr-2" /> Handling Webhook Retries</Link></li>
                <li><Link href="#" className="text-sm text-muted-foreground hover:text-foreground transition-colors flex items-center"><FileText className="w-4 h-4 mr-2" /> Implementing Vector Search</Link></li>
              </ul>
            </div>
            
            <Card className="bg-primary/5 border-primary/20">
              <CardHeader>
                <CardTitle className="text-lg flex items-center"><Play className="w-5 h-5 mr-2 text-primary" /> Interactive Playground</CardTitle>
                <CardDescription>Test your API Keys directly in the browser.</CardDescription>
              </CardHeader>
              <CardContent>
                <Button className="w-full">Open Playground</Button>
              </CardContent>
            </Card>
          </div>

        </div>
      </div>
    </div>
  )
}
