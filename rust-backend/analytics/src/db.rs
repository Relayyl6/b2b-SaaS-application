use platform::db_router::DynamicPoolRouter;
use platform::errors::AppError;
use platform::tenant::TenantContext;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

/// Begins a tenant-isolated PostgreSQL transaction:
/// 1. Routes Enterprise tenants to their dedicated pool via `DynamicPoolRouter` (when configured)
///    or uses the shared pool for Free/Growth tiers.
/// 2. Calls `TenantContext::apply_rls` (`SELECT set_config('app.current_tenant_id', $1, true)`)
///    so PostgreSQL Row-Level Security (`FORCE ROW LEVEL SECURITY`) is enforced for every query
///    in the transaction and automatically reset on commit/rollback.
pub async fn begin_tenant_tx(
    router: &DynamicPoolRouter,
    ctx: &TenantContext,
) -> Result<Transaction<'static, Postgres>, AppError> {
    let pool = router.get_pool(ctx).await.map_err(AppError::Database)?;
    let mut tx = pool.begin().await.map_err(AppError::Database)?;
    ctx.apply_rls(&mut *tx).await.map_err(AppError::Database)?;
    Ok(tx)
}

/// Begins an RLS-scoped transaction directly on a `PgPool` when a `DynamicPoolRouter` is not in scope.
pub async fn begin_rls_tx(
    pool: &PgPool,
    tenant_id: Uuid,
) -> Result<Transaction<'static, Postgres>, AppError> {
    let mut tx = pool.begin().await.map_err(AppError::Database)?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;
    Ok(tx)
}

/// Registers a tenant UUID in `analytics_active_tenants` (inside a savepoint) so
/// background sweepers and outbox workers iterate every active tenant strictly under FORCE RLS.
pub async fn register_active_tenant_tx(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
) {
    if sqlx::query("SAVEPOINT sp_active_tenant").execute(&mut **tx).await.is_ok() {
        let res = sqlx::query(
            "INSERT INTO analytics_active_tenants (id, last_seen_at) VALUES ($1, NOW()) ON CONFLICT (id) DO UPDATE SET last_seen_at = NOW()",
        )
        .bind(tenant_id)
        .execute(&mut **tx)
        .await;
        if res.is_ok() {
            let _ = sqlx::query("RELEASE SAVEPOINT sp_active_tenant").execute(&mut **tx).await;
        } else {
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT sp_active_tenant").execute(&mut **tx).await;
        }
    }
}

/// Lists all registered active tenant UUIDs for per-tenant FORCE RLS background jobs.
pub async fn list_active_tenants(pool: &PgPool) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar("SELECT id FROM analytics_active_tenants ORDER BY last_seen_at DESC LIMIT 10000")
        .fetch_all(pool)
        .await
}

/// Acquires a non-blocking PostgreSQL transaction-scoped advisory lock (`pg_try_advisory_xact_lock`)
/// so horizontally scaled replicas do not execute the same scheduled cron/sweeper job concurrently.
pub async fn try_acquire_job_lock(
    pool: &PgPool,
    lock_key: i64,
) -> Result<Option<Transaction<'static, Postgres>>, sqlx::Error> {
    let mut tx = pool.begin().await?;
    let acquired: bool = sqlx::query_scalar("SELECT pg_try_advisory_xact_lock($1)")
        .bind(lock_key)
        .fetch_one(&mut *tx)
        .await?;
    if acquired {
        Ok(Some(tx))
    } else {
        let _ = tx.rollback().await;
        Ok(None)
    }
}

/// Atomically syncs an analytics-originated event to BOTH the Central Event Store
/// (`analytics.events` + `analytics_event_dedup`) AND the transactional `outbox`
/// (which `platform::streams::start_outbox_worker` mirrors to `stream:central_events`).
pub async fn sync_central_event(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
    event_type: &str,
    data: Value,
) {
    let Ok(event) = platform::contracts::events::CentralEvent::new(
        tenant_id,
        event_type,
        "analytics",
        data,
    ) else {
        return;
    };

    if sqlx::query("SAVEPOINT sp_central_event")
        .execute(&mut **tx)
        .await
        .is_err()
    {
        return;
    }

    register_active_tenant_tx(tx, tenant_id).await;

    let dedup_res = sqlx::query(
        r#"
        INSERT INTO analytics_event_dedup (tenant_id, source_event_id, event_type, processed_at)
        VALUES ($1, $2, $3, NOW())
        ON CONFLICT (tenant_id, source_event_id) DO NOTHING
        "#,
    )
    .bind(tenant_id)
    .bind(event.event_id)
    .bind(&event.event_type)
    .execute(&mut **tx)
    .await;

    let store_res = if dedup_res.is_ok() {
        sqlx::query(
            r#"
            INSERT INTO analytics.events (id, tenant_id, event_type, source_event_id, source_service, event_timestamp, data)
            VALUES ($1, $2, $3, $4, 'analytics', $5, $6)
            "#,
        )
        .bind(event.event_id)
        .bind(tenant_id)
        .bind(&event.event_type)
        .bind(event.event_id)
        .bind(event.occurred_at)
        .bind(&event.data)
        .execute(&mut **tx)
        .await
    } else {
        dedup_res
    };

    let outbox_res = if store_res.is_ok() {
        platform::contracts::events::enqueue_central_event(tx, &event).await
    } else {
        Err("central store insert failed".into())
    };

    if store_res.is_ok() && outbox_res.is_ok() {
        let _ = sqlx::query("RELEASE SAVEPOINT sp_central_event")
            .execute(&mut **tx)
            .await;
    } else {
        tracing::warn!(
            tenant_id = %tenant_id,
            event_type = %event_type,
            "sync_central_event savepoint rolled back"
        );
        let _ = sqlx::query("ROLLBACK TO SAVEPOINT sp_central_event")
            .execute(&mut **tx)
            .await;
    }
}

/// Writes an append-only immutable security/financial audit log entry inside an existing RLS tx,
/// and syncs `security.audit_recorded` to the Central Event Store via SAVEPOINT.
pub async fn record_security_audit_tx(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
    actor_user_id: Option<Uuid>,
    auth_method: &str,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    details: Value,
) {
    if sqlx::query("SAVEPOINT sp_security_audit")
        .execute(&mut **tx)
        .await
        .is_err()
    {
        return;
    }

    let audit_id = Uuid::new_v4();
    let res = sqlx::query(
        r#"
        INSERT INTO security_audit_logs (
            id, tenant_id, actor_user_id, auth_method, action, resource_type, resource_id, details, created_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
        "#,
    )
    .bind(audit_id)
    .bind(tenant_id)
    .bind(actor_user_id)
    .bind(auth_method)
    .bind(action)
    .bind(resource_type)
    .bind(resource_id)
    .bind(&details)
    .execute(&mut **tx)
    .await;

    match res {
        Ok(_) => {
            let _ = sqlx::query("RELEASE SAVEPOINT sp_security_audit")
                .execute(&mut **tx)
                .await;
            sync_central_event(
                tx,
                tenant_id,
                platform::contracts::events::event_types::SECURITY_AUDIT_RECORDED,
                serde_json::json!({
                    "audit_id": audit_id,
                    "actor_user_id": actor_user_id,
                    "action": action,
                    "resource_type": resource_type,
                    "resource_id": resource_id,
                    "details": details,
                }),
            )
            .await;
        }
        Err(e) => {
            tracing::error!(
                tenant_id = %tenant_id,
                action = %action,
                resource_type = %resource_type,
                error = %e,
                "Failed to persist security audit log entry"
            );
            let _ = sqlx::query("ROLLBACK TO SAVEPOINT sp_security_audit")
                .execute(&mut **tx)
                .await;
        }
    }
}

/// Writes an append-only immutable security/financial audit log entry in a dedicated RLS transaction.
pub async fn record_security_audit(
    pool: &PgPool,
    ctx: &TenantContext,
    action: &str,
    resource_type: &str,
    resource_id: &str,
    details: Value,
) {
    match begin_rls_tx(pool, ctx.tenant_id).await {
        Ok(mut tx) => {
            let auth_method = format!("{:?}", ctx.auth_method);
            record_security_audit_tx(
                &mut tx,
                ctx.tenant_id,
                ctx.user_id,
                &auth_method,
                action,
                resource_type,
                resource_id,
                details,
            )
            .await;
            if let Err(e) = tx.commit().await {
                tracing::error!(tenant_id = %ctx.tenant_id, error = %e, "Failed to commit security audit tx");
            }
        }
        Err(e) => {
            tracing::error!(tenant_id = %ctx.tenant_id, error = ?e, "Failed to open RLS tx for security audit");
        }
    }
}
