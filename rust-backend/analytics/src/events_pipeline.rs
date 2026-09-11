// events_pipeline.rs — shared by both consumers so they can never diverge again
use crate::models::Event;
use actix_web::web;
use redis::AsyncCommands;
use serde_json::Value;
use sqlx::PgPool;
use tracing::{error, warn};
use uuid::Uuid;

/// Inserts the event if we haven't seen this source_event_id before.
/// Returns true if this was a NEW insert (i.e. downstream side effects like
/// Redis counters and advanced analytics should run), false if it was a
/// duplicate delivery and those side effects must be skipped to avoid
/// double-counting.
pub async fn insert_event(pool: &PgPool, event: &Event) -> Result<bool, sqlx::Error> {
    let source_event_id = event.id.unwrap_or_else(|| {
        error!("event {} arrived with no id — generating one, dedup will not work for this message", event.event_type);
        Uuid::new_v4()
    });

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

    let tenant_id: Option<Uuid> = event.tenant_id.or_else(|| {
        event
            .data
            .get("tenant_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
    });

    let result = sqlx::query(
        r#"
        INSERT INTO analytics.events (id, event_type, event_timestamp, data, tenant_id, source_event_id)
        VALUES ($1, $2, $3, $4, $5, $6)
        ON CONFLICT (source_event_id) DO NOTHING
        "#,
    )
    .bind(id)
    .bind(&event.event_type)
    .bind(timestamp)
    .bind(&event.data)
    .bind(tenant_id)
    .bind(source_event_id)
    .execute(pool)
    .await?;

    // rows_affected() == 0 means ON CONFLICT DO NOTHING fired — a duplicate.
    Ok(result.rows_affected() > 0)
}

pub async fn update_redis(
    event_data: &Value,
    redis_client: &web::Data<redis::Client>,
) -> redis::RedisResult<i64> {
    let mut redis_conn = redis_client.get_multiplexed_async_connection().await?;
    let result = match event_data.get("event_type").and_then(|v| v.as_str()) {
        Some("product.viewed") => {
            if let Some(product_id) = event_data.get("product_id").and_then(|v| v.as_str()) {
                let key = format!("product_view_count:{}", product_id);
                redis_conn.incr(key, 1).await?
            } else {
                0
            }
        }
        // Fixed: these were keyed per-entity-id, so they could only ever go
        // from 0 to 1 once and never actually accumulated a count.
        Some("order.created") => {
            redis_conn.incr("orders_placed_count:total", 1).await?
        }
        Some("user.created") => {
            redis_conn.incr("users_created_count:total", 1).await?
        }
        _ => 0,
    };
    Ok(result)
}

pub async fn process_advanced_analytics(pool: &PgPool, event: &Event) -> Result<(), sqlx::Error> {
    let tenant_id = event.tenant_id.unwrap_or_else(Uuid::nil);

    match event.event_type.as_str() {
        // ── user-management: user.created / user.updated ──────────────────────
        "user.created" | "user.updated" => {
            let id_str = event.data.get("user_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let full_name = event.data.get("full_name").and_then(|v| v.as_str()).unwrap_or("Unknown");
                let email = event.data.get("email").and_then(|v| v.as_str()).unwrap_or("");
                sqlx::query(
                    r#"
                    INSERT INTO users (id, tenant_id, full_name, email, updated_at)
                    VALUES ($1, $2, $3, $4, NOW())
                    ON CONFLICT (id) DO UPDATE
                    SET full_name = EXCLUDED.full_name,
                        email = EXCLUDED.email,
                        updated_at = EXCLUDED.updated_at
                    "#,
                )
                .bind(id).bind(tenant_id).bind(full_name).bind(email)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid user_id, skipping");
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
                    "#,
                )
                .bind(user_id).bind(tenant_id).bind(team).bind(available)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid user_id for agent, skipping");
            }
        }

        // ── user-management: customer.created / customer.updated ──────────────
        "customer.created" | "customer.updated" => {
            let id_str = event.data.get("id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let name = event.data.get("name").or_else(|| event.data.get("full_name")).and_then(|v| v.as_str()).unwrap_or("Unknown");
                let email = event.data.get("email").and_then(|v| v.as_str()).unwrap_or("");
                let credit_limit = event.data.get("credit_limit").and_then(|v| v.as_i64()).unwrap_or(0);
                let total_spent = event.data.get("total_spent").and_then(|v| v.as_i64()).unwrap_or(0);
                sqlx::query(
                    r#"
                    INSERT INTO customers (id, tenant_id, name, email, credit_limit, total_spent, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6, NOW())
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        email = EXCLUDED.email,
                        credit_limit = EXCLUDED.credit_limit,
                        total_spent = EXCLUDED.total_spent,
                        updated_at = EXCLUDED.updated_at
                    "#,
                )
                .bind(id).bind(tenant_id).bind(name).bind(email).bind(credit_limit).bind(total_spent)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid id, skipping");
            }
        }

        // ── order-service: all order lifecycle events ─────────────────────────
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
                let user_id = event.data.get("user_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok());
                let status = event.event_type.strip_prefix("order.").unwrap_or("pending");
                let qty = event.data.get("quantity").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let product_id = event.data.get("product_id").and_then(|v| v.as_str()).unwrap_or("null");
                let supplier_id = event.data.get("supplier_id").and_then(|v| v.as_str()).unwrap_or("null");
                let items = serde_json::json!([{
                    "product_id": product_id,
                    "supplier_id": supplier_id,
                    "quantity": qty
                }]);
                sqlx::query(
                    r#"
                    INSERT INTO orders (id, tenant_id, user_id, items, qty, status, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6, NOW())
                    ON CONFLICT (id) DO UPDATE
                    SET status = EXCLUDED.status,
                        items = EXCLUDED.items,
                        qty = EXCLUDED.qty,
                        updated_at = EXCLUDED.updated_at
                    "#,
                )
                .bind(id).bind(tenant_id).bind(user_id).bind(items).bind(qty).bind(status)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid order_id, skipping");
            }
        }

        // ── product-catalog: product.created / product.updated ────────────────
        "product.created" | "product.updated" => {
            let id_str = event.data.get("product_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let Ok(id) = Uuid::parse_str(id_str) {
                let name = event.data.get("name").and_then(|v| v.as_str()).unwrap_or("Unknown");
                let supplier_id = event.data.get("supplier_id").and_then(|v| v.as_str()).and_then(|s| Uuid::parse_str(s).ok());
                let price = event.data.get("price").and_then(|v| v.as_f64()).unwrap_or(0.0);
                let sku = event.data.get("sku").and_then(|v| v.as_str()).map(|s| s.to_string()).unwrap_or_else(|| id.to_string());
                let category_name = event.data.get("category").and_then(|v| v.as_str());
                sqlx::query(
                    r#"
                    INSERT INTO products (id, tenant_id, supplier_id, sku, name, price, category_name, updated_at)
                    VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
                    ON CONFLICT (id) DO UPDATE
                    SET name = EXCLUDED.name,
                        price = EXCLUDED.price,
                        supplier_id = EXCLUDED.supplier_id,
                        category_name = EXCLUDED.category_name,
                        updated_at = EXCLUDED.updated_at
                    "#,
                )
                .bind(id).bind(tenant_id).bind(supplier_id).bind(sku).bind(name).bind(price).bind(category_name)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid product_id, skipping");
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
                    "#,
                )
                .bind(id).bind(tenant_id).bind(name)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid category id, skipping");
            }
        }

        // ── inventory-service: inventory.updated ──────────────────────────────
        "inventory.updated" => {
            let supplier_id_str = event.data.get("supplier_id").and_then(|v| v.as_str()).unwrap_or_default();
            let product_id_str = event.data.get("product_id").and_then(|v| v.as_str()).unwrap_or_default();
            if let (Ok(supplier_id), Ok(product_id)) = (Uuid::parse_str(supplier_id_str), Uuid::parse_str(product_id_str)) {
                let qty_on_hand = event.data.get("new_quantity")
                    .or_else(|| event.data.get("quantity"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0) as i32;
                sqlx::query(
                    r#"
                    INSERT INTO supplier_inventory (tenant_id, supplier_id, product_id, qty_on_hand, updated_at)
                    VALUES ($1, $2, $3, $4, NOW())
                    ON CONFLICT (supplier_id, product_id) DO UPDATE
                    SET qty_on_hand = EXCLUDED.qty_on_hand,
                        updated_at = EXCLUDED.updated_at
                    "#,
                )
                .bind(tenant_id).bind(supplier_id).bind(product_id).bind(qty_on_hand)
                .execute(pool).await?;
            } else {
                warn!(event_type = %event.event_type, "process_advanced_analytics: missing/invalid supplier_id or product_id, skipping");
            }
        }
        _ => {}
    }

    Ok(())
}


/// Runs insert -> (redis counters + advanced analytics only if newly inserted).
/// Both consumers should call this, and only this, so they can never drift.
pub async fn process_event(
    pool: &PgPool,
    redis_client: &web::Data<redis::Client>,
    event: &Event,
) -> (Result<bool, sqlx::Error>, redis::RedisResult<i64>, Result<(), sqlx::Error>) {
    let db_res = insert_event(pool, event).await;

    let is_new = matches!(db_res, Ok(true));

    let redis_res = if is_new {
        update_redis(&event.data, redis_client).await
    } else {
        Ok(0)
    };

    let advanced_res = if is_new {
        process_advanced_analytics(pool, event).await
    } else {
        Ok(())
    };

    (db_res, redis_res, advanced_res)
}