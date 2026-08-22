// src/redis_sub.rs
// Consumes product/order/payment workflow events from Redis Streams.

use actix_web::web::Data;
use platform::{metrics, streams};
use sqlx::PgPool;
use std::env;

use crate::db::InventoryRepo;
use crate::models::{ProductEvent, SupplierInventorySyncEvent, CreateInventoryRequest};
use crate::redis_pub::RedisPublisher;

mod events;
use events::{
    create_product_from_event, delete_product_from_event, finalize_order_after_payment,
    release_stock_from_order, reserve_stock_from_order, update_product_from_event,
};

const EVENTS: &[&str] = &[
    "product.created",
    "product.updated",
    "product.deleted",
    "order.created",
    "order.cancelled",
    "order.failed",
    "inventory.release_command",
    "payment.success",
    "payment.failed",
    "payment.cancelled",
];

const SUPPLIER_EVENTS: &[&str] = &[
    "supplier.inventory.synced"
];

pub async fn listen_to_redis_events(
    pool: PgPool,
    repo: Data<InventoryRepo>,
    redis_pub: Data<RedisPublisher>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let redis_url = env::var("REDIS_URL").map_err(|_| "REDIS_URL must be set in environment")?;
    
    // TASK 1: PRODUCT EVENTS
    let pool_1 = pool.clone();
    let repo_1 = repo.clone();
    let redis_pub_1 = redis_pub.clone();
    let redis_url_1 = redis_url.clone();
    let consumer_1 = env::var("CONSUMER_NAME").unwrap_or_else(|_| "inventory-1".to_string());

    tokio::spawn(async move {
        let _ = streams::consume_json::<ProductEvent, _, _>(
            &redis_url_1,
            "inventory-management",
            &consumer_1,
            EVENTS,
            move |envelope| {
                let pool = pool_1.clone();
                let repo = repo_1.clone();
                let redis_pub = redis_pub_1.clone();
                async move {
                    let event_type = envelope.event_type.clone();
                    let event = envelope.payload;

                    let tenant_id = envelope.tenant_id.or(event.tenant_id);
                    if tenant_id.is_none() || tenant_id == Some(uuid::Uuid::nil()) {
                        metrics::inc_event("inventory-management", &envelope.stream, &event_type, "tenant_mismatch");
                        return Ok(());
                    }

                    if let (Some(env_tid), Some(pay_tid)) = (envelope.tenant_id, event.tenant_id) {
                        if env_tid != pay_tid {
                            metrics::inc_event("inventory-management", &envelope.stream, &event_type, "tenant_mismatch");
                            return Ok(());
                        }
                    }

                    let result: Result<(), Box<dyn std::error::Error + Send + Sync>> = match event_type.as_str() {
                        "product.created" => create_product_from_event(&pool, event).await,
                        "product.updated" => update_product_from_event(&pool, event).await,
                        "product.deleted" => delete_product_from_event(&pool, event).await,
                        "order.created" => reserve_stock_from_order(&pool, redis_pub, event).await,
                        "order.cancelled" | "order.failed" | "inventory.release_command" => {
                            release_stock_from_order(&pool, redis_pub, event).await
                        }
                        "payment.success" => {
                            finalize_order_after_payment(
                                &pool,
                                redis_pub,
                                repo,
                                event.supplier_id,
                                event,
                            )
                            .await
                        }
                        "payment.failed" | "payment.cancelled" => {
                            release_stock_from_order(&pool, redis_pub, event).await
                        }
                        _ => Ok(()),
                    };

                    metrics::inc_event(
                        "inventory-management",
                        &envelope.stream,
                        &event_type,
                        if result.is_ok() { "ok" } else { "error" },
                    );
                    if let Err(e) = result {
                        eprintln!("inventory stream handler failed for {event_type}: {e:?}");
                        return Err(e);
                    }
                    Ok(())
                }
            },
        ).await;
    });

    // TASK 2: SUPPLIER INVENTORY BATCH SYNC
    let pool_2 = pool.clone();
    let redis_url_2 = redis_url.clone();
    let consumer_2 = format!("{}-batch", env::var("CONSUMER_NAME").unwrap_or_else(|_| "inventory-1".to_string()));

    tokio::spawn(async move {
        let _ = streams::consume_json::<SupplierInventorySyncEvent, _, _>(
            &redis_url_2,
            "inventory-management-batch",
            &consumer_2,
            SUPPLIER_EVENTS,
            move |envelope| {
                let pool = pool_2.clone();
                async move {
                    let event_type = envelope.event_type.clone();
                    let payload = envelope.payload;

                    if event_type == "supplier.inventory.synced" {
                        println!("Processing batch inventory sync for supplier {}", payload.supplier_id);
                        
                        let mut tx = pool.begin().await?;
                        for item in payload.items {
                            let req = CreateInventoryRequest {
                                supplier_id: payload.supplier_id,
                                product_id: item.product_id,
                                quantity: item.quantity,
                                is_dropship: false,
                                sync_strategy: payload.sync_type.clone(),
                                name: item.sku.clone(),
                                description: serde_json::Value::String("Batch synced item".to_string()),
                                price: (item.price as f64) / 100.0,
                                category: "Uncategorized".to_string(),
                                low_stock_threshold: 5,
                                unit: "unit".to_string(),
                            };
                            
                            // Upsert the stock
                            let _ = InventoryRepo::create_inventory_item(&mut *tx, &req).await;
                        }
                        tx.commit().await?;
                        println!("Successfully synced batch inventory");
                    }
                    Ok(())
                }
            }
        ).await;
    });

    // Keep the main listening task alive
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(60)).await;
    }
}
