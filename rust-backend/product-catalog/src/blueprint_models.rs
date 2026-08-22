// Auto-generated foundational structs from blueprints
// These must be integrated into models.rs manually

use serde::{Serialize, Deserialize};

// --- Blueprint API Payload ---
// POST /api/v1/catalog/matrices
//   // Request
//   {
//     "base_product_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     "dimensions": ["Color", "Size", "Material"],
//     "variants": [
//       {
//         "sku": "TSH-BLK-L-COT",
//         "attributes": {"Color": "Black", "Size": "Large", "Material": "Cotton"}
//       }
//     ]
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.createMatrix({
//     baseProductId: "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     dimensions: ["Color", "Size", "Material"],
//     variants: [{ sku: "TSH-BLK-L-COT", attributes: { Color: "Black", Size: "Large", Material: "Cotton" } }]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/reservations
//   // Request
//   {
//     "order_id": "c92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "items": [{"sku_id": "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5", "qty": 500}]
//   }
//   // Response
//   {
//     "id": "d04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created",
//     "expires_at": "2026-08-19T22:25:50Z"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.reserveStock({
//     orderId: "c92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     items: [{ skuId: "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5", qty: 500 }]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/assets
//   // Request
//   {
//     "product_id": "62fb6a0a-43d9-4b68-b7c1-0c5a71a396e4",
//     "asset_type": "3d_model",
//     "file_name": "engine_block.obj"
//   }
//   // Response
//   {
//     "id": "99f0b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created",
//     "upload_url": "https://s3.amazonaws.com/bucket/..."
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.generateAssetUploadUrl({
//     productId: "62fb6a0a-43d9-4b68-b7c1-0c5a71a396e4",
//     assetType: "3d_model"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/ledger-entries
//   // Request
//   {
//     "sku_id": "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "delta": -15,
//     "reason_code": "ORDER_FULFILLMENT"
//   }
//   // Response
//   {
//     "id": "f04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.appendLedgerEntry({
//     skuId: "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     delta: -15,
//     reasonCode: "ORDER_FULFILLMENT"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/bulk-imports
//   // Request
//   {
//     "file_url": "https://s3.amazonaws.com/bucket/catalog.xlsx",
//     "mapping_profile": "vendor_a_format"
//   }
//   // Response
//   {
//     "id": "b2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.startBulkImport({
//     fileUrl: "https://s3.amazonaws.com/bucket/catalog.xlsx",
//     mappingProfile: "vendor_a_format"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/bundles
//   // Request
//   {
//     "bundle_sku_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     "components": [
//       {"component_sku_id": "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5", "qty": 4}
//     ]
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.createBundle({
//     bundleSkuId: "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     components: [{ componentSkuId: "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5", qty: 4 }]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/price-lists
//   // Request
//   {
//     "name": "Enterprise_Tier_1",
//     "currency": "USD",
//     "entries": [{"sku_id": "uuid", "price": 45.50}]
//   }
//   // Response
//   {
//     "id": "c92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.createPriceList({
//     name: "Enterprise_Tier_1",
//     currency: "USD",
//     entries: [{ skuId: "uuid", price: 45.50 }]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/products/lifecycle
//   // Request
//   {
//     "product_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     "action": "publish",
//     "scheduled_for": "2026-09-01T00:00:00Z"
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.scheduleLifecycleEvent({
//     productId: "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     action: "publish",
//     scheduledFor: "2026-09-01T00:00:00Z"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/search
//   // Request
//   {
//     "query": "titanium hex bolt",
//     "filters": {"thread_pitch": 1.25}
//   }
//   // Response
//   {
//     "id": "req-uuid",
//     "status": "created",
//     "hits": [...]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.search({
//     query: "titanium hex bolt",
//     filters: { thread_pitch: 1.25 }
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/aging-reports
//   // Request
//   {
//     "threshold_days": 180,
//     "location_id": "uuid"
//   }
//   // Response
//   {
//     "id": "d04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.generateAgingReport({
//     thresholdDays: 180,
//     locationId: "uuid"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/serials
//   // Request
//   {
//     "sku_id": "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5",
//     "serial_number": "SN-987654321",
//     "status": "in_stock"
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.registerSerialNumber({
//     skuId: "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5",
//     serialNumber: "SN-987654321",
//     status: "in_stock"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/lots
//   // Request
//   {
//     "sku_id": "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "lot_number": "LOT-2026-A",
//     "expiry_date": "2027-01-01T00:00:00Z"
//   }
//   // Response
//   {
//     "id": "f04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.createLot({
//     skuId: "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     lotNumber: "LOT-2026-A",
//     expiryDate: "2027-01-01T00:00:00Z"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/netting
//   // Request
//   {
//     "destination_zip": "10001",
//     "items": [{"sku_id": "uuid", "qty": 10}]
//   }
//   // Response
//   {
//     "id": "c92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.calculateNetting({
//     destinationZip: "10001",
//     items: [{ skuId: "uuid", qty: 10 }]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/reorder-points
//   // Request
//   {
//     "sku_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46"
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.calculateReorderPoint({
//     skuId: "8a3a3036-7c05-4f36-9b59-99a38fbe6c46"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/substitutions
//   // Request
//   {
//     "sku_id": "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5"
//   }
//   // Response
//   {
//     "id": "d04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.getSubstitutions({
//     skuId: "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/barcodes
//   // Request
//   {
//     "sku_id": "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "format": "QR_CODE"
//   }
//   // Response
//   {
//     "id": "f04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.generateBarcode({
//     skuId: "a92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     format: "QR_CODE"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/versions/revert
//   // Request
//   {
//     "product_id": "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     "target_version_id": "uuid"
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.revertVersion({
//     productId: "8a3a3036-7c05-4f36-9b59-99a38fbe6c46",
//     targetVersionId: "uuid"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/schemas
//   // Request
//   {
//     "category_id": "uuid",
//     "schema_definition": {"type": "object", "properties": {"voltage": {"type": "string"}}}
//   }
//   // Response
//   {
//     "id": "c92f15f0-6a12-42db-9a84-0b6151c8b36d",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.createSchema({
//     categoryId: "uuid",
//     schemaDefinition: { type: "object", properties: { voltage: { type: "string" } } }
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/tariffs
//   // Request
//   {
//     "sku_id": "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5",
//     "hs_code": "8471.30.0100",
//     "country_of_origin": "US"
//   }
//   // Response
//   {
//     "id": "d04179cf-7d22-48f5-93df-482a1f1b8a3e",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.catalog.assignTariff({
//     skuId: "f5d0a6c2-48a0-43f3-a7c8-0ef4b2df23d5",
//     hsCode: "8471.30.0100",
//     countryOfOrigin: "US"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/webhooks
//   // Request
//   {
//     "target_url": "https://erp.internal/api/webhook",
//     "events": ["inventory.depleted"]
//   }
//   // Response
//   {
//     "id": "e2f7b8f9-4b62-4215-a7db-452377c8e9d5",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.inventory.registerWebhook({
//     targetUrl: "https://erp.internal/api/webhook",
//     events: ["inventory.depleted"]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/skus
//   // Request
//   {
//     "sku": "B2B-PRO-001",
//     "name": "Industrial Router X1",
//     "brand_id": "8a32d-3321-..."
//   }
//   // Response
//   {
//     "id": "e44d3-0091-...",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.catalog.createSku({ sku: "B2B-PRO-001", name: "Industrial Router X1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/lock
//   // Request
//   {
//     "sku_id": "e44d3-0091-...",
//     "warehouse_id": "w-001",
//     "quantity": 500,
//     "lock_duration_sec": 300
//   }
//   // Response
//   {
//     "lock_id": "lock-992",
//     "status": "acquired"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.inventory.lockStock({ skuId: "e44d3-0091-...", quantity: 500 });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/pricing/evaluate
//   // Request
//   {
//     "account_id": "acc-882",
//     "cart_items": [{"sku_id": "e44d3-...", "qty": 100}]
//   }
//   // Response
//   {
//     "total_discount": 150.00,
//     "final_price": 850.00
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.pricing.evaluateCart({ accountId: "acc-882", items: cart });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/smart-tags
//   // Request
//   {
//     "product_id": "p-1092",
//     "description": "Heavy duty 50mm ball bearing steel"
//   }
//   // Response
//   {
//     "tags": ["industrial", "bearing", "50mm", "heavy-duty"]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const result = await client.catalog.generateTags({ productId: "p-1092" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/categories/tree
//   // Request
//   // (Empty GET)
//   // Response
//   {
//     "id": "root-1",
//     "children": [{"id": "cat-2", "children": []}]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const tree = await client.catalog.getCategoryTree();
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/variants/generate
//   // Request
//   {
//     "base_product_id": "prod-991",
//     "attributes": {"color": ["red", "blue"], "size": ["S", "M", "L"]}
//   }
//   // Response
//   {
//     "generated_count": 6,
//     "status": "success"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.generateVariants({ baseProductId: "prod-991", attributes });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/ingest
//   // Request
//   {
//     "file_url": "s3://bucket/inventory_delta.csv"
//   }
//   // Response
//   {
//     "job_id": "job-8123",
//     "status": "processing"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.inventory.ingestFromUrl({ url: "s3://bucket/inventory_delta.csv" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/inventory/alerts
//   // Response
//   {
//     "alerts": [
//       {"sku": "P-100", "predicted_stockout_days": 4, "confidence": 0.92}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const alerts = await client.inventory.getPredictiveAlerts();
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/validate-bulk
//   // Request
//   {
//     "items": [{"sku": "A1", "qty": 100}, {"sku": "A2", "qty": 500}] // 5000+ items
//   }
//   // Response
//   {
//     "valid": false,
//     "errors": [{"sku": "A2", "error": "Insufficient stock"}]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.validateBulkOrder({ items });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/pricing/pricelists/sync
//   // Request
//   {
//     "base_currency": "USD",
//     "target_currencies": ["EUR", "GBP"],
//     "exchange_rates": {"EUR": 0.92, "GBP": 0.79}
//   }
//   // Response
//   {
//     "synced_lists": 45,
//     "status": "completed"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.pricing.syncPricelists({ base: "USD", targets: ["EUR"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/inventory/snapshots
//   // Request: ?sku_id=123&date=2023-10-01
//   // Response
//   {
//     "sku_id": "123",
//     "stock_level_at_date": 450
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const snapshot = await client.inventory.getSnapshot({ skuId: "123", date: "2023-10-01" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/normalize
//   // Request
//   {
//     "supplier_id": "sup-99",
//     "raw_file_url": "s3://raw/supplier_x.xlsx",
//     "mapping_rules": {"title": "col_A", "price": "col_C"}
//   }
//   // Response
//   {
//     "normalized_rows": 15000,
//     "failed_rows": 12
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.normalizeSupplierData({ supplierId: "sup-99", fileUrl: "..." });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/bundles
//   // Request
//   {
//     "bundle_name": "Pro Welding Kit",
//     "components": [
//       {"sku": "WELDER-1", "required": true},
//       {"sku": "MASK-2", "required": false}
//     ]
//   }
//   // Response
//   {
//     "bundle_id": "bndl-88",
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.createBundle({ name: "Pro Welding Kit", components });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/backorders/allocate
//   // Request
//   {
//     "order_id": "ord-112",
//     "sku": "A1",
//     "requested_qty": 100,
//     "available_qty": 40
//   }
//   // Response
//   {
//     "fulfilled": 40,
//     "backordered": 60
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.inventory.allocateBackorder({ orderId: "ord-112", sku: "A1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/syndicate
//   // Request
//   {
//     "parent_sku_id": "p-123",
//     "target_tenant_ids": ["t-2", "t-3"]
//   }
//   // Response
//   {
//     "status": "syndicated_to_2_tenants"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.syndicateProduct({ skuId: "p-123", targetTenants: ["t-2"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/seo/optimize
//   // Request
//   {
//     "sku_id": "PRO-99",
//     "keywords": ["industrial", "pump"]
//   }
//   // Response
//   {
//     "meta_title": "Industrial Pump PRO-99 | Heavy Duty",
//     "meta_description": "Buy the heavy duty industrial pump..."
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const seo = await client.catalog.optimizeSeo({ skuId: "PRO-99" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/pricing/tiers/:sku
//   // Response
//   {
//     "tiers": [
//       {"min_qty": 1, "price": 10.00},
//       {"min_qty": 10, "price": 8.00}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const tiers = await client.pricing.getVolumeTiers({ skuId: "PRO-99" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/allocate
//   // Request
//   {
//     "cart_id": "cart-123",
//     "sku": "A1",
//     "qty": 5
//   }
//   // Response
//   {
//     "status": "reserved",
//     "expires_in_sec": 900
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.inventory.reserveStock({ cartId: "cart-123", sku: "A1", qty: 5 });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/route
//   // Request
//   {
//     "destination_zip": "90210",
//     "items": [{"sku": "A1", "qty": 10}]
//   }
//   // Response
//   {
//     "routes": [
//       {"warehouse": "LAX-1", "items": [{"sku": "A1", "qty": 10}]}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const routes = await client.inventory.calculateRouting({ destinationZip: "90210", items });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/lifecycle/transition
//   // Request
//   {
//     "sku_id": "PRO-1",
//     "action": "approve_technical_specs"
//   }
//   // Response
//   {
//     "new_state": "ready_for_pricing",
//     "status": "success"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.transitionLifecycle({ skuId: "PRO-1", action: "approve" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/translate
//   // Request
//   {
//     "sku_id": "P-99",
//     "target_languages": ["es", "fr"]
//   }
//   // Response
//   {
//     "status": "queued",
//     "job_id": "job-11"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.requestTranslation({ skuId: "P-99", languages: ["es"] });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/relationships/:sku
//   // Response
//   {
//     "required_accessories": ["BRACKET-1"],
//     "up_sells": ["MOTOR-PRO"]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const relations = await client.catalog.getRelatedProducts({ skuId: "MOTOR-1" });
// --- End Payload ---

// --- Blueprint API Payload ---
// WebSocket: wss://api.platform.com/v1/inventory/sync
//   // Event Payload
//   {
//     "type": "stock_update",
//     "warehouse_id": "WH-1",
//     "sku": "A1",
//     "new_qty": 45
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   client.inventory.subscribeToSync((event) => { console.log(event.newQty); });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/templates/validate
//   // Request
//   {
//     "category_id": "cat-motors",
//     "attributes": {"weight_kg": "5", "voltage": 220}
//   }
//   // Response
//   {
//     "valid": true
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const isValid = await client.catalog.validateSpecs({ categoryId: "cat", attributes });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/versions/publish
//   // Request
//   {
//     "version_id": "v-2024-q1",
//     "activate_at": "2024-01-01T00:00:00Z"
//   }
//   // Response
//   {
//     "status": "scheduled"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const res = await client.catalog.publishVersion({ versionId: "v-2024-q1", activateAt: date });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/bulk-import
//   // Request
//   {
//     "file_url": "s3://bucket/catalog_update_1M.csv",
//     "format": "csv",
//     "strategy": "upsert"
//   }
//   // Response
//   {
//     "job_id": "9b1deb4d-3b7d-4bad-9bdd-2b0d7b3dcb6d",
//     "status": "processing"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const job = await client.catalog.bulkImport({
//     fileUrl: "s3://bucket/catalog.csv",
//     format: "csv"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/allocate
//   // Request
//   {
//     "items": [{"sku": "BOLT-10MM", "qty": 500}],
//     "destination_zip": "90210"
//   }
//   // Response
//   {
//     "allocations": [
//       {"sku": "BOLT-10MM", "warehouse_id": "wh-west-1", "qty_allocated": 500}
//     ],
//     "status": "fully_allocated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const allocation = await client.inventory.allocate({
//     items: [{sku: "BOLT-10MM", qty: 500}],
//     destinationZip: "90210"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/pricing/resolve
//   // Request
//   {
//     "customer_id": "c-123",
//     "items": [{"sku": "PIPE-20FT", "qty": 50}]
//   }
//   // Response
//   {
//     "prices": [
//       {
//         "sku": "PIPE-20FT",
//         "unit_price": "14.50",
//         "applied_rule": "contract_tier_2_volume_discount"
//       }
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const prices = await client.pricing.resolve({
//     customerId: "c-123",
//     items: [{sku: "PIPE-20FT", qty: 50}]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/categories/fasteners/products?buyer_id=b-456
//   // Request
//   // (Query parameters used)
//   // Response
//   {
//     "products": [{"sku": "SCREW-8", "score": 0.98}, {"sku": "NAIL-10", "score": 0.85}],
//     "sort_rationale": "ml_buyer_propensity"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const products = await client.catalog.getCategoryProducts({
//     categoryId: "fasteners",
//     buyerId: "b-456",
//     autoSort: true
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/bundles/rack-kit-01/availability
//   // Request
//   // Response
//   {
//     "bundle_sku": "rack-kit-01",
//     "available_qty": 42,
//     "limiting_component": "SCREW-M6"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const availability = await client.catalog.getBundleAvailability("rack-kit-01");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/reserve
//   // Request
//   {
//     "cart_id": "cart-888",
//     "items": [{"sku": "GPU-A100", "qty": 2}],
//     "ttl_seconds": 900
//   }
//   // Response
//   {
//     "reservation_id": "res-999",
//     "expires_at": "2024-10-12T10:15:00Z",
//     "status": "locked"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const reservation = await client.inventory.reserve({
//     cartId: "cart-888",
//     items: [{sku: "GPU-A100", qty: 2}],
//     ttlSeconds: 900
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/punchout/setup
//   // Request
//   {
//     "buyer_org_id": "org-777",
//     "allowed_category_ids": ["cat-safety-gear"]
//   }
//   // Response
//   {
//     "punchout_url": "https://b2b.platform.com/punchout?token=jwt_xyz",
//     "status": "configured"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const setup = await client.catalog.configurePunchout({
//     buyerOrgId: "org-777",
//     allowedCategoryIds: ["cat-safety-gear"]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/pricing/suggestions?sku=WIDGET-X
//   // Request
//   // Response
//   {
//     "sku": "WIDGET-X",
//     "current_price": "100.00",
//     "suggested_price": "105.50",
//     "confidence_score": 0.89,
//     "rationale": "Cost of goods sold increased by 4%; competitor average is 108.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const suggestion = await client.pricing.getSuggestions("WIDGET-X");
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/catalog/products/TRANS-500
//   // Request
//   {
//     "attributes": {
//       "voltage_rating": "500V",
//       "pin_count": 12,
//       "rohs_compliant": true
//     }
//   }
//   // Response
//   {
//     "sku": "TRANS-500",
//     "status": "updated"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const updated = await client.catalog.updateProduct("TRANS-500", {
//     attributes: { voltage_rating: "500V" }
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/compliance/classify
//   // Request
//   {
//     "sku": "CHEM-01",
//     "description": "Industrial grade sulfuric acid 98%"
//   }
//   // Response
//   {
//     "hts_code": "2807.00.00",
//     "country_of_origin": "US",
//     "export_restricted": true
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const compliance = await client.catalog.classifyProduct({
//     sku: "CHEM-01",
//     description: "Industrial grade sulfuric acid 98%"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/products/SHIRT-01/variants
//   // Request
//   {
//     "options": {
//       "size": ["S", "M", "L", "XL", "XXL"],
//       "color": ["Red", "Blue", "Green"]
//     }
//   }
//   // Response
//   {
//     "variants_generated": 15,
//     "status": "created"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const generation = await client.catalog.generateVariants("SHIRT-01", {
//     size: ["S", "M", "L"],
//     color: ["Red"]
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/inventory/availability/WIDGET-01
//   // Request
//   // Response
//   {
//     "sku": "WIDGET-01",
//     "on_hand": 0,
//     "backorder_pool": {
//       "available": 500,
//       "expected_date": "2024-11-01"
//     }
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const availability = await client.inventory.getAvailability("WIDGET-01");
//   if (availability.backorderPool.available > 0) { ... }
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/inventory/forecast?sku=STEEL-BEAM
//   // Request
//   // Response
//   {
//     "sku": "STEEL-BEAM",
//     "projected_stockout_date": "2024-12-15",
//     "recommended_reorder_qty": 1500,
//     "draft_po_id": "po-1234"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const forecast = await client.inventory.getForecast("STEEL-BEAM");
// --- End Payload ---

// --- Blueprint API Payload ---
// WS /api/v1/inventory/ws/stream
//   // Client Subscribes
//   {"action": "subscribe", "skus": ["CPU-INTEL-i9"]}
//   // Server Pushes
//   {"sku": "CPU-INTEL-i9", "qty": 42}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   client.inventory.subscribe("CPU-INTEL-i9", (update) => {
//     console.log(`New Qty: ${update.qty}`);
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/uom/convert
//   // Request
//   {
//     "sku": "WIRE-COPPER",
//     "qty": 5,
//     "from_uom": "SPOOL",
//     "to_uom": "INCH"
//   }
//   // Response
//   {
//     "converted_qty": "60000",
//     "base_unit": "INCH"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const conv = await client.catalog.convertUom("WIRE-COPPER", 5, "SPOOL", "INCH");
// --- End Payload ---

// --- Blueprint API Payload ---
// PUT /api/v1/catalog/products/GLOBAL-01/override
//   // Request
//   {
//     "override_fields": {
//       "title": "Local Store Specialized Title"
//     }
//   }
//   // Response
//   {
//     "sku": "GLOBAL-01",
//     "status": "overridden"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const overridden = await client.catalog.overrideProduct("GLOBAL-01", {
//     title: "Local Store Specialized Title"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/images/upload
//   // Request (Multipart Form)
//   // Response
//   {
//     "original_url": "s3://.../img.png",
//     "variants": {
//       "thumb": "s3://.../img_thumb.webp",
//       "large": "s3://.../img_large.webp"
//     }
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const upload = await client.catalog.uploadImage("SKU-1", fileBuffer);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/lots/receive
//   // Request
//   {
//     "sku": "VACCINE-01",
//     "lot_number": "LOT-882",
//     "qty": 500,
//     "expiration_date": "2025-01-01"
//   }
//   // Response
//   {"status": "received", "lot_id": "lot-uuid"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const received = await client.inventory.receiveLot("VACCINE-01", "LOT-882", 500, "2025-01-01");
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/search/suggest?q=long+bendy+pipe
//   // Request
//   // Response
//   {
//     "suggestions": [
//       {"sku": "FLEX-TUBE-90", "name": "90-Degree Flexible Tubing", "score": 0.92}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const results = await client.catalog.vectorSearch("long bendy pipe");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/pricing/schedule-adjustment
//   // Request
//   {
//     "target_category_id": "steel-materials",
//     "modifier_type": "percentage",
//     "modifier_value": "5.0",
//     "execution_time": "2025-01-01T00:00:00Z"
//   }
//   // Response
//   {"job_id": "job-777", "status": "scheduled"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const job = await client.pricing.scheduleAdjustment({
//     categoryId: "steel-materials",
//     percentIncrease: 5.0,
//     executeAt: "2025-01-01T00:00:00Z"
//   });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/dropship/sync
//   // Request (from 3PL)
//   {
//     "supplier_id": "sup-99",
//     "sku": "CHAIR-01",
//     "supplier_qty": 450
//   }
//   // Response
//   {"status": "virtual_inventory_updated"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const sync = await client.inventory.updateSupplierStock("sup-99", "CHAIR-01", 450);
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/catalog/products/PUMP-X/relationships?type=requires
//   // Request
//   // Response
//   {
//     "sku": "PUMP-X",
//     "related": [
//       {"sku": "ORING-Y", "relationship": "requires"}
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const requires = await client.catalog.getRelationships("PUMP-X", "requires");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/rules/moq/evaluate
//   // Request
//   {
//     "sku": "BOLT-M8",
//     "customer_tier": "VIP"
//   }
//   // Response
//   {
//     "sku": "BOLT-M8",
//     "required_moq": 500,
//     "rationale": "VIP Tier Override"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const moq = await client.catalog.evaluateMoq("BOLT-M8", "VIP");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/catalog/visibility/rules
//   // Request
//   {
//     "customer_group_id": "group-competitor",
//     "action": "hide",
//     "brand": "BRAND-A"
//   }
//   // Response
//   {"status": "visibility_rule_applied"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const rule = await client.catalog.setVisibilityRule("group-competitor", "hide", "BRAND-A");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/inventory/serial/dispatch
//   // Request
//   {
//     "order_id": "ord-123",
//     "sku": "SERVER-RACK-X1",
//     "serial_number": "SN-987654321"
//   }
//   // Response
//   {
//     "status": "dispatched",
//     "warranty_end": "2029-10-12"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK example
//   const dispatch = await client.inventory.dispatchSerialNumber("ord-123", "SERVER-RACK-X1", "SN-987654321");
// --- End Payload ---

