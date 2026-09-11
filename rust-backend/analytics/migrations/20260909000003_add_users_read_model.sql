-- ============================================================
-- Migration: Add users read-model table for Analytics
-- Purpose: Support Option A (Event-Driven Read Models)
-- ============================================================

CREATE TABLE IF NOT EXISTS users (
    id          UUID PRIMARY KEY,
    tenant_id   UUID NOT NULL,
    full_name   VARCHAR(255) NOT NULL,
    email       VARCHAR(320) NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_users_tenant ON users (tenant_id);

-- Support Domain: Agent Profiles
CREATE TABLE IF NOT EXISTS support_agents (
    user_id     UUID PRIMARY KEY REFERENCES users(id),
    tenant_id   UUID NOT NULL,
    team        VARCHAR(100) NOT NULL,
    available   BOOLEAN NOT NULL DEFAULT true
);

CREATE INDEX IF NOT EXISTS idx_support_agents_team ON support_agents (tenant_id, team, available);
