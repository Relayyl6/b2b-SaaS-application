"use client"

import { Sidebar } from "@/components/sidebar"
import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { useSidebar } from "@/components/sidebar-provider"
import { Input } from "@/components/ui/input"
import { Badge } from "@/components/ui/badge"
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "@/components/ui/table"
import { Menu, Search, Filter, SlidersHorizontal, Sparkles, Package, TrendingUp, Star } from "lucide-react"
import { cn, formatCurrency } from "@/lib/utils"
import { useState } from "react"

export default function ProductSearchPage() {
  const { toggle, isOpen } = useSidebar()
  const [searchQuery, setSearchQuery] = useState("")
  const [isVectorSearch, setIsVectorSearch] = useState(true)

  const searchResults = [
    { id: "PRD-001", name: "Wireless Noise Cancelling Headphones", supplier: "AudioTech", price: 89.99, stock: 145, score: 0.98, category: "Electronics" },
    { id: "PRD-002", name: "Bluetooth Headphones with Mic", supplier: "SoundPro", price: 59.99, stock: 78, score: 0.92, category: "Electronics" },
    { id: "PRD-003", name: "Premium Over-Ear Headphones", supplier: "StudioGear", price: 149.99, stock: 32, score: 0.87, category: "Audio" },
    { id: "PRD-004", name: "Wireless Earbuds Pro", supplier: "AudioTech", price: 79.99, stock: 23, score: 0.85, category: "Electronics" },
    { id: "PRD-005", name: "Gaming Headset with Mic", supplier: "GameOn", price: 45.50, stock: 56, score: 0.83, category: "Gaming" },
  ]

  return (
    <div className="flex min-h-screen">
      <Sidebar />
      <div className={cn("flex-1 transition-all duration-300", isOpen ? "ml-64" : "ml-16")}>
        <header className="sticky top-0 z-30 border-b bg-background/95 backdrop-blur">
          <div className="flex h-16 items-center justify-between px-6">
            <div className="flex items-center gap-4">
              <Button variant="ghost" size="icon" onClick={toggle}>
                <Menu className="h-5 w-5" />
              </Button>
              <h1 className="text-xl font-semibold">Vector Search</h1>
            </div>
            <div className="flex items-center gap-4">
              <Button variant="outline" className="gap-2">
                <Filter className="h-4 w-4" />
                Filters
              </Button>
              <Button variant="outline" className="gap-2">
                <SlidersHorizontal className="h-4 w-4" />
                Advanced
              </Button>
            </div>
          </div>
        </header>

        <main className="p-6 space-y-6">
          <Card>
            <CardHeader>
              <CardTitle>Semantic Product Search</CardTitle>
              <CardDescription>
                Powered by vector embeddings - find products by natural language descriptions
              </CardDescription>
            </CardHeader>
            <CardContent>
              <div className="flex gap-4">
                <div className="relative flex-1">
                  <Search className="absolute left-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground" />
                  <Input
                    placeholder="Describe what you're looking for... (e.g. 'noise cancelling headphones for travel')"
                    className="pl-9"
                    value={searchQuery}
                    onChange={(e) => setSearchQuery(e.target.value)}
                  />
                </div>
                <Button className="gap-2">
                  <Sparkles className="h-4 w-4" />
                  Semantic Search
                </Button>
                <Button variant="outline" className="gap-2">
                  <Search className="h-4 w-4" />
                  Keyword
                </Button>
              </div>
              <div className="mt-4 flex items-center gap-4 text-sm text-muted-foreground">
                <span className="flex items-center gap-1">
                  <Sparkles className="h-3 w-3" />
                  {isVectorSearch ? "Vector Search Enabled" : "Keyword Search"}
                </span>
                <span>•</span>
                <span>{searchResults.length} results found</span>
                <span>•</span>
                <Badge variant="outline" className="gap-1">
                  <TrendingUp className="h-3 w-3" />
                  Relevance Score
                </Badge>
              </div>
            </CardContent>
          </Card>

          <Card>
            <CardHeader className="flex flex-row items-center justify-between">
              <div>
                <CardTitle>Search Results</CardTitle>
                <CardDescription>
                  Products ranked by semantic relevance
                </CardDescription>
              </div>
              <div className="flex gap-2">
                <Button variant="outline" size="sm">Sort by Relevance</Button>
                <Button variant="outline" size="sm">Sort by Price</Button>
              </div>
            </CardHeader>
            <CardContent>
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>Product</TableHead>
                    <TableHead>Category</TableHead>
                    <TableHead>Supplier</TableHead>
                    <TableHead>Price</TableHead>
                    <TableHead>Stock</TableHead>
                    <TableHead>Relevance</TableHead>
                    <TableHead className="text-right">Actions</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  {searchResults.map((product) => (
                    <TableRow key={product.id}>
                      <TableCell className="font-medium">
                        <div className="flex items-center gap-2">
                          <Package className="h-4 w-4 text-muted-foreground" />
                          {product.name}
                        </div>
                      </TableCell>
                      <TableCell>{product.category}</TableCell>
                      <TableCell>{product.supplier}</TableCell>
                      <TableCell>{formatCurrency(product.price)}</TableCell>
                      <TableCell>
                        <Badge variant={product.stock > 50 ? "success" : product.stock > 0 ? "warning" : "destructive"}>
                          {product.stock}
                        </Badge>
                      </TableCell>
                      <TableCell>
                        <div className="flex items-center gap-2">
                          <div className="flex-1 h-2 rounded-full bg-muted">
                            <div 
                              className="h-2 rounded-full bg-primary" 
                              style={{ width: `${product.score * 100}%` }}
                            />
                          </div>
                          <span className="text-xs font-medium">{(product.score * 100).toFixed(0)}%</span>
                        </div>
                      </TableCell>
                      <TableCell className="text-right">
                        <div className="flex items-center justify-end gap-2">
                          <Button variant="ghost" size="sm">View</Button>
                          <Button variant="outline" size="sm">Add to Cart</Button>
                        </div>
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </CardContent>
          </Card>
        </main>
      </div>
    </div>
  )
}