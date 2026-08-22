use sqlx::PgPool;
use uuid::Uuid;
use crate::models::{Tenant, ApiKey};
use platform::streams::StreamPublisher;
use serde_json::json;

pub async fn publish_tenant_created(_pool: &PgPool, tenant: &Tenant, publisher: &StreamPublisher) -> Result<(), sqlx::Error> {
    tracing::info!("Event: tenant.created | tenant_id={} | name={}", tenant.id, tenant.name);
    publisher.publish_async(
        "tenant.created",
        json!({ "tenant_id": tenant.id, "name": tenant.name, "slug": tenant.slug, "config": tenant.config })
    );
    Ok(())
}

pub async fn publish_tenant_updated(_pool: &PgPool, tenant: &Tenant, publisher: &StreamPublisher) -> Result<(), sqlx::Error> {
    tracing::info!("Event: tenant.updated | tenant_id={} | name={}", tenant.id, tenant.name);
    publisher.publish_async(
        "tenant.updated",
        json!({ "tenant_id": tenant.id, "name": tenant.name, "config": tenant.config })
    );
    Ok(())
}

pub async fn publish_tenant_deleted(_pool: &PgPool, tenant: &Tenant, publisher: &StreamPublisher) -> Result<(), sqlx::Error> {
    tracing::info!("Event: tenant.deleted | tenant_id={} | name={}", tenant.id, tenant.name);
    publisher.publish_async(
        "tenant.deleted",
        json!({ "tenant_id": tenant.id, "name": tenant.name })
    );
    Ok(())
}

pub async fn publish_api_key_generated(_pool: &PgPool, key: &ApiKey, tenant_id: &Uuid, publisher: &StreamPublisher) -> Result<(), sqlx::Error> {
    tracing::info!("Event: apikey.generated | tenant_id={} | key_id={} | name={}", tenant_id, key.id, key.name);
    publisher.publish_async(
        "apikey.generated",
        json!({ "tenant_id": tenant_id, "key_id": key.id, "name": key.name, "prefix": key.prefix, "scopes": key.scopes })
    );
    Ok(())
}

pub async fn publish_api_key_revoked(_pool: &PgPool, key: &ApiKey, tenant_id: &Uuid, publisher: &StreamPublisher) -> Result<(), sqlx::Error> {
    tracing::info!("Event: apikey.revoked | tenant_id={} | key_id={} | name={}", tenant_id, key.id, key.name);
    publisher.publish_async(
        "apikey.revoked",
        json!({ "tenant_id": tenant_id, "key_id": key.id, "name": key.name })
    );
    Ok(())
}
