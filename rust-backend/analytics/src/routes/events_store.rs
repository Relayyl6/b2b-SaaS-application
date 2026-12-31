//! Central Event Store HTTP API (`/api/v1/events/store`).
//!
//! Enables any authorized microservice to query, replay, or append tenant-scoped
//! events in the durable Central Event Store (`analytics.events`) and fan them
//! out via the transactional `outbox` to `stream:central_events`.

use actix_web::{web, HttpResponse};
use chrono::{DateTime, Utc};
use platform::contracts::events::{
    enqueue_central_event, CentralEvent, CentralEventQuery, CentralEventStorePage,
};
use platform::errors::AppError;
use platform::middleware::RequirePermission;
use platform::tenant::TenantContext;
use serde::Deserialize;
use serde_json::{json, Value};
use sqlx::{PgPool, Row};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct PublishCentralEventRequest {
    pub event_type: String,
    #[serde(default)]
    pub source_service: Option<String>,
    #[serde(default)]
    pub correlation_id: Option<Uuid>,
    pub data: Value,
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/events/store")
            .route(
                "",
                web::get()
                    .to(query_central_events)
                    .wrap(RequirePermission::new("analytics:read")),
            )
            .route(
                "/publish",
                web::post()
                    .to(publish_central_event)
                    .wrap(RequirePermission::new("analytics:write")),
            )
            .route(
                "/{id}",
                web::get()
                    .to(get_central_event)
                    .wrap(RequirePermission::new("analytics:read")),
            ),
    );
}

/// GET /api/v1/events/store
/// Query historical tenant-scoped events from the Central Event Store (`analytics.events`).
pub async fn query_central_events(
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
    query: web::Query<CentralEventQuery>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let offset = query.offset.unwrap_or(0).max(0);

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let rows = sqlx::query(
        r#"
        SELECT
            id,
            tenant_id,
            event_type,
            COALESCE(source_service, 'analytics') AS source_service,
            correlation_id,
            event_timestamp,
            data
        FROM analytics.events
        WHERE tenant_id = $1
          AND ($2::text IS NULL OR event_type = $2)
          AND ($3::text IS NULL OR COALESCE(source_service, 'analytics') = $3)
          AND ($4::timestamptz IS NULL OR event_timestamp >= $4)
          AND ($5::timestamptz IS NULL OR event_timestamp <= $5)
        ORDER BY event_timestamp DESC
        LIMIT $6 OFFSET $7
        "#,
    )
    .bind(tenant_id)
    .bind(&query.event_type)
    .bind(&query.source_service)
    .bind(query.since)
    .bind(query.until)
    .bind(limit)
    .bind(offset)
    .fetch_all(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    let _ = tx.commit().await;

    let events: Vec<CentralEvent> = rows
        .into_iter()
        .map(|r| CentralEvent {
            event_id: r.get("id"),
            tenant_id: r.get("tenant_id"),
            event_type: r.get("event_type"),
            source_service: r.get("source_service"),
            schema_version: 1,
            correlation_id: r.try_get("correlation_id").unwrap_or(None),
            occurred_at: r.get::<DateTime<Utc>, _>("event_timestamp"),
            data: r.get("data"),
        })
        .collect();

    let count = events.len();
    Ok(HttpResponse::Ok().json(CentralEventStorePage {
        tenant_id,
        events,
        count,
        limit,
        offset,
    }))
}

/// GET /api/v1/events/store/{id}
/// Retrieve a single tenant-scoped event by ID from the Central Event Store.
pub async fn get_central_event(
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let event_id = path.into_inner();

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let row = sqlx::query(
        r#"
        SELECT
            id,
            tenant_id,
            event_type,
            COALESCE(source_service, 'analytics') AS source_service,
            correlation_id,
            event_timestamp,
            data
        FROM analytics.events
        WHERE id = $1 AND tenant_id = $2
        LIMIT 1
        "#,
    )
    .bind(event_id)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    let _ = tx.commit().await;

    match row {
        Some(r) => Ok(HttpResponse::Ok().json(CentralEvent {
            event_id: r.get("id"),
            tenant_id: r.get("tenant_id"),
            event_type: r.get("event_type"),
            source_service: r.get("source_service"),
            schema_version: 1,
            correlation_id: r.try_get("correlation_id").unwrap_or(None),
            occurred_at: r.get::<DateTime<Utc>, _>("event_timestamp"),
            data: r.get("data"),
        })),
        None => Err(AppError::NotFound(format!("Event {} not found", event_id))),
    }
}

/// POST /api/v1/events/store/publish
/// Atomically persists an event to `analytics.events` AND enqueues it in `outbox`
/// so all subscribed microservices receive it on Redis Streams (`stream:central_events`).
pub async fn publish_central_event(
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
    payload: web::Json<PublishCentralEventRequest>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let source = payload
        .source_service
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "analytics".to_string());

    let mut event = CentralEvent::new(tenant_id, payload.event_type.trim(), source, payload.data.clone())
        .map_err(|e| AppError::BadRequest(e.to_string()))?;
    if let Some(cid) = payload.correlation_id {
        event = event.with_correlation_id(cid);
    }

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    // 1. Record dedup key so loopback from Redis consumer is a clean no-op
    sqlx::query(
        r#"
        INSERT INTO analytics_event_dedup (tenant_id, source_event_id, event_type, processed_at)
        VALUES ($1, $2, $3, NOW())
        ON CONFLICT (tenant_id, source_event_id) DO NOTHING
        "#,
    )
    .bind(tenant_id)
    .bind(event.event_id)
    .bind(&event.event_type)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 2. Persist into durable Central Event Store (`analytics.events`)
    sqlx::query(
        r#"
        INSERT INTO analytics.events (id, tenant_id, event_type, source_event_id, source_service, correlation_id, event_timestamp, data)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#,
    )
    .bind(event.event_id)
    .bind(tenant_id)
    .bind(&event.event_type)
    .bind(event.event_id)
    .bind(&event.source_service)
    .bind(event.correlation_id)
    .bind(event.occurred_at)
    .bind(&event.data)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 3. Enqueue into transactional outbox for Redis Streams fan-out (`stream:central_events` + domain stream)
    enqueue_central_event(&mut tx, &event)
        .await
        .map_err(|e| {
            tracing::error!(tenant_id = %tenant_id, error = %e, "Failed to enqueue central event");
            AppError::Internal
        })?;

    tx.commit().await.map_err(AppError::Database)?;

    Ok(HttpResponse::Created().json(json!({
        "event_id": event.event_id,
        "tenant_id": event.tenant_id,
        "event_type": event.event_type,
        "source_service": event.source_service,
        "occurred_at": event.occurred_at,
        "status": "synced"
    })))
}
