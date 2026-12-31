// Events logic is routed through the transactional outbox -> `platform::streams::StreamPublisher`.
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
