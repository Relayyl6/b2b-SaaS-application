# Shared Cross-Service Directory (`rust-backend/shared/`)

This directory is the canonical reference catalog for **all cross-service contracts, central event store schemas, Redis Stream routing, and shared DTOs** across the CaaS platform.

## Compile-Time Rust Contracts (`platform::contracts`)

Every Rust microservice (`analytics`, `api-gateway`, `order-service`, `inventory-management`, `logistics`, `notifications`, `payments`, `product-catalog`, `supplier-management`, `tenant-management`, `user-management`) already depends on the workspace `platform` crate. Import shared types directly from:

- **`platform::contracts::events`** — `CentralEvent`, `event_types::*`, `CENTRAL_EVENTS_STREAM` (`"stream:central_events"`), `CentralEventQuery`, `CentralEventStorePage`, typed payloads (`InventoryDepletionWarningPayload`, `OrderReviewRequestedPayload`, `RfqLifecyclePayload`, `SupportTicketRoutedPayload`, `ProcurementPoGeneratedPayload`), and `enqueue_central_event(&mut tx, &event)`.
- **`platform::contracts::analytics_dto`** — Read DTOs returned by `analytics` endpoints (`DynamicPriceQuoteDto`, `LeadScoreSummaryDto`, `RfqSummaryDto`, `CreditTermsSummaryDto`, `WalletBalanceDto`, `RecommendationItemDto`, `CustomerSegmentDto`).
- **`platform::contracts::service_ports`** — Canonical internal ports (`ANALYTICS_PORT = 3007`, `NOTIFICATIONS_PORT = 3009`, etc.) and `resolve_service_url(env_var, default_port)`.
- **`platform::tenant`** — `TenantContext`, `PricingTier`, `hmac_api_key`, `VALID_PERMISSION_SCOPES`, `role_to_permissions`, `has_permission`.
- **`platform::net`** — `validate_external_https_url` (SSRF protection shared across all outbound webhook/ETL/asset services).

## Central Event Store Sync Architecture

Every domain event across the platform follows a guaranteed **dual-sync pipeline**:

1. **Transactional Outbox (`outbox` table):** Services enqueue `CentralEvent` inside their DB transaction via `platform::contracts::events::enqueue_central_event(&mut tx, &event)` (or `analytics::db::sync_central_event`). `tenant_id` (non-nil UUID) is strictly enforced.
2. **Real-Time Multi-Stream Fan-Out (`platform::streams::StreamPublisher`):** The background outbox worker (`platform::streams::start_outbox_worker`) publishes each event atomically to:
   - `tenant:{tenant_id}:stream:{domain}` (tenant-isolated stream)
   - `stream:{domain}` (domain stream for microservice consumer groups)
   - `stream:central_events` (unified platform-wide central events stream, `MAXLEN ~ 500,000`)
3. **Durable Central Event Store (`analytics.events` TimescaleDB hypertable):** `analytics`'s `redis_consumer` and `RabbitConsumer` ingest, validate `tenant_id`, deduplicate on `(tenant_id, source_event_id)`, and persist every event into `analytics.events` (with PostgreSQL RLS `ENABLE + FORCE`).
4. **Cross-Service Query & Replay API:** Any authorized service can read historical tenant-scoped events via:
   - `GET /api/v1/events/store?event_type=&source_service=&since=&until=&limit=&offset=` (`analytics:read`)
   - `GET /api/v1/events/store/{id}` (`analytics:read`)
   - `POST /api/v1/events/store/publish` (`analytics:write`)

## Files in This Directory

- [`events_catalog.json`](./events_catalog.json) — Machine-readable catalog of every event type, emitting service, Redis Stream, and consumer services (usable by Rust, FastAPI ML sidecar, TypeScript SDKs, and CI validators).
- [`service_contracts.md`](./service_contracts.md) — Human-readable reference of cross-service HTTP endpoints, headers, RBAC scopes, and event schemas.
