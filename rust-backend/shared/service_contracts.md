# Cross-Service Contracts & Shared Reference Guide

## 1. Service Registry & Default Ports (`platform::contracts::service_ports`)

| Service | Default Port | Env Var Override |
|---|---|---|
| `api-gateway` | `8080` | `API_GATEWAY_URL` |
| `tenant-management` | `3002` | `TENANT_SERVICE_URL` |
| `product-catalog` | `3003` | `CATALOG_SERVICE_URL` |
| `user-management` | `3004` | `USER_SERVICE_URL` |
| `order-service` | `3005` | `ORDER_SERVICE_URL` |
| `inventory-management` | `3006` | `INVENTORY_SERVICE_URL` |
| `analytics` | `3007` | `ANALYTICS_SERVICE_URL` |
| `logistics` | `3008` | `LOGISTICS_SERVICE_URL` |
| `notifications` | `3009` | `NOTIFICATIONS_SERVICE_URL` |
| `payments` | `3010` | `PAYMENTS_SERVICE_URL` |
| `supplier-management` | `3011` | `SUPPLIER_SERVICE_URL` |

## 2. Authentication & Tenant Propagation Rules

- All inter-service and external requests MUST carry either:
  - `Authorization: Bearer <asymmetric-JWT>` (verified against JWKS `RS256`/`ES256`/`EdDSA`, non-nil `tenant_id`, `token_use != "refresh"`), OR
  - `X-API-Key: sk_live_...` / `rk_live_...` / `pk_live_...` (verified via HMAC-SHA256 lookup `api_key:hmac:{digest}`).
- Client-supplied `X-Tenant-Id`, `X-User-Id`, and `X-Tenant-Tier` headers are stripped at `api-gateway` and ignored by `TenantAuthMiddleware`.
- Every PostgreSQL transaction MUST invoke `TenantContext::apply_rls(&mut *tx)` (`SELECT set_config('app.current_tenant_id', $1, true)`).

## 3. Shared Analytics Endpoints Consumed by Other Microservices

| Endpoint | Method | Required Scope | Shared Rust DTO (`platform::contracts`) |
|---|---|---|---|
| `/api/v1/events/store` | `GET` | `analytics:read` | `events::CentralEventStorePage` |
| `/api/v1/events/store/{id}` | `GET` | `analytics:read` | `events::CentralEvent` |
| `/api/v1/events/store/publish` | `POST` | `analytics:write` | `events::CentralEvent` |
| `/api/v1/ai/pricing` | `POST` | `ai:write` | `analytics_dto::DynamicPriceQuoteDto` |
| `/api/v1/ai/sales/score-lead` | `POST` | `ai:write` | `analytics_dto::LeadScoreSummaryDto` |
| `/api/v1/commerce/rfqs/{id}` | `GET` | `commerce:read` | `analytics_dto::RfqSummaryDto` |
| `/api/v1/commerce/credit-terms/{buyer_id}` | `GET` | `commerce:read` | `analytics_dto::CreditTermsSummaryDto` |
| `/api/v1/crm/wallets/{id}` | `GET` | `crm:read` | `analytics_dto::WalletBalanceDto` |
| `/recommendations/feed` | `GET` | `analytics:read` | `analytics_dto::RecommendationItemDto` |

## 4. Publishing an Event to the Central Event Store (from ANY Rust Microservice)

```rust
use platform::contracts::events::{enqueue_central_event, event_types, CentralEvent};

let event = CentralEvent::new(
    tenant_ctx.tenant_id,
    event_types::ORDER_CREATED,
    "order-service",
    serde_json::json!({ "order_id": order_id, "total": total }),
)?;
enqueue_central_event(&mut tx, &event).await?;
```
