use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tracing::{info, error};

// Events logic is now routed through the legacy wrappers which use `platform::streams::StreamPublisher`.

// Restoring legacy wrapper functions expected by handlers
use sqlx::PgPool;
use crate::models::Tenant;

pub async fn publish_tenant_created(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant: &Tenant,
) -> Result<(), String> {
    let payload = serde_json::json!({
        "tenant_id": tenant.id,
        "name": tenant.name,
        "slug": tenant.slug,
        "config": tenant.config,
        "timestamp": chrono::Utc::now()
    });
    platform::streams::insert_outbox_event(tx, "tenant.created", payload)
        .await
        .map_err(|e| e.to_string())
}

pub async fn publish_tenant_updated(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant: &Tenant,
) -> Result<(), String> {
    let payload = serde_json::json!({
        "tenant_id": tenant.id,
        "name": tenant.name,
        "slug": tenant.slug,
        "config": tenant.config,
        "timestamp": chrono::Utc::now()
    });
    platform::streams::insert_outbox_event(tx, "tenant.updated", payload)
        .await
        .map_err(|e| e.to_string())
}

pub async fn publish_tenant_deleted(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    tenant: &Tenant,
) -> Result<(), String> {
    let payload = serde_json::json!({
        "tenant_id": tenant.id,
        "timestamp": chrono::Utc::now()
    });
    platform::streams::insert_outbox_event(tx, "tenant.deleted", payload)
        .await
        .map_err(|e| e.to_string())
}

pub async fn publish_agent_updated(
    tenant_id: uuid::Uuid,
    user_id: uuid::Uuid,
    team: &str,
    available: bool,
    publisher: &platform::streams::StreamPublisher,
) {
    let payload = serde_json::json!({
        "tenant_id": tenant_id,
        "user_id": user_id,
        "team": team,
        "available": available,
        "timestamp": chrono::Utc::now()
    });
    if let Err(e) = publisher.publish("tenant.agent_updated", &payload).await {
        tracing::error!("Failed to publish tenant.agent_updated: {}", e);
    }
}
