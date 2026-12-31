# CaaS Platform — Agent Design Brief & Technical Instructions

This document is the **Master AI Design Brief and Technical Operating Manual** for the B2B Commerce-as-a-Service (CaaS) Platform. It is meant to guide AI assistants, autonomous agents, and human developers in maintaining, scaling, and extending this robust 800+ feature architecture.

---

## 1. The Platform Vision

This is a **Commerce-as-a-Service (CaaS)** platform — the infrastructure primitive that B2B companies build their products on top of. It is modeled after industry-leading APIs like Stripe, Supabase, and Cloudflare. It is an API-first, multi-tenant platform handling every layer of the commerce stack.

### The Five Core Moats
1. **API-First Configurability:** Scoped, rotatable keys with live/test environments for every tenant.
2. **Critical Request Analysis:** Every HTTP request is analyzed (latency, tenant, scope, size) and logged to TimescaleDB.
3. **Extreme Data Extensibility:** Every entity carries a `metadata: JSONB` field for custom tenant data.
4. **Real-Time Event Streaming:** Tenants subscribe to domain events (`order.created`, `payment.failed`, etc.) via webhooks with HMAC-SHA256 verification.
5. **Hybrid Multi-Tenancy:** 
   - **Free/Growth:** Shared PostgreSQL pool with Row-Level Security (RLS).
   - **Enterprise:** Dedicated database pools for zero data commingling.

---

## 2. Technology Backbone

The platform strictly enforces the following stack. **Do not deviate from these technologies:**

- **Backend / API:** Rust, Actix-Web 4, Tokio (Async)
- **Database:** PostgreSQL 16 (SQLx), pgvector for AI, TimescaleDB for Analytics
- **Cache & Rate Limiting:** Redis Cluster (deadpool-redis)
- **Message Bus / Event Streaming:** Redis Streams (Pub/Sub & Consumer Groups), RabbitMQ (Analytics Firehose)
- **Security / Auth:** JWT (jsonwebtoken), Argon2 Hashing, API Keys (HMAC hashed storage)
- **ML / AI Integration:** FastAPI Sidecar, `sentence-transformers`, ONNX Runtime, HuggingFace Pipelines

---

## 3. Microservice Architecture (The 10 Core Services)

The backend is composed of highly decoupled, event-driven microservices. All inter-service communication happens via **Redis Streams** (domain events), **RabbitMQ** (analytics firehose), or the **Transactional Outbox Pattern** to guarantee message delivery.

| Service | Port | DB | Responsibility |
|---|---|---|---|
| **api-gateway** | `8080` | None | Nginx/Rust proxy, JWT/API Key resolution, rate limiting, request routing. |
| **tenant-management** | `3002` | `commerce_control` | SaaS provisioning, API key generation (`sk_live_...`), tier enforcement. |
| **user-management** | `3004` | `users_db` | Auth, Argon2 hashing, RBAC (Admin, TenantAdmin, User). |
| **supplier-management**| `3011` | `suppliers_db` | Vendor onboarding, KYC verification, Stripe Linkage. |
| **product-catalog** | `3003` | `products_db` | Product CRUD, SKU Variants, Cloudinary asset uploads. |
| **order-service** | `3005` | `orders_db` | Distributed Saga orchestration, optimistic concurrency versioning. |
| **inventory-management**| `3006` | `inventory_db` | Real-time stock reservation, low-stock alerts, TTL expirations. |
| **payments** | `3010` | `payments_db` | Stripe intent state machine, idempotent ledger processing. |
| **logistics** | `3008` | `logistics_db` | Shipment routing, tracking code generation. |
| **notifications** | `3009` | `notifications_db` | Durable outbox delivery, Webhook fan-out (HMAC), DLQ retries. |
| **analytics** | `3007` | TimescaleDB | Dynamic hypertable SQL aggregations, vector AI search syncing. |

---

## 4. Multi-Tenant Row-Level Security (RLS) Rules

All shared database queries **must** go through the `TenantContext` middleware.
Never query multi-tenant tables directly without applying RLS context.

**How RLS is applied in code:**
```rust
sqlx::query("SET LOCAL app.current_tenant_id = $1")
    .bind(tenant_id)
    .execute(&mut tx)
    .await?;
```
Every table (e.g., `orders`, `products`) must have this policy:
```sql
CREATE POLICY tenant_isolation_policy ON table_name
    USING (tenant_id = current_setting('app.current_tenant_id')::uuid);
```

---

## 5. Domain Architectures (800+ Features)

When implementing or extending features, refer to the 14 core domain blueprints located in `rust-backend/docs/architecture/`. The platform scope spans the following massive domains:

1. **Security & Compliance:** [security_and_compliance.md](rust-backend/docs/architecture/security_and_compliance.md) - Post-Quantum Crypto, SPIFFE/SPIRE Zero Trust, KMS Envelope Encryption, Immutable Merkle-Tree Audit Logs, GDPR Sagas.
2. **Infrastructure & SRE:** [infrastructure_and_sre.md](rust-backend/docs/architecture/infrastructure_and_sre.md) - eBPF Load Balancing, Chaos Engineering, Multi-Region Active-Active failovers, GitOps.
3. **AI & Automation:** [ai_and_automation.md](rust-backend/docs/architecture/ai_and_automation.md) - pgvector Semantic Search, Dynamic ONNX Pricing, AI Support Triage (RAG), Autonomous Procurement Agents, Vision Defect Detection.
4. **FinTech & Billing:** [fintech_and_billing.md](rust-backend/docs/architecture/fintech_and_billing.md) - Immutable Double-Entry Ledgers, High-Frequency Metered Billing, Multi-Party Revenue Splits, Tax Engines.
5. **Data Engineering:** [data_engineering.md](rust-backend/docs/architecture/data_engineering.md) - Zero-ETL Postgres-to-ClickHouse via Debezium CDC, Embedded Polars Engines.
6. **Logistics:** [logistics_and_supply_chain.md](rust-backend/docs/architecture/logistics_and_supply_chain.md) - Real-Time WMS Sync, RFID Goods Receipt, 3PL Integrations, LTL/FTL Load Optimization.
7. **Catalog & Inventory:** [catalog_and_inventory.md](rust-backend/docs/architecture/catalog_and_inventory.md) - Multi-Dimensional Variant Matrices, Event-Sourced Ledgers, Lot & Batch Tracking.
8. **Tenant & Identity:** [tenant_management.md](rust-backend/docs/architecture/tenant_management.md) - Hierarchical Orgs, Custom ABAC/RBAC, SCIM 2.0 Auto-Provisioning.
9. **Growth & CRM:** [growth_and_crm.md](rust-backend/docs/architecture/growth_and_crm.md) - ABM Contact Enrichment, Drip Campaigns, Multi-Touch Attribution.
10. **B2B Commerce Workflows:** [b2b_commerce_workflows.md](rust-backend/docs/architecture/b2b_commerce_workflows.md) - RFQ Cycles, Multi-Tier PO Approvals, Blanket Orders.
11. **Developer Experience:** [developer_experience.md](rust-backend/docs/architecture/developer_experience.md) - Auto-Generated OpenAPI SDKs, Metered Endpoint Latency Analytics.
12. **Marketplace:** [marketplace_and_multivendor.md](rust-backend/docs/architecture/marketplace_and_multivendor.md) - Escrow Hold/Release, Vendor KYB, Cross-Seller Cart Consolidation.
13. **Observability:** [observability_and_ops.md](rust-backend/docs/architecture/observability_and_ops.md) - OpenTelemetry Tracing, SLO Error Budgets.
14. **Notifications:** [notifications_and_communications.md](rust-backend/docs/architecture/notifications_and_communications.md) - Multi-Channel Routing, HMAC Webhooks, WebSocket Centers.

Additional References:
- **Root README:** [README.md](README.md)
- **Backend README:** [rust-backend/README.md](rust-backend/README.md)
- **Master Blueprint:** [rust-backend/docs/architecture/master_blueprint.md](rust-backend/docs/architecture/master_blueprint.md)