# Free-Tier MVP Deployment Guide (\$0 Validation → AWS Scale)

## The 5 Rules Applied Across All Services
1. **Shared Postgres DB (`neondb`) + `migrator.set_ignore_missing(true)`** — Applied across `analytics`, `inventory-management`, `logistics`, `notifications`, `order-service`, `payments`, `product-catalog`, and `user-management` so no service crashes on another service's `_sqlx_migrations` entries.
2. **Optional RabbitMQ (Redis Streams MVP mode)** — `analytics` and `logistics` now start cleanly without `AMQP_URL`/`AMQP_ADDR` (joining `notifications` and `supplier-management`). Run with a single free **Upstash Redis (≥ 5.0)** instance for `stream:central_events`.
3. **Single-port `platform-monolith` (`:8080`)** — Hosts all 661 `analytics` routes in-process and proxies the remaining 9 services on `:8080` so the frontend only needs one URL.
4. **Least-privilege non-bypass roles** — Run [setup_least_privilege_roles.sql](scripts/setup_least_privilege_roles.sql) once as `neondb_owner` (migrations only!), then connect each runtime service with its `*_app` (`NOSUPERUSER NOBYPASSRLS`) role.
5. **Free-tier Compose** — Use `docker compose -f docker-compose.free.yaml up --build` (no RabbitMQ container, no 11 DBs).

## Quick Start (\$0 Local Validation)
```bash
# 1. Create least-privilege roles once (as neondb_owner)
psql "$OWNER_DATABASE_URL" -f rust-backend/scripts/setup_least_privilege_roles.sql

# 2. Start single-port monolith + Redis 7 (no RabbitMQ needed)
docker compose -f docker-compose.free.yaml up --build

# 3. Start the live Analytics Command Center
cd frontend/documentation && npm run start   # http://localhost:3002/analytics
```

## Scaling Later (Zero Rewrite)
When any single service gets heavy traffic, deploy that binary separately and point its env var on `platform-monolith` (e.g. `ORDER_SERVICE_URL=https://orders.internal`).
