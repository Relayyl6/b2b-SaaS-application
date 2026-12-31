# Enterprise Analytics & Central Event Store Microservice (`analytics`)

A high-performance, multi-tenant **Rust / Actix-Web 4** microservice serving as the **Central Event Store, Real-Time Analytics Engine, AI/ML Intelligence Hub, and B2B Commerce/CRM/Catalog Workflow Plane** for the Commerce-as-a-Service (CaaS) platform.

---

## Overview

The `analytics` service bridges real-time event streaming (**Redis Streams** and **RabbitMQ**) with durable time-series and vector storage (**PostgreSQL 16 + TimescaleDB + pgvector**). It continuously ingests domain events emitted across all 10 platform microservices, deduplicates and persists them into the tenant-isolated Central Event Store (`analytics.events`), refreshes continuous aggregates and ML embeddings, and exposes hardened, RBAC-protected REST APIs across 11 enterprise domains.

In addition, every analytics-originated mutation (RFQ lifecycle transitions, autonomous purchase orders, support ticket routing, wallet credits, data ingestion, security audit events, and inventory depletion alerts) is atomically dual-synced through the **Transactional Outbox** (`outbox` table) back to **Redis Streams** (`tenant:{tenant_id}:stream:{domain}`, `stream:{domain}`, and `stream:central_events`) so downstream microservices (`order-service`, `notifications`, `inventory-management`, `payments`, `supplier-management`, `product-catalog`) can react in real time or replay historical events later.

---

## Core Capabilities & Features

- **Multi-Stream & Firehose Event Ingestion:** Simultaneously consumes domain events from Redis Streams consumer groups (`redis_consumer`) and the RabbitMQ topic firehose (`RabbitConsumer`), enforcing strict non-nil `tenant_id` attribution, envelope-vs-payload verification, atomic deduplication (`(tenant_id, source_event_id)`), and dead-letter routing on malformed or cross-tenant poisoned payloads.
- **Central Event Store & Replay API:** Persists every validated platform and analytics event into the TimescaleDB hypertable `analytics.events` with `source_service`, `correlation_id`, and `source_event_id` metadata, exposed via `/api/v1/events/store` for authorized cross-service queries and replay.
- **Defense-in-Depth Multi-Tenant Isolation:**
  - Verified asymmetric JWKS JWTs (`RS256` / `ES256` / `EdDSA`) and HMAC-SHA256 API keys (`api_key:hmac:{digest}`) via `TenantAuthMiddleware` (client-supplied `X-Tenant-Id` and `X-Tenant-Tier` headers are ignored).
  - Parameterized transaction-local PostgreSQL Row-Level Security (`SELECT set_config('app.current_tenant_id', $1, true)`) with `ENABLE ROW LEVEL SECURITY` and `FORCE ROW LEVEL SECURITY` across all multi-tenant tables in `public` and `analytics`.
  - Least-privilege runtime PostgreSQL role (`analytics_app`, `NOSUPERUSER NOBYPASSRLS`) and Enterprise dedicated pool routing via `DynamicPoolRouter`.
  - Bounded, strictly tenant-namespaced in-memory caching (`CacheService::get_scoped` / `set_scoped`).
- **AI & Machine Learning Engines:**
  - **pgvector Semantic Search** (`ai_semantic_search`, `catalog_semantic_search`) with 384-dim embeddings and cosine similarity (`<=>`).
  - **Dynamic & Volume Pricing Engines** (`get_dynamic_price`, `ai_get_dynamic_price`) with margin guardrails and elasticity scoring.
  - **Time-Series Demand & Inventory Forecasting** (`ai_get_demand_forecast`, `ai_get_inventory_forecast`, plus background `run_forecaster` depletion alerts).
  - **Fraud Detection, Customer Churn Risk & Lead Scoring** (`ai_evaluate_fraud_risk`, `ai_get_churn_risk`, `crm_predict_churn`, `score_lead`, `crm_score_lead`, `crm_calculate_lead_score`, plus nightly advisory-locked rescoring worker).
  - **Computer Vision & NLP Triage** (`ai_score_image_quality`, `catalog_auto_tag_image`, per-tenant isolated `SupportTriageService` sentiment & classification models).
  - **Hybrid Recommendation Engine** (`RecommendationService`: normalized collaborative + content-based + popularity + trending ensemble).
- **Enterprise B2B Domains:**
  - **Commerce & RFQ State Machine** (`/api/v1/commerce/*`): atomic `FOR UPDATE` RFQ transitions, separation-of-duties approval checks, quotes, orders, blanket orders, credit terms, tax rules, double-entry ledger, and checkout sagas.
  - **CRM & Account Intelligence** (`/api/v1/crm/*`): hierarchical accounts, net terms, prepaid wallets (with positive-amount validation and security audit logging), contract alerts, CSAT analysis, ABM campaigns, and abandoned cart recovery.
  - **Catalog Intelligence** (`/api/v1/catalog/*`): 3D CAD/STEP assets (with SSRF URL validation), NeRF neural renders, affinity cross-sell recommendations, personalized buyer indices, and declarative partitioning policies.
  - **Growth & Promotions** (`/api/v1/growth/*`): campaigns, loyalty tiers, geo-validated promotions, subscriptions, referrals, affiliates, and commission rules.
  - **Data Engineering & Analytics** (`/api/v1/data/*`, `/api/v1/analytics/*`): ETL pipelines, event schema registry, bounded batch ingestion (`<= 500` events/tx), OLAP cubes, dashboards, reports, RFM/LTV cohorts, anomaly detection, and data lineage.
  - **Security, Compliance & Infrastructure** (`/api/v1/security/*`, `/api/v1/infrastructure/*`, `/api/v1/webhooks/*`): append-only `security_audit_logs`, ephemeral CSPRNG vault tokens (SHA-256 hashed with TTL bounds), retention policies, SSRF-validated outbound webhooks, and constant-time HMAC-SHA256 inbound webhook verification with ±5m replay protection.
- **Distributed Operations & Resilience:**
  - PostgreSQL advisory locks (`pg_try_advisory_xact_lock`) across all background cron sweepers (`rfq_expiry`, `order_review`, `campaign_deactivation`), inventory forecaster, and nightly lead scoring worker to guarantee single-leader execution across horizontal replicas.
  - Graceful shutdown handling for both `SIGINT` and Unix `SIGTERM` via `CancellationToken`.
  - Per-connection PostgreSQL `statement_timeout = '15s'`, atomic Lua Redis rate limiting, 1 MiB JSON/payload size limits, OpenTelemetry tracing, structured JSON logging, and Prometheus metrics.

---

## Supported Streams & Central Event Store

### Outbound Stream Routing (`platform::streams::stream_for_event`)

Every event published through `platform::streams::StreamPublisher` or `outbox` is atomically fanned out to three destinations:
1. `tenant:{tenant_id}:{domain_stream}` (tenant-isolated Redis Stream)
2. `{domain_stream}` (domain consumer group stream)
3. `stream:central_events` (unified platform-wide central events stream, `MAXLEN ~ 500,000`)

| Event Prefix | Domain Redis Stream | Primary Producers | Primary Consumers |
|---|---|---|---|
| `order.*` | `stream:orders` | `order-service`, `logistics`, `analytics` | `analytics`, `inventory-management`, `notifications`, `payments` |
| `payment.*`, `chargeback.*` | `stream:payments` | `payments` | `analytics`, `order-service`, `notifications` |
| `product.*`, `catalog.*` | `stream:products` | `product-catalog`, `api-gateway` | `analytics`, `inventory-management` |
| `inventory.*` | `stream:inventory` | `inventory-management`, `analytics` | `analytics`, `inventory-management`, `notifications`, `supplier-management` |
| `logistics.*` | `stream:logistics` | `logistics` | `analytics`, `notifications` |
| `user.*` | `stream:users` | `user-management` | `analytics`, `notifications` |
| `supplier.*`, `tenant.*` | `stream:suppliers` | `supplier-management`, `tenant-management`, `notifications` | `analytics`, `payments` |
| `rfq.*`, `quote.*`, `commerce.*` | `stream:commerce` | `analytics` | `order-service`, `notifications`, `supplier-management`, `analytics` |
| `support.*`, `ticket.*` | `stream:support` | `analytics` | `notifications`, `analytics` |
| `ai.*` | `stream:ai` | `analytics` | `order-service`, `inventory-management`, `product-catalog`, `notifications` |
| `crm.*` | `stream:crm` | `analytics` | `payments`, `notifications`, `analytics` |
| `growth.*` | `stream:growth` | `analytics` | `notifications`, `analytics` |
| `analytics.*`, `data.*` | `stream:analytics` | `analytics` | `analytics` |
| `security.*`, `gdpr.*` | `stream:security` | `analytics`, `user-management`, `tenant-management` | `analytics`, `notifications` |
| `webhook.*` | `stream:webhooks` | `analytics`, `notifications` | `notifications`, `analytics` |
| `notification.*` | `stream:notifications` | `notifications` | `analytics` |

> **Shared Cross-Service Reference:** See [`../shared/README.md`](../shared/README.md), [`../shared/events_catalog.json`](../shared/events_catalog.json), [`../shared/service_contracts.md`](../shared/service_contracts.md), and the Rust compile-time crate module `platform::contracts::*` for all shared event constants, payload structs, service ports, and DTOs.

---

## Prerequisites

- **Rust 1.83+** and Cargo (workspace edition 2021)
- **PostgreSQL 16** with **TimescaleDB 2.16+** and **pgvector** (`timescale/timescaledb-ha:pg16.4-ts2.16.1`)
- **Redis 7+** with Streams & Lua scripting enabled
- **RabbitMQ 3.13+** (AMQP 0-9-1 topic exchange `analytics_events_topic`)
- **JWKS public key set** (`jwks.json` or `JWKS_JSON` containing asymmetric `RS256`/`ES256`/`EdDSA` public keys)
- Optional: **FastAPI ML/CV sidecar** (`ML_SERVICE_URL` / `CV_SERVICE_URL`) for neural embeddings and vision scoring

---

## Installation & Build

1. Clone the repository and enter the Rust workspace:
   ```bash
   git clone <repository-url>
   cd b2b-SaaS-application/rust-backend
   ```
2. Start local infrastructure (TimescaleDB + pgvector, Redis, RabbitMQ):
   ```bash
   docker compose up -d timescaledb redis rabbitmq
   ```
3. Build the `analytics` service:
   ```bash
   # Development check/build (on Windows, set RUST_MIN_STACK=16777216)
   cargo build -p analytics

   # Production release build
   cargo build --release -p analytics
   ```

---

## Configuration

Create a `.env` file in `rust-backend/` or export the following environment variables.

### Required Environment Variables

```env
# PostgreSQL 16 + TimescaleDB + pgvector connection string
# Production runtime MUST connect as the least-privilege `analytics_app` role (NOBYPASSRLS).
# Run migrations as the schema owner (`analytics_user`) via CI/init job.
DATABASE_URL=postgres://analytics_app:analytics_app_change_me_in_prod@localhost:5434/commerce_analytics

# Redis connection URL (Streams, rate limiting, API key HMAC lookup, token revocation, MFA/IP policy)
REDIS_URL=redis://localhost:6379

# RabbitMQ AMQP connection URL (required in ENVIRONMENT=production; also accepts AMQP_ADDR)
AMQP_URL=amqp://guest:guest@localhost:5672/%2f

# Asymmetric JWKS verification (provide either JWKS_PATH or inline JWKS_JSON)
JWKS_PATH=./jwks.json
# JWKS_JSON={"keys":[...]}

# HMAC secret used for hashing API keys before Redis lookup (`api_key:hmac:{digest}`)
API_KEY_HMAC_SECRET=replace-with-strong-32-byte-secret
```

### Optional Environment Variables

```env
# Deployment mode (`production` enforces fail-closed config checks and disables auto-migrations)
ENVIRONMENT=development

# HTTP bind port (default: 3007)
SERVICE_PORT=3007

# Actix HTTP worker threads (default: 4, bounds: 1..=64)
HTTP_WORKERS=4

# Logging filter (default: info)
RUST_LOG=info,analytics=debug

# Run SQLx migrations on startup (default: true in dev, false in production)
RUN_MIGRATIONS=true

# Expose /swagger-ui and /api-docs/openapi.json (default: false; keep false in production)
ENABLE_SWAGGER=false

# Expose /metrics without auth (default: false; set true only inside private Prometheus VPC)
ALLOW_PUBLIC_METRICS=false

# Trust X-Forwarded-For for rate limiting / IP whitelist (default: false; set true behind trusted reverse proxy)
TRUST_PROXY_HEADERS=false

# Optional JWT issuer/audience verification
JWT_ISSUER=caas-auth
JWT_AUDIENCE=caas-api

# Enterprise tier per-minute rate limit ceiling (default: 10000)
ENTERPRISE_RATE_LIMIT_PER_MIN=10000

# Downstream internal service URLs
ML_SERVICE_URL=http://127.0.0.1:8000
CV_SERVICE_URL=http://127.0.0.1:8001
ML_MODEL_ENDPOINT=http://127.0.0.1:8000
NOTIFICATIONS_SERVICE_URL=http://127.0.0.1:3009

# OpenTelemetry OTLP gRPC collector endpoint
OTEL_EXPORTER_OTLP_ENDPOINT=http://otel-collector:4317
```

---

## Usage

### Running Locally

```bash
# Development mode
cargo run -p analytics

# Production release binary
ENVIRONMENT=production RUN_MIGRATIONS=false ./target/release/analytics

# Dump synced OpenAPI specification to ../sdk/openapi.json
DUMP_OPENAPI=1 cargo run -p analytics
```

### Expected Startup Output

```text
Starting Analytics Service (Hardened) port=3007
Initializing core services...
Running database migrations (RUN_MIGRATIONS=true)...
Database and Redis initialized
Starting background workers...
Transactional outbox worker started (syncing to domain streams + stream:central_events)
RabbitConsumer starting...
RedisConsumer starting...
All background workers spawned
Analytics Service is ready port=3007
```

---

## Data Flow & Event Structure

### End-to-End Event Lifecycle

1. **Ingress (External Services → Analytics):**
   - Other microservices publish tenant-attributed events via `platform::contracts::events::enqueue_central_event` or RabbitMQ `analytics_events_topic`.
   - `RedisConsumer` and `RabbitConsumer` validate that `tenant_id` is present, non-nil, and matches between transport headers/envelope and JSON payload. Invalid or conflicting messages are rejected to the Dead-Letter Queue (`dlq` / `stream:dlq`).
2. **Atomic Persistence & Deduplication:**
   - `events_pipeline::process_event` opens a single PostgreSQL transaction, applies `SELECT set_config('app.current_tenant_id', $1, true)`, inserts `(tenant_id, source_event_id)` into `analytics_event_dedup` (`ON CONFLICT DO NOTHING`), writes the immutable event row into `analytics.events`, and applies tenant-guarded projection upserts (`WHERE <table>.tenant_id = EXCLUDED.tenant_id`) and monotonic `updated_at` checks.
3. **Egress (Analytics → Central Event Store & Other Services):**
   - Analytics domain handlers, sweepers, and audit hooks invoke `db::sync_central_event` / `platform::contracts::events::enqueue_central_event` inside their RLS transaction.
   - `platform::streams::start_outbox_worker` polls `outbox WHERE published = false FOR UPDATE SKIP LOCKED`, publishes atomically to `tenant:{tid}:stream:{domain}`, `stream:{domain}`, and `stream:central_events`, and marks rows `published = true, published_at = NOW()`.
4. **Cross-Service Query & Replay:**
   - Authorized services query `GET /api/v1/events/store` or `GET /api/v1/events/store/{id}` with `analytics:read` scope, strictly isolated to the caller's verified `tenant_id`.

### Canonical Central Event Schema (`platform::contracts::events::CentralEvent`)

```json
{
  "event_id": "7f3f9a10-2c45-4c8f-8e7d-1234567890ab",
  "tenant_id": "11111111-2222-3333-4444-555555555555",
  "event_type": "rfq.approved",
  "source_service": "analytics",
  "schema_version": 1,
  "correlation_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
  "occurred_at": "2026-12-29T09:00:00Z",
  "data": {
    "rfq_id": "99999999-8888-7777-6666-555555555555",
    "rfq_number": "RFQ-2026-0042",
    "status": "approved"
  }
}
```

---

## API Surface Summary

| Prefix | Domain | Key Capabilities |
|---|---|---|
| `/api/v1/events/store` | Central Event Store | Query historical tenant events, fetch by ID, publish & dual-sync |
| `/api/v1/ai/*` | AI & ML | Pricing rules, dynamic pricing, demand/inventory forecasts, fraud/churn risk, vector search, digital twin, procurement bots, support triage, `/ml/*` operative ML engines |
| `/api/v1/analytics/*` | Analytics & BI | Dashboards, OLAP cubes, transformations, materialized views, ad-hoc queries, reports, RFM/LTV cohorts, anomaly detection, benchmarks, feature store |
| `/api/v1/commerce/*` | B2B Commerce | RFQs, quotes, orders, replenishments, inventory, financial transactions, checkout sagas, dynamic tax rules, ledger, blanket orders, credit terms |
| `/api/v1/crm/*` | CRM & Accounts | Leads, accounts & hierarchies, net terms, prepaid wallets, contract alerts, CRM sync, CSAT, churn, ABM campaigns, cart recovery, `/intelligence/*` scoring engines |
| `/api/v1/catalog/*` | Product Catalog AI | 3D CAD assets, NeRF renders, auto-tagging, tag rules, semantic search, cross-sells, personalized buyer indices, partitioning policies, `/intelligence/*` engines |
| `/api/v1/growth/*` | Growth & Marketing | Campaigns, loyalty tiers, geo-validated promotions, subscriptions, forms, surveys, referrals, event tickets, affiliates, commissions |
| `/api/v1/data/*` | Data Engineering | ETL pipelines, schema registry, segments, Parquet/Flight exports, bounded event ingestion, lineage rules, cleanse/archive jobs, tokenization, federated queries |
| `/api/v1/security/*` | Security & Compliance | Retention policies, masking jobs, KMS column configs, CSPRNG vault tokens, identity/CDP resolution, data residency policies |
| `/api/v1/infrastructure/*` | Infrastructure & SRE | Compute functions (env vars redacted), warehouses, shards, resource quotas, outbox/CDC/edge/replication sync, IoT telemetry, DB tuning rules |
| `/api/v1/webhooks/*` | Webhooks | HMAC-SHA256 verified inbound webhooks (`/support-triage`, `/abandonment`, `/triage`, `/sendgrid-events`), SSRF-safe subscription CRUD, `/test`, `/redeliver` |
| `/recommendations/*` | Recommendations | Hybrid personalized feed, trending products, pgvector similar products (`analytics:read`) |
| `/reports/*` | Reporting | Scheduled report definitions and on-demand RLS-scoped report generation |
| `/healthz`, `/readyz`, `/health`, `/metrics` | Operations | Fast liveness probe, non-panicking DB+Redis readiness probe, Prometheus metrics |

---

## Error Handling & Resilience

- **Sanitized Error Responses:** `platform::errors::AppError::Database` logs full SQLx error details internally via `tracing::error!` and returns a generic HTTP `500 Internal server error` externally so schema names, constraints, and SQL are never leaked.
- **Fail-Closed Auth & Policy Checks:** If Redis is unreachable during API key lookup, JWT revocation verification, IP whitelisting, MFA validation, or rate limiting, requests fail closed with HTTP `503 Service Unavailable`.
- **PostgreSQL `SAVEPOINT` Protection:** Optional side-effects (outbox writes, audit logs, central event syncs) inside transactions are wrapped in `SAVEPOINT` / `ROLLBACK TO SAVEPOINT` so auxiliary failures never abort outer business transactions (`25P02`).
- **Consumer Retry & Backpressure:** `RabbitConsumer` applies exponential backoff before retry republishing and routes unrecoverable or tenant-mismatched payloads to the DLQ. `RedisConsumer` propagates database/projection errors so failed messages remain unacknowledged (`XACK` is skipped) and bounds concurrent product embedding tasks with a `Semaphore::new(8)`.

---

## Monitoring, Probes & Alerting

- **Probes:**
  - `GET /healthz` — Kubernetes liveness probe (always fast `200 OK` while the event loop is responsive).
  - `GET /readyz` / `GET /health` — Deep readiness probe verifying `SELECT 1` on PostgreSQL and `PING` on Redis without panicking on outages (returns `503` if PostgreSQL is unhealthy).
- **Metrics & Alerts:**
  - Prometheus scrapes `analytics:3007/metrics` (configured in [`../infra/observability/prometheus.yml`](../infra/observability/prometheus.yml)).
  - SLO alert rules (`AnalyticsServiceDown`, `AnalyticsHigh5xxRate`, `AnalyticsHighP99Latency`, `AnalyticsAuthDenialSpike`) are defined in [`../infra/observability/alerts.yaml`](../infra/observability/alerts.yaml).
- **Tracing & Audit Logs:**
  - OpenTelemetry tracing and structured logs initialized via `platform::observability::init_observability("analytics")` with `RequestId` correlation headers.
  - Sensitive security/financial mutations write immutable rows to `security_audit_logs` (with `UPDATE`/`DELETE`/`TRUNCATE` revoked from `analytics_app`).

---

## Development Guide

### Adding a New Event Type to the Central Event Store

1. Add the event type constant and optional typed payload struct in `platform/src/contracts/events.rs`.
2. Ensure its prefix maps to the appropriate Redis Stream in `platform/src/streams.rs::stream_for_event`.
3. Register the constant in `analytics/src/worker/redis_consumer.rs::EVENTS` and document it in `rust-backend/shared/events_catalog.json`.
4. Emit it atomically inside an RLS transaction using `platform::contracts::events::enqueue_central_event(&mut tx, &event)` (from any microservice) or `analytics::db::sync_central_event(&mut tx, tenant_id, event_type, data)` (from `analytics`).

### Adding a New Route or Handler

1. Place handler logic in the appropriate domain module under `analytics/src/handlers/` (never in `handlers/mod.rs`).
2. Always derive `tenant_id` strictly from verified `TenantContext` (`web::ReqData<TenantContext>`) and run queries inside `crate::db::begin_rls_tx` or `crate::db::begin_tenant_tx` with explicit `AND tenant_id = $N` predicates on every table and `JOIN`.
3. Register literal path routes **before** wildcard `/{id}` routes in `analytics/src/routes/<domain>.rs` and attach an explicit `RequirePermission::new("<domain>:<read|write|admin>")` middleware matching `platform::tenant::VALID_PERMISSION_SCOPES`.
4. Add unit/contract regression tests under `analytics/src/tests/` and run:
   ```bash
   # On Windows, increase compiler stack for large route trees
   RUST_MIN_STACK=16777216 cargo test -j 1 -p platform -p analytics --lib
   ```

---

## Key Dependencies

- `actix-web 4` & `tokio` — Async HTTP server and worker runtime
- `sqlx 0.7` (Postgres, UUID, Chrono, JSON, Migrations) — Parameterized async PostgreSQL / TimescaleDB / pgvector queries
- `platform` — Shared workspace crate (`TenantAuthMiddleware`, `RequirePermission`, `RateLimiter`, `DynamicPoolRouter`, `StreamPublisher`, `net::validate_external_https_url`, `contracts::*`, `observability`, `metrics`)
- `redis 0.25` & `deadpool-redis` — Redis Streams, atomic Lua rate limiting, clickstream & API key cache
- `lapin 3.7` — RabbitMQ AMQP publisher/consumer with publisher confirms and DLQ support
- `tokio-cron-scheduler` & `tokio-util` — Advisory-locked cron sweepers and `CancellationToken` graceful shutdown
- `hmac`, `sha2`, `hex`, `subtle`, `rand` — Constant-time webhook HMAC verification and CSPRNG secret/token generation
- `utoipa` & `utoipa-swagger-ui` — OpenAPI 3.0 spec generation (gated by `ENABLE_SWAGGER=true`)
- `rust_decimal` — Exact decimal precision for pricing and financial calculations
