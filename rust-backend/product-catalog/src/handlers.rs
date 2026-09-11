use crate::db::ProductRepo;
use crate::models::{
    BulkCreateRequest, CreateProductRequest, ProductEvent, RegisterProductAssetRequest,
    SignAssetUploadRequest, UpdateProductRequest, SignedUploadResponse,
};
use crate::rabbit_pub::publish_example_event;
use crate::redis_pub::RedisPublisher;
use crate::storage::StorageProvider;
use actix_web::{HttpResponse, Responder, web};
use platform::db_router::DynamicPoolRouter;
use platform::tenant::TenantContext;
use redis::AsyncCommands;
use std::collections::HashMap;
use uuid::Uuid;

async fn get_exchange_rate(
    redis_client: &redis::Client,
    currency: &str,
) -> f64 {
    if currency == "USD" {
        return 1.0;
    }
    let cache_key = format!("exchange_rate:{}", currency);
    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        if let Ok(rate_str) = conn.get::<_, String>(&cache_key).await {
            if let Ok(rate) = rate_str.parse::<f64>() {
                return rate;
            }
        }
    }
    1.0
}

fn apply_localization(product: &mut crate::models::Product, rate: f64, currency: &str) {
    let price_cents = (product.price * 100.0).round() as i64;
    let rate_scaled = (rate * 10_000.0).round() as i64;
    let localized_cents = (price_cents * rate_scaled) / 10_000;
    product.localized_price = Some(localized_cents as f64 / 100.0);
    product.currency = Some(currency.to_string());
}

/// Creates a product and emits best-effort integration events.
#[utoipa::path(
    post,
    path = "/products",
    request_body = CreateProductRequest,
    responses(
        (status = 201, description = "Product created successfully", body = Product),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn create_product(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    req: web::Json<CreateProductRequest>,
) -> impl Responder {
    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    // Phase 4: Validate custom metadata against Tenant schemas
    if let Some(metadata) = &req.metadata {
        use sqlx::Row;
        let fields_rows = sqlx::query::<sqlx::Postgres>(
            "SELECT entity_type, field_name, field_type, is_required FROM tenant_field_schemas WHERE tenant_id = $1 AND entity_type = 'product'"
        )
        .bind(tenant.tenant_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap_or_default();

        let schemas: Vec<platform::metadata::CustomFieldSchema> = fields_rows.into_iter().map(|row: sqlx::postgres::PgRow| {
            platform::metadata::CustomFieldSchema {
                entity_type: row.get("entity_type"),
                field_name: row.get("field_name"),
                field_type: row.get("field_type"),
                is_required: row.get("is_required"),
            }
        }).collect();

        if let Err(e) = platform::metadata::validate_metadata(metadata, &schemas) {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "validation_failed",
                "message": e.to_string()
            }));
        }
    }

    // ENFORCE PRICING TIER LIMITS: Max Products
    let current_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM products")
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));

    if current_count.0 >= tenant.tier.max_products() {
        return HttpResponse::PaymentRequired().json(serde_json::json!({
            "error": "tier_limit_reached",
            "message": format!("Your {} tier limits you to {} products. Please upgrade your plan to add more catalog items.", tenant.tier, tenant.tier.max_products())
        }));
    }

    match repo.create_product(&mut tx, &req).await {
        Ok(mut product) => {
            tx.commit().await.unwrap();
            let event = ProductEvent {
                tenant_id: tenant.tenant_id,
                event_type: "product.created".to_string(),
                product_id: product.product_id,
                supplier_id: product.supplier_id,
                price: Some(product.price),
                category: Some(product.category.clone()),
                name: Some(product.name.clone()),
                description: product.description.clone(),
                quantity: Some(product.quantity),
                low_stock_threshold: Some(product.low_stock_threshold),
                unit: Some(product.unit.clone()),
                quantity_change: None,
                ..Default::default()
            };
            redis_pub.publish_async("product.created", event.clone());
            if let Err(e) = publish_example_event(&event).await {
                eprintln!("Rabbit publish error (product.created): {:?}", e);
            }

            let cache_key = format!("products:supplier:{}", product.supplier_id);
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let _: redis::RedisResult<()> = conn.del(&cache_key).await;
            }

            let currency = tenant.currency.as_deref().unwrap_or("USD");
            let rate = get_exchange_rate(&redis_client, currency).await;
            apply_localization(&mut product, rate, currency);

            HttpResponse::Created().json(product)
        }
        Err(e) => {
            eprintln!("Create product DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to create product")
        }
    }
}

/// Returns all products for a supplier and emits view events.
#[utoipa::path(
    get,
    path = "/products/{supplier_id}",
    params(("supplier_id" = Uuid, Path, description = "Supplier UUID")),
    responses(
        (status = 200, description = "List of products by supplier", body = Vec<Product>),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_products_for_supplier(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<Uuid>,
) -> impl Responder {
    let supplier_id = path.into_inner();
    let cache_key = format!("products:supplier:{}", supplier_id);

    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        if let Ok(cached_json) = conn.get::<_, String>(&cache_key).await {
            if let Ok(items) = serde_json::from_str::<Vec<crate::models::Product>>(&cached_json) {
                return HttpResponse::Ok().json(&items);
            }
        }
    }

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo.get_by_supplier(&mut tx, supplier_id).await {
        Ok(mut items) => {
            let currency = tenant.currency.as_deref().unwrap_or("USD");
            let rate = get_exchange_rate(&redis_client, currency).await;

            for item in &mut items {
                apply_localization(item, rate, currency);
                
                let event = ProductEvent {
                    tenant_id: tenant.tenant_id,
                    event_type: "product.viewed".to_string(),
                    product_id: item.product_id,
                    supplier_id: item.supplier_id,
                    price: Some(item.price),
                    category: Some(item.category.clone()),
                    name: Some(item.name.clone()),
                    description: item.description.clone(),
                    quantity: Some(item.quantity),
                    low_stock_threshold: Some(item.low_stock_threshold),
                    unit: Some(item.unit.clone()),
                    quantity_change: None,
                    ..Default::default()
                };
                redis_pub.publish_async("product.viewed", event.clone());
            }

            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                if let Ok(json_str) = serde_json::to_string(&items) {
                    let _: redis::RedisResult<()> = conn.set_ex(&cache_key, json_str, 3600).await; // 1 hr TTL
                }
            }

            HttpResponse::Ok().json(&items)
        }
        Err(e) => {
            eprintln!("Get products DB error: {:?}", e);
            HttpResponse::InternalServerError().body("DB error")
        }
    }
}

/// Returns a single product by supplier and product id.
#[utoipa::path(
    get,
    path = "/products/{supplier_id}/{product_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID")
    ),
    responses(
        (status = 200, description = "Product details", body = Product),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_single_product(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<(Uuid, Uuid)>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    let mut conn_for_redis = redis_client.clone();
    
    match repo.get_one(&mut tx, supplier_id, product_id).await {
        Ok(mut p) => {
            let currency = tenant.currency.as_deref().unwrap_or("USD");
            let rate = get_exchange_rate(&conn_for_redis, currency).await;
            apply_localization(&mut p, rate, currency);
            HttpResponse::Ok().json(p)
        },
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("Not found"),
        Err(e) => {
            eprintln!("DB error: {:?}", e);
            HttpResponse::InternalServerError().body("DB error")
        }
    }
}

/// Updates a product and emits a product.updated event.
#[utoipa::path(
    put,
    path = "/products/{supplier_id}/{product_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID")
    ),
    request_body = UpdateProductRequest,
    responses(
        (status = 200, description = "Product updated successfully", body = Product),
        (status = 400, description = "Bad request"),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn update_product(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<(Uuid, Uuid)>,
    req: web::Json<UpdateProductRequest>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();
    let update_data = req.into_inner();

    if update_data.quantity.is_some() && update_data.quantity_change.is_some() {
        return HttpResponse::BadRequest()
            .body("Provide either quantity or quantity_change, not both");
    }

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    // Phase 4: Validate custom metadata against Tenant schemas
    if let Some(metadata) = &update_data.metadata {
        use sqlx::Row;
        let fields_rows = sqlx::query::<sqlx::Postgres>(
            "SELECT entity_type, field_name, field_type, is_required FROM tenant_field_schemas WHERE tenant_id = $1 AND entity_type = 'product'"
        )
        .bind(tenant.tenant_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap_or_default();

        let schemas: Vec<platform::metadata::CustomFieldSchema> = fields_rows.into_iter().map(|row: sqlx::postgres::PgRow| {
            platform::metadata::CustomFieldSchema {
                entity_type: row.get("entity_type"),
                field_name: row.get("field_name"),
                field_type: row.get("field_type"),
                is_required: row.get("is_required"),
            }
        }).collect();

        if let Err(e) = platform::metadata::validate_metadata(metadata, &schemas) {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "validation_failed",
                "message": e.to_string()
            }));
        }
    }

    match repo
        .update_product(&mut tx, supplier_id, product_id, &update_data)
        .await
    {
        Ok(mut p) => {
            tx.commit().await.unwrap();
            let event = ProductEvent {
                tenant_id: tenant.tenant_id,
                event_type: "product.updated".to_string(),
                product_id: p.product_id,
                supplier_id: p.supplier_id,
                name: Some(p.name.clone()),
                description: p.description.clone(),
                price: Some(p.price),
                category: Some(p.category.clone()),
                quantity: Some(p.quantity),
                low_stock_threshold: Some(p.low_stock_threshold),
                unit: Some(p.unit.clone()),
                quantity_change: update_data.quantity_change,
                available: Some(p.available),
                ..Default::default()
            };
            redis_pub.publish_async("product.updated", event.clone());

            let cache_key = format!("products:supplier:{}", supplier_id);
            if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
                let _: redis::RedisResult<()> = conn.del(&cache_key).await;
            }

            let currency = tenant.currency.as_deref().unwrap_or("USD");
            let rate = get_exchange_rate(&redis_client, currency).await;
            apply_localization(&mut p, rate, currency);

            HttpResponse::Ok().json(p)
        }
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("Not found"),
        Err(e) => {
            eprintln!("DB error updating product: {:?}", e);
            HttpResponse::InternalServerError().body("DB error")
        }
    }
}

/// Deletes a product, emits product.deleted, and invalidates cache.
#[utoipa::path(
    delete,
    path = "/products/{supplier_id}/{product_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID")
    ),
    responses(
        (status = 200, description = "Product deleted successfully"),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn delete_product(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    redis_client: web::Data<redis::Client>,
    path: web::Path<(Uuid, Uuid)>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo.delete_product(&mut tx, supplier_id, product_id).await {
        Ok(rows) if rows > 0 => {
            tx.commit().await.unwrap();
            let event = ProductEvent {
                tenant_id: tenant.tenant_id,
                event_type: "product.deleted".to_string(),
                product_id,
                supplier_id,
                ..Default::default()
            };
            redis_pub.publish_async("product.deleted", event.clone());

            let cache_key = format!("products:supplier:{}", supplier_id);
            match redis_client.get_multiplexed_async_connection().await {
                Ok(mut conn) => {
                    if let Err(e) = conn.del::<_, ()>(&cache_key).await {
                        eprintln!(
                            "Redis cache invalidation error (delete_product): supplier_id={}, cache_key={}, err={:?}",
                            supplier_id, cache_key, e
                        );
                    }
                }
                Err(e) => {
                    eprintln!(
                        "Redis connection error for cache invalidation (delete_product): supplier_id={}, cache_key={}, err={:?}",
                        supplier_id, cache_key, e
                    );
                }
            }

            HttpResponse::Ok().body("Product deleted successfully")
        }
        Ok(_) => HttpResponse::NotFound().body("Not found"),
        Err(e) => {
            eprintln!("DB error deleting product: {:?}", e);
            HttpResponse::InternalServerError().body("DB error")
        }
    }
}

/// Searches products by optional query parameters.
#[utoipa::path(
    get,
    path = "/products/search",
    params(
        ("category" = Option<String>, Query, description = "Category filter"),
        ("min_price" = Option<f64>, Query, description = "Minimum price"),
        ("max_price" = Option<f64>, Query, description = "Maximum price"),
        ("supplier_id" = Option<Uuid>, Query, description = "Supplier UUID"),
        ("product_id" = Option<Uuid>, Query, description = "Product UUID"),
        ("limit" = Option<i64>, Query, description = "Max results (1-200)"),
        ("offset" = Option<i64>, Query, description = "Pagination offset")
    ),
    responses(
        (status = 200, description = "Search results", body = Vec<Product>),
        (status = 400, description = "Invalid query parameters"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn search_products(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    query: web::Query<HashMap<String, String>>,
) -> impl Responder {
    let category = query.get("category").cloned();

    let min_price = match query.get("min_price") {
        Some(v) => match v.parse::<f64>() {
            Ok(parsed) => Some(parsed),
            Err(_) => return HttpResponse::BadRequest().body("Invalid min_price"),
        },
        None => None,
    };
    let max_price = match query.get("max_price") {
        Some(v) => match v.parse::<f64>() {
            Ok(parsed) => Some(parsed),
            Err(_) => return HttpResponse::BadRequest().body("Invalid max_price"),
        },
        None => None,
    };

    let supplier_id = match query.get("supplier_id") {
        Some(v) => match Uuid::parse_str(v) {
            Ok(id) => Some(id),
            Err(_) => return HttpResponse::BadRequest().body("Invalid supplier_id"),
        },
        None => None,
    };
    let product_id = match query.get("product_id") {
        Some(v) => match Uuid::parse_str(v) {
            Ok(id) => Some(id),
            Err(_) => return HttpResponse::BadRequest().body("Invalid product_id"),
        },
        None => None,
    };

    let limit = match query.get("limit") {
        Some(v) => match v.parse::<i64>() {
            Ok(parsed) => parsed,
            Err(_) => return HttpResponse::BadRequest().body("Invalid limit"),
        },
        None => 50,
    }
    .clamp(1, 200);
    let offset = match query.get("offset") {
        Some(v) => match v.parse::<i64>() {
            Ok(parsed) => parsed,
            Err(_) => return HttpResponse::BadRequest().body("Invalid offset"),
        },
        None => 0,
    }
    .max(0);

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo
        .search_products(
            &mut tx,
            category.clone(),
            min_price,
            max_price,
            product_id,
            supplier_id,
            limit,
            offset,
        )
        .await
    {
        Ok(rows) => {
            // Advanced Analytics: Emit a search event with query details
            let event = ProductEvent {
                tenant_id: tenant.tenant_id,
                event_type: "product.searched".to_string(),
                category,
                product_id: product_id.unwrap_or_default(),
                supplier_id: supplier_id.unwrap_or_default(),
                ..Default::default()
            };
            redis_pub.publish_async("product.searched", event);

            HttpResponse::Ok().json(rows)
        },
        Err(e) => {
            eprintln!("Search DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Search error")
        }
    }
}

/// Creates products in bulk and emits product.created events.
#[utoipa::path(
    post,
    path = "/products/bulk",
    request_body = BulkCreateRequest,
    responses(
        (status = 201, description = "Products created successfully", body = Vec<Product>),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn bulk_create(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    redis_pub: web::Data<RedisPublisher>,
    req: web::Json<BulkCreateRequest>,
) -> impl Responder {
    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo.bulk_create(&mut tx, &req.products).await {
        Ok(created) => {
            tx.commit().await.unwrap();
            for p in &created {
                let event = ProductEvent {
                    tenant_id: tenant.tenant_id,
                    event_type: "product.created".to_string(),
                    product_id: p.product_id,
                    supplier_id: p.supplier_id,
                    name: Some(p.name.clone()),
                    description: p.description.clone(),
                    category: Some(p.category.clone()),
                    price: Some(p.price),
                    quantity: Some(p.quantity),
                    low_stock_threshold: Some(p.low_stock_threshold),
                    unit: Some(p.unit.clone()),
                    quantity_change: None,
                    ..Default::default()
                };
                redis_pub.publish_async("product.created", event.clone());
            }
            HttpResponse::Created().json(created)
        }
        Err(e) => {
            eprintln!("Bulk create DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Bulk create failed")
        }
    }
}

/// Stores uploaded asset metadata for a product.
#[utoipa::path(
    post,
    path = "/products/{supplier_id}/{product_id}/assets",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID")
    ),
    request_body = RegisterProductAssetRequest,
    responses(
        (status = 201, description = "Asset registered", body = ProductAsset),
        (status = 404, description = "Product not found"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn register_product_asset(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    path: web::Path<(Uuid, Uuid)>,
    req: web::Json<RegisterProductAssetRequest>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo
        .register_product_asset(&mut tx, supplier_id, product_id, &req)
        .await
    {
        Ok(asset) => {
            tx.commit().await.unwrap();
            HttpResponse::Created().json(asset)
        }
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("Product not found"),
        Err(e) => {
            eprintln!("Register product asset DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to register product asset")
        }
    }
}

/// Lists stored asset metadata for a product.
#[utoipa::path(
    get,
    path = "/products/{supplier_id}/{product_id}/assets",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID")
    ),
    responses(
        (status = 200, description = "List of product assets", body = Vec<ProductAsset>),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn list_product_assets(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    path: web::Path<(Uuid, Uuid)>,
) -> impl Responder {
    let (supplier_id, product_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo.list_product_assets(&mut tx, supplier_id, product_id).await {
        Ok(assets) => HttpResponse::Ok().json(assets),
        Err(e) => {
            eprintln!("List product assets DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to list product assets")
        }
    }
}

/// Deletes product asset metadata by asset id.
#[utoipa::path(
    delete,
    path = "/products/{supplier_id}/{product_id}/assets/{asset_id}",
    params(
        ("supplier_id" = Uuid, Path, description = "Supplier UUID"),
        ("product_id" = Uuid, Path, description = "Product UUID"),
        ("asset_id" = Uuid, Path, description = "Asset UUID")
    ),
    responses(
        (status = 200, description = "Asset deleted"),
        (status = 404, description = "Asset not found"),
        (status = 500, description = "Database error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn delete_product_asset(
    tenant: web::ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    repo: web::Data<ProductRepo>,
    path: web::Path<(Uuid, Uuid, Uuid)>,
) -> impl Responder {
    let (supplier_id, product_id, asset_id) = path.into_inner();

    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    // --- Enforce Tier Limits ---
    let count: (i64,) = sqlx::query_as("SELECT count(*) FROM products WHERE tenant_id = ")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .unwrap_or((0,));
    if count.0 >= tenant.tier.max_products() {
        return HttpResponse::Forbidden().json(serde_json::json!({
            "error": format!("Product limit of {} reached for {} tier. Please upgrade your plan.", tenant.tier.max_products(), tenant.tier)
        }));
    }
    // ---------------------------


    match repo
        .delete_product_asset(&mut tx, supplier_id, product_id, asset_id)
        .await
    {
        Ok(0) => HttpResponse::NotFound().body("Asset not found"),
        Ok(_) => {
            tx.commit().await.unwrap();
            HttpResponse::Ok().body("Asset deleted")
        }
        Err(e) => {
            eprintln!("Delete product asset DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to delete product asset")
        }
    }
}

/// Generates signed Cloudinary upload parameters for direct client uploads.
#[utoipa::path(
    post,
    path = "/assets/cloudinary/sign-upload",
    request_body = SignAssetUploadRequest,
    responses(
        (status = 200, description = "Upload signature generated", body = SignedUploadResponse),
        (status = 400, description = "Invalid request"),
        (status = 500, description = "Internal error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn sign_cloudinary_upload(
    _tenant: web::ReqData<TenantContext>,
    _db_router: web::Data<DynamicPoolRouter>,
    storage: web::Data<std::sync::Arc<dyn StorageProvider>>,
    req: web::Json<SignAssetUploadRequest>,
) -> impl Responder {
    let folder = req
        .folder
        .clone()
        .unwrap_or_else(|| "b2b-saas/products".to_string());
    if !folder.starts_with("b2b-saas/products") || folder.contains("..") {
        return HttpResponse::BadRequest().body("Invalid folder");
    }
    if let Some(public_id) = &req.public_id {
        let valid = public_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '/');
        if !valid || public_id.contains("..") {
            return HttpResponse::BadRequest().body("Invalid public_id");
        }
    }

    match storage.sign_upload(&folder, req.public_id.as_deref()) {
        Ok(res) => HttpResponse::Ok().json(res),
        Err(err) => HttpResponse::InternalServerError().body(err),
    }
}





#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct CreateCategoryRequest {
    pub name: String,
}

#[derive(serde::Deserialize, serde::Serialize, Debug)]
pub struct UpdateCategoryRequest {
    pub name: String,
}

pub async fn create_category(
    tenant: web::ReqData<TenantContext>,
    redis_pub: web::Data<RedisPublisher>,
    req: web::Json<CreateCategoryRequest>,
) -> impl Responder {
    let category_id = Uuid::new_v4();
    // Publish the event so Analytics can sync it into the categories read-model
    redis_pub.publish_async(
        "category.created",
        serde_json::json!({
            "id": category_id,
            "tenant_id": tenant.tenant_id,
            "name": req.name,
        }),
    );
    HttpResponse::Created().json(serde_json::json!({
        "id": category_id,
        "name": req.name,
    }))
}

pub async fn update_category(
    tenant: web::ReqData<TenantContext>,
    path: web::Path<Uuid>,
    redis_pub: web::Data<RedisPublisher>,
    req: web::Json<UpdateCategoryRequest>,
) -> impl Responder {
    let category_id = path.into_inner();
    // Publish the event so Analytics can sync it into the categories read-model
    redis_pub.publish_async(
        "category.updated",
        serde_json::json!({
            "id": category_id,
            "tenant_id": tenant.tenant_id,
            "name": req.name,
        }),
    );
    HttpResponse::Ok().json(serde_json::json!({
        "id": category_id,
        "name": req.name,
    }))
}


pub async fn health() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().json(serde_json::json!({"status": "healthy"}))
}
