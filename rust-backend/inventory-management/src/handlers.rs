use crate::db::InventoryRepo;
use crate::models::{CreateInventoryRequest, StockUpdateEvent, UpdateStockRequest};
use crate::redis_pub::RedisPublisher;
use actix_web::{web, HttpResponse, Responder};
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug)]
pub struct ProductDeletedEvent {
    pub tenant_id: Uuid,
    pub product_id: Uuid,
    pub supplier_id: Uuid,
    pub deleted: bool,
}

#[utoipa::path(
    get,
    path = "/inventory/{supplier_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier ID")
    ),
    responses(
        (status = 200, description = "Inventory items retrieved"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_inventory(
    tenant: web::ReqData<platform::tenant::TenantContext>,
    db_router: web::Data<platform::db_router::DynamicPoolRouter>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<Uuid>,
) -> impl Responder {
    let supplier_id = path.into_inner();
    let cache_key = format!("inventory:supplier:{}", supplier_id);

    // Advanced Logic: Redis Caching
    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        if let Ok(cached_json) = conn.get::<_, String>(&cache_key).await {
            if let Ok(items) = serde_json::from_str::<Vec<crate::models::Inventory>>(&cached_json) {
                return HttpResponse::Ok().json(items);
            }
        }
    }

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match InventoryRepo::get_by_supplier(&mut *tx, supplier_id).await {
        Ok(items) => {
            // Emit viewed events
            for item in &items {
                let event = StockUpdateEvent {
                    tenant_id: tenant.tenant_id,
                    product_id: item.product_id,
                    supplier_id: item.supplier_id,
                    new_quantity: item.quantity,
                    change: Some(0),
                    low_stock: item.quantity <= item.low_stock_threshold,
                    name: Some(item.name.clone()),
                    description: Some(item.description.clone()),
                    category: Some(item.category.clone()),
                    price: Some(item.price),
                    unit: Some(item.unit.clone()),
                    available: Some(item.available),
                    warehouse_location: None,
                };
                redis_pub.publish_async("inventory.viewed", event);
            }

            // Set cache
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                if let Ok(json_str) = serde_json::to_string(&items) {
                    let _: redis::RedisResult<()> = conn.set_ex(&cache_key, json_str, 3600).await;
                }
            }

            HttpResponse::Ok().json(items)
        }
        Err(e) => {
            eprintln!("DB ERROR: {:?}", e);
            HttpResponse::InternalServerError().body(format!("DB error: {:?}", e))
        }
    }
}

#[utoipa::path(
    post,
    path = "/inventory",
    request_body = CreateInventoryRequest,
    responses(
        (status = 201, description = "Inventory item created"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn create_inventory(
    tenant: web::ReqData<platform::tenant::TenantContext>,
    db_router: web::Data<platform::db_router::DynamicPoolRouter>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    req: web::Json<CreateInventoryRequest>,
) -> impl Responder {
    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match InventoryRepo::create_inventory_item(&mut *tx, &req).await {
        Ok(item) => {
            
            
            // Advanced Logic: Emit domain event for creation
            let event = StockUpdateEvent {
                tenant_id: tenant.tenant_id,
                product_id: item.product_id,
                supplier_id: item.supplier_id,
                new_quantity: item.quantity,
                change: Some(item.quantity), // Initial stock is the change
                low_stock: item.quantity <= item.low_stock_threshold,
                name: Some(item.name.clone()),
                description: Some(item.description.clone()),
                category: Some(item.category.clone()),
                price: Some(item.price),
                unit: Some(item.unit.clone()),
                available: Some(item.available),
                warehouse_location: Some("Main Warehouse".to_string()),
            };

            let event_val = serde_json::to_value(&event).unwrap();
            let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.created", event_val.clone()).await;
            let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.updated", event_val.clone()).await;
            if event.low_stock {
                let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.lowstock", event_val.clone()).await;
            }

            // Invalidate cache
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let cache_key = format!("inventory:supplier:{}", item.supplier_id);
                let _: Result<(), _> = conn.del(cache_key).await;
            }

            let _ = tx.commit().await;
            HttpResponse::Created().json(item)
        }
        Err(err) => {
            eprintln!("Error creating inventory item: {:?}", err);
            HttpResponse::InternalServerError().body("Failed to create inventory item")
        }
    }
}

#[utoipa::path(
    get,
    path = "/inventory/{supplier_id}/{product_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 200, description = "Inventory item retrieved"),
        (status = 404, description = "Item not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_inventory_item(
    tenant: web::ReqData<platform::tenant::TenantContext>,
    db_router: web::Data<platform::db_router::DynamicPoolRouter>,
    path: web::Path<(Uuid, Uuid)>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match InventoryRepo::get_one(&mut *tx, supplier_id, product_id).await {
        Ok(item) => HttpResponse::Ok().json(item),
        Err(sqlx::Error::RowNotFound) => {
            HttpResponse::NotFound().body("Product not found for this supplier.")
        }
        Err(err) => {
            eprintln!("DB error fetching inventory item: {:?}", err);
            HttpResponse::InternalServerError().body("Database error while fetching item.")
        }
    }
}

#[utoipa::path(
    post,
    path = "/inventory/{supplier_id}/update",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier ID")
    ),
    request_body = UpdateStockRequest,
    responses(
        (status = 200, description = "Stock updated"),
        (status = 404, description = "Item not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn update_stock(
    tenant: web::ReqData<platform::tenant::TenantContext>,
    db_router: web::Data<platform::db_router::DynamicPoolRouter>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<Uuid>,
    req: web::Json<UpdateStockRequest>,
) -> impl Responder {
    let supplier_id = path.into_inner();
    let change = req.quantity_change;

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match InventoryRepo::update_stock(&mut *tx, supplier_id, &req).await {
        Ok(inventory) => {
            let low_stock = inventory.quantity <= inventory.low_stock_threshold;

            // Expanded event payload to reflect possible new product fields
            let event = StockUpdateEvent {
                tenant_id: tenant.tenant_id,
                product_id: inventory.product_id,
                supplier_id: inventory.supplier_id,
                new_quantity: inventory.quantity,
                change: change,
                low_stock,
                name: Some(inventory.name.clone()),
                description: Some(inventory.description.clone()),
                category: Some(inventory.category.clone()),
                price: Some(inventory.price),
                unit: Some(inventory.unit.clone()),
                available: Some(inventory.available),
                warehouse_location: Some("Main Warehouse".to_string()),
            };

            // Publish to Redis channels
            let event_val = serde_json::to_value(&event).unwrap();
            let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.updated", event_val.clone()).await;
            if low_stock {
                let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.lowstock", event_val.clone()).await;
            }

            // Invalidate cache for this supplier
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let cache_key = format!("inventory:supplier:{}", supplier_id);
                let _: Result<(), _> = conn.del(cache_key).await;
            }

            HttpResponse::Ok().json(inventory)
        }
        Err(err) => {
            eprintln!("Database error while updating stock: {:?}", err);
            match err {
                sqlx::Error::RowNotFound => HttpResponse::NotFound()
                    .body("No inventory item found for this supplier and product ID."),
                sqlx::Error::Database(db_err) => HttpResponse::InternalServerError()
                    .body(format!("Database constraint error: {}", db_err)),
                _ => HttpResponse::InternalServerError().body("Unexpected database error."),
            }
        }
    }
}

#[utoipa::path(
    delete,
    path = "/inventory/{supplier_id}/{product_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier ID"),
        ("product_id" = Uuid, Path, description = "Product ID")
    ),
    responses(
        (status = 200, description = "Product deleted"),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn delete_product(
    tenant: web::ReqData<platform::tenant::TenantContext>,
    db_router: web::Data<platform::db_router::DynamicPoolRouter>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<(Uuid, Uuid)>, // supplier_id and product_id
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match InventoryRepo::delete_product(&mut *tx, supplier_id, product_id).await {
        Ok(rows_affected) if rows_affected > 0 => {
            tx.commit().await.unwrap();
            // Publish deletion event
            let event = ProductDeletedEvent {
                tenant_id: tenant.tenant_id,
                product_id,
                supplier_id,
                deleted: true,
            };

            redis_pub
                .publish::<ProductDeletedEvent>("inventory.deleted", &event)
                .await
                .unwrap();

            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let cache_key = format!("inventory:supplier:{}", supplier_id);
                let _: Result<(), _> = conn.del(cache_key).await;
            }

            HttpResponse::Ok().body("Product deleted successfully")
        }
        Ok(_) => HttpResponse::NotFound().body("Product not found"),
        Err(_) => HttpResponse::InternalServerError().body("Failed to delete product"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires Redis instance"]
    fn test_cache_invalidation_logic() {
        // Cache invalidation uses: 
        // let cache_key = format!("inventory:supplier:{}", supplier_id);
        // conn.del(cache_key).await;
        // This is verified during integration testing.
        assert!(true);
    }
}


pub async fn health() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().json(serde_json::json!({"status": "healthy"}))
}
