# Handoff Checklist — Ready to Continue With the Next Service

## Analytics Status: COMPLETE
- **Database (`production` Neon `neondb`):** 27/27 analytics migrations seeded (**81 total** `_sqlx_migrations` entries, SHA-384 checksums synced), **355 tables** with `ENABLE + FORCE ROW LEVEL SECURITY`, `analytics_app` (`NOSUPERUSER NOBYPASSRLS`) created, live rows preserved (`orders=25`, `products=17`, `customers=8`, `suppliers=6`, `support_tickets=5`).
- **Route Parity:** **625/625** unique `(method, handler)` pairs in Rust are present in `frontend/documentation/lib/analytics-catalog.json` (**661** catalog entries incl. probes, root, reports, recommendations). `get_analytics` handler name aligned.
- **Platform Event Contracts:** **61** canonical `event_types::*` constants (+ `CENTRAL_EVENTS_STREAM` = 62 constants total) in `platform/src/contracts/events.rs` — **100%** of events emitted and consumed by `analytics` are registered.
- **Dashboard (`http://localhost:3002/analytics`):** Real dark/light **OpenStreetMap (Leaflet)** map (zero API key), Recharts time-series, cross-domain live snapshot counts, Central Event Store feed, Domain CRUD Manager, searchable 661-handler live workbench, Docs parity table, and instant in-memory tenant-state wipe on token change / Clear Session.
- **Cross-Service Free-Tier Prep:**
  - `migrator.set_ignore_missing(true)` added across **8 services** (`analytics`, `inventory-management`, `logistics`, `notifications`, `order-service`, `payments`, `product-catalog`, `user-management`).
  - `notifications/src/worker.rs` switched from compile-time `sqlx::query!` to runtime `sqlx::query`.
  - RabbitMQ optional across `analytics`, `logistics`, `notifications`, and `supplier-management`.
  - `platform-monolith` single-port (`:8080`) host created + `docker-compose.free.yaml` + `scripts/setup_least_privilege_roles.sql` + `docker-compose.yaml` port fixes (`inventory=3006`, `user=3004`).

## Before Starting the Next Service
1. **Replace dead `REDIS_URL`** in `rust-backend/.env` (`advanced-ferret-78429.upstash.io:6379` fails DNS) with a fresh free **Upstash Redis (≥ 5.0)** URL so `stream:central_events` `XADD`/`XLEN` runs live.
2. **Run `scripts/setup_least_privilege_roles.sql`** once as `neondb_owner` and assign passwords to each `*_app` role (`orders_app`, `inventory_app`, etc.).
3. **Remove ephemeral test secret** `rust-backend/scratch/.prod_analytics_app_pw` (already gitignored) once you rotate `analytics_app`'s password into your secret store.
4. **Optional Neon cleanup:** Delete the 3 ephemeral test branches when ready (`br-jolly-smoke-axvur6g7`, `br-empty-cake-axgndanv`, `br-rapid-wave-axd5ts0y`) — leave `production` (`br-billowing-star-axgzxxt0`) untouched.
5. **Pre-existing git diff note:** Root `marketing/` deletions were already in the working tree before this session (unrelated to `analytics`).
6. **Next service to audit:** Recommended order is `user-management` → `tenant-management` → `api-gateway` (auth/token root of trust) → `order-service` → `payments`.
