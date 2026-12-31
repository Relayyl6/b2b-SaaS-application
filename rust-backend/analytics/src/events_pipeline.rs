// events_pipeline.rs — atomic, tenant-isolated ingestion shared by RabbitMQ and Redis Streams
use crate::models::Event;
use actix_web::web;
use redis::AsyncCommands;
use serde_json::Value;
use sqlx::{PgPool, Postgres, Transaction};
use tracing::{error, warn};
use uuid::Uuid;

/// Resolves and validates a mandatory non-nil `tenant_id` for an event.
pub fn resolve_valid_tenant_id(event: &Event) -> Result<Uuid, String> {
    let payload_tid = event
        .data
        .get("tenant_id")
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok());

    if let (Some(env_tid), Some(pay_tid)) = (event.tenant_id, payload_tid) {
        if env_tid != pay_tid {
            return Err(format!(
                "Conflicting tenant_id between envelope ({}) and payload ({})",
                env_tid, pay_tid
            ));
        }
    }

    match event.tenant_id.or(payload_tid) {
        Some(tid) if !tid.is_nil() => Ok(tid),
        _ => Err(format!(
            "Event '{}' rejected: missing or nil tenant_id",
            event.event_type
        )),
    }
}

/// Inserts the raw event into `analytics.events` inside the provided RLS-scoped transaction,
/// using `analytics_event_dedup` (composite `(tenant_id, source_event_id)`) so deduplication
/// works cleanly on TimescaleDB hypertables AND stays atomic with read-model projections.
pub async fn insert_event_tx(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
    event: &Event,
) -> Result<bool, sqlx::Error> {
    let source_event_id = event.id.unwrap_or_else(|| {
        error!(
            tenant_id = %tenant_id,
            event_type = %event.event_type,
            "Event arrived without source id — generating fallback UUID"
        );
        Uuid::new_v4()
    });

    // Atomic per-tenant dedup guard (compatible with TimescaleDB hypertable partitioning)
    let dedup = sqlx::query(
        r#"
        INSERT INTO analytics_event_dedup (tenant_id, source_event_id, event_type, processed_at)
        VALUES ($1, $2, $3, NOW())
        ON CONFLICT (tenant_id, source_event_id) DO NOTHING
        "#,
    )
    .bind(tenant_id)
    .bind(source_event_id)
    .bind(&event.event_type)
    .execute(&mut **tx)
    .await?;

    if dedup.rows_affected() == 0 {
        return Ok(false);
    }

    let id_key = match event.event_type.as_str() {
        t if t.starts_with("order.") => "order_id",
        t if t.starts_with("product.") => "product_id",
        t if t.starts_with("user.") => "user_id",
        t if t.starts_with("logistics.") => "shipment_id",
        t if t.starts_with("inventory.") => "supplier_id",
        t if t.starts_with("payment.") => "payment_id",
        t if t.starts_with("supplier.") => "supplier_id",
        t if t.starts_with("notification.") => "notification_id",
        _ => "tenant_id",
    };

    let id = event
        .data
        .get(id_key)
        .and_then(|v| v.as_str())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::new_v4);

    let timestamp = event.event_timestamp.unwrap_or_else(chrono::Utc::now);

    sqlx::query(
        r#"
        INSERT INTO analytics.events (id, event_type, event_timestamp, data, tenant_id, source_event_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        "#,
    )
    .bind(id)
    .bind(&event.event_type)
    .bind(timestamp)
    .bind(&event.data)
    .bind(tenant_id)
    .bind(source_event_id)
    .execute(&mut **tx)
    .await?;

    Ok(true)
}

/// Increments strictly tenant-namespaced Redis counters (NEVER global cross-tenant keys).
pub async fn update_redis(
    tenant_id: Uuid,
    event_type: &str,
    event_data: &Value,
    redis_client: &web::Data<redis::Client>,
) -> redis::RedisResult<i64> {
    let mut redis_conn = redis_client.get_multiplexed_async_connection().await?;
    let ttl_secs: i64 = 60 * 60 * 24 * 90; // 90-day retention

    let key = match event_type {
        "product.viewed" => {
            if let Some(product_id) = event_data.get("product_id").and_then(|v| v.as_str()) {
                Some(format!("tenant:{}:metrics:product_views:{}", tenant_id, product_id))
            } else {
                None
            }
        }
        "order.created" => Some(format!("tenant:{}:metrics:orders_placed", tenant_id)),
        "user.created" => Some(format!("tenant:{}:metrics:users_created", tenant_id)),
        _ => None,
    };

    if let Some(k) = key {
        let count: i64 = redis_conn.incr(&k, 1).await?;
        let _: Result<(), _> = redis_conn.expire(&k, ttl_secs).await;
        Ok(count)
    } else {
        Ok(0)
    }
}

/// Projects domain events into tenant-isolated read models inside the same transaction as `insert_event_tx`.
/// Every `ON CONFLICT` upsert strictly enforces `WHERE <table>.tenant_id = EXCLUDED.tenant_id` so a
/// colliding UUID from another tenant can NEVER overwrite an existing row.
pub async fn process_advanced_analytics_tx(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
    event: &Event,
) -> Result<(), sqlx::Error> {
    let event_ts = event.event_timestamp.unwrap_or_else(chrono::Utc::now);

    match event.event_type.as_str() {
        // ── user-management: user.created / user.updated ──────────────────────
        "user.created" | "user.updated" => {
            let id_str = event.data.get("user_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let full_name = event.data.get("full_name").and_then(|v| v.as_str()).unwrap_or("Unknown");
                let email = event.data.get("email").and_then(|v| v.as_str()).unwrap_or("");
                let has_password: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'users' AND column_name = 'password')"
                )
                .fetch_one(&mut **tx)
                .await
                .unwrap_or(false);
                if has_password {
                    sqlx::query(
                        r#"
                        INSERT INTO users (id, tenant_id, full_name, email, password, updated_at)
                        VALUES ($1, $2, $3, $4, '!analytics-read-model!', $5)
                        ON CONFLICT (id) DO UPDATE
                        SET full_name = EXCLUDED.full_name,
                            email = EXCLUDED.email,
                            updated_at = EXCLUDED.updated_at
                        WHERE users.tenant_id = EXCLUDED.tenant_id
                          AND users.updated_at <= EXCLUDED.updated_at
                        "#,
                    )
                    .bind(id)
                    .bind(tenant_id)
                    .bind(full_name)
                    .bind(email)
                    .bind(event_ts)
                    .execute(&mut **tx)
                    .await?;
                } else {
                    sqlx::query(
                        r#"
                        INSERT INTO users (id, tenant_id, full_name, email, updated_at)
                        VALUES ($1, $2, $3, $4, $5)
                        ON CONFLICT (id) DO UPDATE
                        SET full_name = EXCLUDED.full_name,
                            email = EXCLUDED.email,
                            updated_at = EXCLUDED.updated_at
                        WHERE users.tenant_id = EXCLUDED.tenant_id
                          AND users.updated_at <= EXCLUDED.updated_at
                        "#,
                    )
                    .bind(id)
                    .bind(tenant_id)
                    .bind(full_name)
                    .bind(email)
                    .bind(event_ts)
                    .execute(&mut **tx)
                    .await?;
                }
            } else {
                warn!(event_type = %event.event_type, tenant_id = %tenant_id, "missing/invalid user_id, skipping");
            }
        }

        // ── GDPR Right-to-Erasure: user.deleted / gdpr.erasure_requested ──────
        "user.deleted" | "gdpr.erasure_requested" => {
            let id_str = event
                .data
                .get("user_id")
                .or_else(|| event.data.get("subject_id"))
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            if let Ok(user_id) = Uuid::parse_str(id_str) {
                let anonymized_email = format!("erased+{}@redacted.invalid", user_id);
                sqlx::query(
                    "UPDATE users SET full_name = '[REDACTED]', email = $1, updated_at = NOW() WHERE id = $2 AND tenant_id = $3",
                )
                .bind(&anonymized_email)
                .bind(user_id)
                .bind(tenant_id)
                .execute(&mut **tx)
                .await?;

                sqlx::query("SAVEPOINT sp_gdpr_customers").execute(&mut **tx).await?;
                if sqlx::query(
                    "UPDATE customers SET name = '[REDACTED]', email = $1, updated_at = NOW() WHERE id = $2 AND tenant_id = $3",
                )
                .bind(&anonymized_email)
                .bind(user_id)
                .bind(tenant_id)
                .execute(&mut **tx)
                .await
                .is_ok()
                {
                    let _ = sqlx::query("RELEASE SAVEPOINT sp_gdpr_customers").execute(&mut **tx).await;
                } else {
                    let _ = sqlx::query("ROLLBACK TO SAVEPOINT sp_gdpr_customers").execute(&mut **tx).await;
                }

                sqlx::query("SAVEPOINT sp_gdpr_pii").execute(&mut **tx).await?;
                if sqlx::query(
                    "DELETE FROM pii_vault WHERE tenant_id = $1 AND user_id = $2",
                )
                .bind(tenant_id)
                .bind(user_id)
                .execute(&mut **tx)
                .await
                .is_ok()
                {
                    let _ = sqlx::query("RELEASE SAVEPOINT sp_gdpr_pii").execute(&mut **tx).await;
                } else {
                    let _ = sqlx::query("ROLLBACK TO SAVEPOINT sp_gdpr_pii").execute(&mut **tx).await;
                }
            }
        }

        // ── tenant-management: tenant.agent_updated ───────────────────────────
        "tenant.agent_updated" => {
            let user_id_str = event.data.get("user_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(user_id) = Uuid::parse_str(user_id_str) {
                let team = event.data.get("team").and_then(|v| v.as_str()).unwrap_or("general");
                let available = event.data.get("available").and_then(|v| v.as_bool()).unwrap_or(true);
                sqlx::query(
                    r#"
                    INSERT INTO support_agents (user_id, tenant_id, team, available)
                    VALUES ($1, $2, $3, $4)
                    ON CONFLICT (user_id) DO UPDATE
                    SET team = EXCLUDED.team,
                        available = EXCLUDED.available
                    WHERE support_agents.tenant_id = EXCLUDED.tenant_id
                    "#,
                )
                .bind(user_id)
                .bind(tenant_id)
                .bind(team)
                .bind(available)
                .execute(&mut **tx)
                .await?;
            }
        }

        // ── user-management: customer.created / customer.updated ──────────────
        "customer.created" | "customer.updated" => {
            let id_str = event.data.get("id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let name = event
                    .data
                    .get("name")
                    .or_else(|| event.data.get("full_name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown");
                let email = event.data.get("email").and_then(|v| v.as_str()).unwrap_or("");
                let credit_limit = event.data.get("credit_limit").and_then(|v| v.as_i64()).unwrap_or(0);
                let total_spent = event.data.get("total_spent").and_then(|v| v.as_i64()).unwrap_or(0);
                sqlx::query(
                    r#"
                    INSERT INTO customers (id, tenant_id, name, email, credit_limit, total_spent, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6, $7)
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        email = EXCLUDED.email,
                        credit_limit = EXCLUDED.credit_limit,
                        total_spent = EXCLUDED.total_spent,
                        updated_at = EXCLUDED.updated_at
                    WHERE customers.tenant_id = EXCLUDED.tenant_id
                      AND customers.updated_at <= EXCLUDED.updated_at
                    "#,
                )
                .bind(id)
                .bind(tenant_id)
                .bind(name)
                .bind(email)
                .bind(credit_limit)
                .bind(total_spent)
                .bind(event_ts)
                .execute(&mut **tx)
                .await?;
            }
        }

        // ── order-service: order lifecycle events ─────────────────────────────
        "order.created"
        | "order.confirmed"
        | "order.shipped"
        | "order.delivered"
        | "order.cancelled"
        | "order.failed"
        | "order.pending"
        | "order.processing"
        | "order.refunded" => {
            let id_str = event.data.get("order_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let user_id = event
                    .data
                    .get("user_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok());
                let status = match event.event_type.strip_prefix("order.").unwrap_or("pending") {
                    "confirmed" => "confirmed",
                    "shipped" => "shipped",
                    "delivered" => "delivered",
                    "cancelled" => "cancelled",
                    "failed" => "failed",
                    "processing" => "processing",
                    "refunded" => "refunded",
                    "needs_review" => "needs_review",
                    _ => "pending",
                };
                let qty = event.data.get("quantity").and_then(|v| v.as_i64()).unwrap_or(0) as i32;

                // Preserve full multi-item `items` array when present instead of overwriting with single-item stub
                let items: Option<Value> = if let Some(arr) = event.data.get("items").filter(|v| v.is_array()) {
                    Some(arr.clone())
                } else if event.data.get("product_id").is_some() {
                    Some(serde_json::json!([{
                        "product_id": event.data.get("product_id"),
                        "supplier_id": event.data.get("supplier_id"),
                        "quantity": qty
                    }]))
                } else {
                    None
                };

                let delivered_at = if status == "delivered" { Some(event_ts) } else { None };

                let status_is_enum: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'orders' AND column_name = 'status' AND udt_name = 'order_status')"
                )
                .fetch_one(&mut **tx)
                .await
                .unwrap_or(false);
                let order_sql = if status_is_enum {
                    r#"
                    INSERT INTO orders (id, tenant_id, user_id, items, qty, status, delivered_at, updated_at)
                    VALUES ($1, $2, $3, COALESCE($4, '[]'::jsonb), $5, $6::text::order_status, $7, $8)
                    ON CONFLICT (id) DO UPDATE
                    SET status = EXCLUDED.status,
                        items = COALESCE($4, orders.items),
                        qty = CASE WHEN $5 > 0 THEN $5 ELSE orders.qty END,
                        delivered_at = COALESCE(orders.delivered_at, EXCLUDED.delivered_at),
                        updated_at = EXCLUDED.updated_at
                    WHERE orders.tenant_id = EXCLUDED.tenant_id
                      AND orders.updated_at <= EXCLUDED.updated_at
                    "#
                } else {
                    r#"
                    INSERT INTO orders (id, tenant_id, user_id, items, qty, status, delivered_at, updated_at)
                    VALUES ($1, $2, $3, COALESCE($4, '[]'::jsonb), $5, $6, $7, $8)
                    ON CONFLICT (id) DO UPDATE
                    SET status = EXCLUDED.status,
                        items = COALESCE($4, orders.items),
                        qty = CASE WHEN $5 > 0 THEN $5 ELSE orders.qty END,
                        delivered_at = COALESCE(orders.delivered_at, EXCLUDED.delivered_at),
                        updated_at = EXCLUDED.updated_at
                    WHERE orders.tenant_id = EXCLUDED.tenant_id
                      AND orders.updated_at <= EXCLUDED.updated_at
                    "#
                };
                sqlx::query(order_sql)
                .bind(id)
                .bind(tenant_id)
                .bind(user_id)
                .bind(&items)
                .bind(qty)
                .bind(status)
                .bind(delivered_at)
                .bind(event_ts)
                .execute(&mut **tx)
                .await?;
            }
        }

        // ── product-catalog: product.created / product.updated ────────────────
        "product.created" | "product.updated" => {
            let id_str = event.data.get("product_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let name = event.data.get("name").and_then(|v| v.as_str()).unwrap_or("Unknown");
                let supplier_id = event
                    .data
                    .get("supplier_id")
                    .and_then(|v| v.as_str())
                    .and_then(|s| Uuid::parse_str(s).ok());
                let price = event
                    .data
                    .get("price")
                    .and_then(|v| v.as_f64())
                    .and_then(rust_decimal::Decimal::from_f64_retain)
                    .unwrap_or(rust_decimal::Decimal::ZERO);
                let sku = event
                    .data
                    .get("sku")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| id.to_string());
                let category_name = event.data.get("category").and_then(|v| v.as_str());
                sqlx::query(
                    r#"
                    INSERT INTO products (id, tenant_id, supplier_id, sku, name, price, category, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        price = EXCLUDED.price,
                        supplier_id = EXCLUDED.supplier_id,
                        category = EXCLUDED.category,
                        updated_at = EXCLUDED.updated_at
                    WHERE products.tenant_id = EXCLUDED.tenant_id
                      AND products.updated_at <= EXCLUDED.updated_at
                    "#,
                )
                .bind(id)
                .bind(tenant_id)
                .bind(supplier_id)
                .bind(sku)
                .bind(name)
                .bind(price)
                .bind(category_name)
                .bind(event_ts)
                .execute(&mut **tx)
                .await?;
            }
        }

        // ── product-catalog: category.created / category.updated ──────────────
        "category.created" | "category.updated" => {
            let id_str = event.data.get("id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let name = event.data.get("name").and_then(|v| v.as_str()).unwrap_or("Unknown");
                sqlx::query(
                    r#"
                    INSERT INTO categories (id, tenant_id, name)
                    VALUES ($1, $2, $3)
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name
                    WHERE categories.tenant_id = EXCLUDED.tenant_id
                    "#,
                )
                .bind(id)
                .bind(tenant_id)
                .bind(name)
                .execute(&mut **tx)
                .await?;
            }
        }

        // ── inventory-service: inventory.updated ──────────────────────────────
        "inventory.updated" => {
            let supplier_id_str = event.data.get("supplier_id").and_then(|v| v.as_str()).unwrap_or_default();
            let product_id_str = event.data.get("product_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let (Ok(supplier_id), Ok(product_id)) =
                (Uuid::parse_str(supplier_id_str), Uuid::parse_str(product_id_str))
            {
                let qty_on_hand = event
                    .data
                    .get("new_quantity")
                    .or_else(|| event.data.get("quantity"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                let sku = event
                    .data
                    .get("sku")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| product_id.to_string());
                let has_sku: bool = sqlx::query_scalar(
                    "SELECT EXISTS(SELECT 1 FROM information_schema.columns WHERE table_schema = 'public' AND table_name = 'supplier_inventory' AND column_name = 'sku')"
                )
                .fetch_one(&mut **tx)
                .await
                .unwrap_or(false);
                if has_sku {
                    sqlx::query(
                        r#"
                        INSERT INTO supplier_inventory (tenant_id, supplier_id, product_id, sku, qty_on_hand, updated_at)
                        VALUES ($1, $2, $3, $4, $5, $6)
                        ON CONFLICT (tenant_id, supplier_id, product_id) DO UPDATE
                        SET qty_on_hand = EXCLUDED.qty_on_hand,
                            updated_at = EXCLUDED.updated_at
                        WHERE supplier_inventory.updated_at <= EXCLUDED.updated_at
                        "#,
                    )
                    .bind(tenant_id)
                    .bind(supplier_id)
                    .bind(product_id)
                    .bind(&sku)
                    .bind(qty_on_hand)
                    .bind(event_ts)
                    .execute(&mut **tx)
                    .await?;
                } else {
                    sqlx::query(
                        r#"
                        INSERT INTO supplier_inventory (tenant_id, supplier_id, product_id, qty_on_hand, updated_at)
                        VALUES ($1, $2, $3, $4, $5)
                        ON CONFLICT (tenant_id, supplier_id, product_id) DO UPDATE
                        SET qty_on_hand = EXCLUDED.qty_on_hand,
                            updated_at = EXCLUDED.updated_at
                        WHERE supplier_inventory.updated_at <= EXCLUDED.updated_at
                        "#,
                    )
                    .bind(tenant_id)
                    .bind(supplier_id)
                    .bind(product_id)
                    .bind(qty_on_hand)
                    .bind(event_ts)
                    .execute(&mut **tx)
                    .await?;
                }
            }
        }
        _ => {}
    }

    Ok(())
}

/// Runs dedup + raw event insert + advanced analytics projections inside a SINGLE atomic
/// RLS-scoped PostgreSQL transaction so retries can never skip projections after a partial failure.
pub async fn process_event(
    pool: &PgPool,
    redis_client: &web::Data<redis::Client>,
    event: &Event,
) -> (
    Result<bool, sqlx::Error>,
    redis::RedisResult<i64>,
    Result<(), sqlx::Error>,
) {
    let tenant_id = match resolve_valid_tenant_id(event) {
        Ok(tid) => tid,
        Err(reason) => {
            warn!(reason = %reason, "Dropping invalid event without valid tenant_id");
            return (
                Err(sqlx::Error::Protocol(reason)),
                Ok(0),
                Ok(()),
            );
        }
    };

    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(e) => return (Err(e), Ok(0), Ok(())),
    };

    if let Err(e) = sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await
    {
        return (Err(e), Ok(0), Ok(()));
    }
    crate::db::register_active_tenant_tx(&mut tx, tenant_id).await;

    let is_new = match insert_event_tx(&mut tx, tenant_id, event).await {
        Ok(n) => n,
        Err(e) => {
            let _ = tx.rollback().await;
            return (Err(e), Ok(0), Ok(()));
        }
    };

    if is_new {
        if let Err(e) = process_advanced_analytics_tx(&mut tx, tenant_id, event).await {
            let _ = tx.rollback().await;
            return (Ok(true), Ok(0), Err(e));
        }
    }

    if let Err(e) = tx.commit().await {
        return (Err(e), Ok(0), Ok(()));
    }

    let redis_res = if is_new {
        update_redis(tenant_id, &event.event_type, &event.data, redis_client).await
    } else {
        Ok(0)
    };

    (Ok(is_new), redis_res, Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_valid_tenant_id_rejects_nil_missing_and_mismatch() {
        let t_a = Uuid::new_v4();
        let t_b = Uuid::new_v4();

        let missing = Event {
            id: Some(Uuid::new_v4()),
            tenant_id: None,
            event_type: "order.created".to_string(),
            event_timestamp: None,
            data: serde_json::json!({}),
        };
        assert!(resolve_valid_tenant_id(&missing).is_err());

        let nil = Event {
            id: Some(Uuid::new_v4()),
            tenant_id: Some(Uuid::nil()),
            event_type: "order.created".to_string(),
            event_timestamp: None,
            data: serde_json::json!({}),
        };
        assert!(resolve_valid_tenant_id(&nil).is_err());

        let mismatch = Event {
            id: Some(Uuid::new_v4()),
            tenant_id: Some(t_a),
            event_type: "order.created".to_string(),
            event_timestamp: None,
            data: serde_json::json!({ "tenant_id": t_b.to_string() }),
        };
        assert!(resolve_valid_tenant_id(&mismatch).is_err());

        let valid = Event {
            id: Some(Uuid::new_v4()),
            tenant_id: Some(t_a),
            event_type: "order.created".to_string(),
            event_timestamp: None,
            data: serde_json::json!({ "tenant_id": t_a.to_string() }),
        };
        assert_eq!(resolve_valid_tenant_id(&valid).unwrap(), t_a);
    }
}
