#![allow(unused)]

use actix_web::{web, HttpResponse};
use chrono::{DateTime, Datelike, Duration, Utc};
use platform::errors::AppError;
use platform::tenant::TenantContext;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{PgPool, Postgres, QueryBuilder, Row};
use std::collections::HashMap;
use std::fmt::Write as FmtWrite;
use std::sync::OnceLock;
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::cache::CacheService;
use crate::generated_models::*;
use crate::handlers::missing_models::*;
use crate::handlers::AIService;
use crate::models::*;

const EMBEDDING_DIMENSION: usize = 384;
const MAX_SEARCH_LIMIT: i32 = 100;
const CACHE_TTL_SECONDS: u64 = 3600;

/// Shared bounded, tenant-scoped cache for ML/intelligence engines (replaces throwaway CacheService::new()).
fn engine_cache() -> &'static CacheService {
    static CACHE: OnceLock<CacheService> = OnceLock::new();
    CACHE.get_or_init(CacheService::new)
}

#[utoipa::path(
    post,
    path = "/api/v1/ai/search/semantic",
    request_body = AiSemanticSearchRequest,
    responses(
        (status = 200, description = "Semantic search results", body = AiSemanticSearchResponse),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn ai_semantic_search(
    req: web::Json<AiSemanticSearchRequest>,
    db: web::Data<PgPool>,
    ai_service: web::Data<AIService>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;
    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;
 
    if req.query.trim().is_empty() {
        return Err(AppError::BadRequest("query cannot be empty".to_string()));
    }
 
    let start_time = std::time::Instant::now();
    let limit = req.limit.unwrap_or(20).min(MAX_SEARCH_LIMIT);
    let min_score = req.min_score.unwrap_or(0.3);
    let include_metadata = req.include_metadata.unwrap_or(false);
 
    // UPGRADE: Cache key includes EVERY input that affects the result set
    let cache_key = {
        let mut hasher = Sha256::new();
        hasher.update(tenant_id.to_string());
        hasher.update(&req.query);
        hasher.update(limit.to_string());
        hasher.update(min_score.to_string());
        hasher.update(include_metadata.to_string());
        hasher.update(req.category.as_deref().unwrap_or(""));
        if let Some(filters) = &req.filters {
            let mut pairs: Vec<_> = filters.iter().collect();
            pairs.sort();
            for (k, v) in pairs {
                hasher.update(k);
                hasher.update(v);
            }
        }
        format!("semantic_search:{:x}", hasher.finalize())
    };
 
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiSemanticSearchResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }
 
    let embedding = ai_service.get_embedding(tenant_id, &req.query).await?;
    let vector_str = format!(
        "[{}]",
        embedding.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(",")
    );
 
    let mut query = String::from(
        r#"
        SELECT 
            p.id as product_id,
            p.name,
            p.price,
            p.image_url,
            p.category_id,
            c.name as category_name,
            (1 - (e.embedding <=> $1::vector)) as score,
            p.metadata
        FROM ai_search_embeddings e
        JOIN products p ON p.id = e.product_id AND p.tenant_id = e.tenant_id AND p.tenant_id = $2
        LEFT JOIN categories c ON c.id = p.category_id AND c.tenant_id = $2
        WHERE e.tenant_id = $2
            AND p.tenant_id = $2
            AND (1 - (e.embedding <=> $1::vector)) >= $3
            AND p.deleted_at IS NULL
        "#,
    );
 
    let mut params: Vec<String> = Vec::new();
    let mut idx = 4;
 
    if let Some(category) = &req.category {
        query.push_str(&format!(" AND c.name = ${}", idx));
        params.push(category.clone());
        idx += 1;
    }
    if let Some(filters) = &req.filters {
        for (key, value) in filters {
            if ["brand", "color", "size", "material", "type"].contains(&key.as_str()) {
                query.push_str(&format!(" AND p.metadata->>'{}' = ${}", key, idx));
                params.push(value.clone());
                idx += 1;
            }
        }
    }
    query.push_str(&format!(" ORDER BY e.embedding <=> $1::vector LIMIT ${}", idx));
    params.push(limit.to_string());
 
    let mut query_builder = sqlx::query(&query)
        .bind(&vector_str)
        .bind(tenant_id)
        .bind(min_score);
    for param in params {
        query_builder = query_builder.bind(param);
    }
 
    let rows = query_builder
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;
 
    let results: Vec<AiSemanticSearchResult> = rows
        .iter()
        .map(|r| {
            let id: Uuid = r.get("product_id");
            let name: String = r.get("name");
            let price: Option<i64> = r.get("price");
            let image_url: Option<String> = r.get("image_url");
            let category: Option<String> = r.get("category_name");
            let score: f64 = r.get("score");
            let metadata: Option<serde_json::Value> = if include_metadata {
                r.get("metadata")
            } else {
                None
            };
            AiSemanticSearchResult {
                product_id: id.to_string(),
                name,
                score,
                category,
                price: price.map(|p| p as f64),
                image_url,
                metadata,
            }
        })
        .collect();
 
    let total = results.len() as i64;
    let execution_time = start_time.elapsed().as_millis() as i64;
 
    let response = AiSemanticSearchResponse {
        results,
        total,
        query: req.query.clone(),
        model_version: "all-MiniLM-L6-v2".to_string(),
        execution_time_ms: execution_time,
        cached: false,
    };
 
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, CACHE_TTL_SECONDS).await;
    }
 
    // UPGRADE: Logging is best-effort, decoupled
    let log_tenant_id = tenant_id;
    let log_query = req.query.clone();
    let log_pool = db.get_ref().clone();
    tokio::spawn(async move {
        if let Err(e) = sqlx::query(
            r#"
            INSERT INTO ai_search_queries (
                tenant_id, raw_query, result_count, execution_time_ms, created_at
            ) VALUES ($1, $2, $3, $4, $5)
            "#,
        )
        .bind(log_tenant_id)
        .bind(&log_query)
        .bind(total)
        .bind(execution_time)
        .bind(Utc::now())
        .execute(&log_pool)
        .await
        {
            error!("failed to log search query: {}", e);
        }
    });
 
    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}



#[utoipa::path(
    post,
    path = "/api/v1/ai/pricing/dynamic",
    request_body = AiGetDynamicPriceRequest,
    responses(
        (status = 200, description = "Dynamic price result", body = AiGetDynamicPriceResponse),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn ai_get_dynamic_price(
    req: web::Json<AiGetDynamicPriceRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;
 
    let product_id = Uuid::parse_str(&req.product_id)
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;
 
    let customer_id = req
        .customer_id
        .as_ref()
        .map(|id| Uuid::parse_str(id))
        .transpose()
        .map_err(|_| AppError::BadRequest("Invalid customer_id UUID".to_string()))?;
 
    // Reject nonsensical inputs explicitly
    if let Some(q) = req.quantity {
        if q <= 0 {
            return Err(AppError::BadRequest("quantity must be positive".to_string()));
        }
    }
    if let Some(ds) = req.demand_score {
        if !(0.0..=1.0).contains(&ds) {
            return Err(AppError::BadRequest("demand_score must be in [0,1]".to_string()));
        }
    }
 
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;
 
    // UPGRADE: Cache key includes ALL pricing inputs
    let cache_key = format!(
        "dynamic_price:{}:{}:{:?}:ds={:?}:cp={:?}:season={:?}:seg={:?}:qty={:?}",
        tenant_id,
        product_id,
        customer_id,
        req.demand_score,
        req.competitive_price.map(|v| (v * 100.0).round() as i64),
        req.seasonality_factor,
        req.customer_segment,
        req.quantity,
    );
 
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiGetDynamicPriceResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }
 
    // UPGRADE: Only fetch what's needed
    let product = sqlx::query(
        r#"
        SELECT price, cost
        FROM products
        WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL
        "#,
    )
    .bind(tenant_id)
    .bind(product_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;
 
    let base_price: i64 = product.get("price");
    let cost: i64 = product.get("cost");
 
    if base_price <= 0 {
        return Err(AppError::BadRequest("Product has invalid base price".to_string()));
    }
    if cost < 0 {
        return Err(AppError::BadRequest("Product has invalid cost".to_string()));
    }
 
    let base_price_f = base_price as f64;
    let cost_f = cost as f64;
 
    let demand = sqlx::query(
        r#"
        SELECT
            COALESCE(SUM(oi.qty) FILTER (WHERE o.created_at > NOW() - INTERVAL '7 days'), 0) as demand_7d,
            COALESCE(SUM(oi.qty) FILTER (WHERE o.created_at > NOW() - INTERVAL '30 days'), 0) as demand_30d,
            COALESCE(AVG(oi.unit_price) FILTER (WHERE o.created_at > NOW() - INTERVAL '30 days'), $1)::float8 as avg_selling_price
        FROM order_items oi
        JOIN orders o ON o.id = oi.order_id
        WHERE o.tenant_id = $2 AND oi.product_id = $3 AND o.status::text IN ('completed', 'delivered', 'confirmed')
        "#,
    )
    .bind(base_price_f)
    .bind(tenant_id)
    .bind(product_id)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    let demand_7d: i64 = demand.get("demand_7d");
    let demand_30d: i64 = demand.get("demand_30d");
    let avg_selling_price: f64 = demand.get("avg_selling_price");
 
    let inventory = sqlx::query(
        r#"
        SELECT qty_on_hand AS stock, 0 AS reserved
        FROM supplier_inventory
        WHERE tenant_id = $1 AND product_id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(product_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    let stock = inventory.as_ref().map(|r| r.get::<i32, _>("stock")).unwrap_or(0) as f64;
    let reserved = inventory.as_ref().map(|r| r.get::<i32, _>("reserved")).unwrap_or(0) as f64;
    let available = (stock - reserved).max(0.0);
 
    let demand_trend = if demand_30d > 0 {
        (demand_7d as f64 / demand_30d as f64).clamp(0.5, 2.0)
    } else {
        1.0
    };
 
    let demand_score = req.demand_score.unwrap_or(0.5);
    let competitive_price = req.competitive_price.unwrap_or(avg_selling_price);
    let competitive_ratio = if competitive_price > 0.0 {
        base_price_f / competitive_price
    } else {
        1.0
    };
 
    let seasonality = req.seasonality_factor.unwrap_or(1.0).clamp(0.5, 2.0);
 
    let segment_multiplier = match req.customer_segment.as_deref() {
        Some("premium") => 1.15,
        Some("enterprise") => 1.10,
        Some("wholesale") => 0.90,
        _ => 1.0,
    };
 
    let quantity = req.quantity.unwrap_or(1);
    let quantity_discount = if quantity > 1000 {
        0.85
    } else if quantity > 500 {
        0.90
    } else if quantity > 100 {
        0.95
    } else {
        1.0
    };
 
    let mut price = base_price_f;
    price *= demand_trend;
    price *= 1.0 + (demand_score - 0.5) * 0.3;
    price *= seasonality;
    price *= 1.0 + (1.0 - competitive_ratio) * 0.2;
 
    let inventory_factor = if available < 10.0 {
        1.0 + (10.0 - available) * 0.02
    } else {
        1.0
    };
    price *= inventory_factor;
    price *= segment_multiplier;
    price *= quantity_discount;
 
    let min_price = cost_f * 1.1;
    let max_price = base_price_f * 1.5;
    let final_price = (price.max(min_price).min(max_price) * 100.0).round() / 100.0;
 
    let strategy = if final_price > base_price_f * 1.2 {
        "premium_pricing"
    } else if final_price < base_price_f * 0.85 {
        "promotional_pricing"
    } else if competitive_ratio > 1.1 {
        "competitive_pricing"
    } else {
        "dynamic_pricing"
    };
 
    let factors = vec![
        PricingFactor { name: "base_price".to_string(), value: base_price_f, impact: (final_price / base_price_f - 1.0).abs(), weight: 0.3 },
        PricingFactor { name: "demand_trend".to_string(), value: demand_trend, impact: (demand_trend - 1.0).abs(), weight: 0.25 },
        PricingFactor { name: "seasonality".to_string(), value: seasonality, impact: (seasonality - 1.0).abs(), weight: 0.15 },
        PricingFactor { name: "inventory_level".to_string(), value: available, impact: (inventory_factor - 1.0).abs(), weight: 0.1 },
        PricingFactor { name: "competitive_ratio".to_string(), value: competitive_ratio, impact: (competitive_ratio - 1.0).abs(), weight: 0.1 },
    ];
 
    let confidence = if demand_30d > 100 {
        0.95
    } else if demand_30d > 50 {
        0.85
    } else if demand_30d > 10 {
        0.70
    } else {
        0.50
    };
 
    let now = Utc::now();
    let response = AiGetDynamicPriceResponse {
        product_id: req.product_id.clone(),
        recommended_price: final_price,
        original_price: base_price_f,
        price_range_min: final_price * 0.9,
        price_range_max: final_price * 1.1,
        confidence,
        pricing_strategy: strategy.to_string(),
        factors_considered: factors,
        model_version: "v2.0_dynamic_pricing".to_string(),
        generated_at: now,
        cached: false,
    };
 
    // UPGRADE: Always INSERT for audit trail, never UPSERT pricing
    sqlx::query(
        r#"
        INSERT INTO ai_pricing_recommendations (
            tenant_id, product_id, customer_id, recommended_price, price_min, price_max,
            confidence, pricing_strategy, model_version, factors_considered, generated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        "#,
    )
    .bind(tenant_id)
    .bind(product_id)
    .bind(customer_id)
    .bind(response.recommended_price)
    .bind(response.price_range_min)
    .bind(response.price_range_max)
    .bind(response.confidence)
    .bind(&response.pricing_strategy)
    .bind(&response.model_version)
    .bind(serde_json::to_value(&response.factors_considered).unwrap_or_default())
    .bind(response.generated_at)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 600).await;
    }
 
    info!(
        product_id = %product_id,
        recommended_price = response.recommended_price,
        original_price = response.original_price,
        "dynamic price calculated"
    );
 
    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}



#[utoipa::path(
    post,
    path = "/api/v1/ai/inventory/forecast",
    request_body = AiGetInventoryForecastRequest,
    responses(
        (status = 200, description = "Inventory forecast", body = AiGetInventoryForecastResponse),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn ai_get_inventory_forecast(
    req: web::Json<AiGetInventoryForecastRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;
 
    let sku = &req.sku;
    let horizon = req.horizon_days.unwrap_or(30).clamp(1, 365);
    let confidence_level = req.confidence_level.unwrap_or(0.95);
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;
 
    let cache_key = format!("inv_forecast:{}_{}_{}", tenant_id, sku, horizon);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiGetInventoryForecastResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }
 
    let product_id = req.product_id.as_ref().and_then(|id| Uuid::parse_str(id).ok());
    
    let product_data = if let Some(pid) = product_id {
        sqlx::query(
            r#"
            SELECT id, name, price, cost_price AS cost
            FROM products
            WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL
            "#,
        )
        .bind(tenant_id)
        .bind(pid)
        .fetch_optional(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?
    } else {
        sqlx::query(
            r#"
            SELECT p.id, p.name, p.price, p.cost_price AS cost
            FROM products p
            JOIN supplier_inventory si ON si.product_id = p.id AND si.tenant_id = p.tenant_id
            WHERE p.tenant_id = $1 AND p.sku = $2
            "#,
        )
        .bind(tenant_id)
        .bind(sku)
        .fetch_optional(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?
    };
 
    // UPGRADE 1: Guarded window function with COALESCE
    let velocity = sqlx::query(
        r#"
        SELECT 
            COALESCE(SUM(oi.qty) FILTER (WHERE o.created_at > NOW() - INTERVAL '7 days'), 0) as sales_7d,
            COALESCE(SUM(oi.qty) FILTER (WHERE o.created_at > NOW() - INTERVAL '30 days'), 0) as sales_30d,
            COALESCE(SUM(oi.qty) FILTER (WHERE o.created_at > NOW() - INTERVAL '90 days'), 0) as sales_90d,
            COALESCE(
                (
                    SELECT AVG(EXTRACT(DAY FROM (sub.created_at - lag_time)))
                    FROM (
                        SELECT o_sub.created_at, LAG(o_sub.created_at) OVER (ORDER BY o_sub.created_at) as lag_time
                        FROM orders o_sub
                        JOIN order_items oi_sub ON oi_sub.order_id = o_sub.id
                        WHERE o_sub.tenant_id = $1 AND (oi_sub.sku = $2 OR oi_sub.product_id = (SELECT id FROM products WHERE tenant_id = $1 AND sku = $2 LIMIT 1))
                        AND o_sub.status::text IN ('completed', 'delivered', 'confirmed')
                    ) sub
                    WHERE lag_time IS NOT NULL
                ), 
                7.0
            )::float8 as avg_days_between_orders
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 
            AND (oi.sku = $2 OR oi.product_id = (SELECT id FROM products WHERE tenant_id = $1 AND sku = $2 LIMIT 1))
            AND o.status::text IN ('completed', 'delivered', 'confirmed')
        "#,
    )
    .bind(tenant_id)
    .bind(sku)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    let sales_7d: i64 = velocity.get("sales_7d");
    let sales_30d: i64 = velocity.get("sales_30d");
    let sales_90d: i64 = velocity.get("sales_90d");
    let avg_days_between: f64 = velocity.get("avg_days_between_orders");
 
    let daily_demand_7d = sales_7d as f64 / 7.0;
    let daily_demand_30d = sales_30d as f64 / 30.0;
    let daily_demand_90d = sales_90d as f64 / 90.0;
 
    let weighted_demand = (daily_demand_7d * 0.5) + (daily_demand_30d * 0.3) + (daily_demand_90d * 0.2);
    let daily_demand = weighted_demand.max(0.01);
 
    let forecasted_demand = daily_demand * horizon as f64;
    let std_dev = if sales_30d > 0 {
        ((sales_30d as f64 / 30.0) * 0.3).sqrt()
    } else {
        1.0
    };
 
    let z_score = match confidence_level {
        c if (c - 0.90).abs() < 0.01 => 1.645,
        c if (c - 0.99).abs() < 0.01 => 2.576,
        _ => 1.96,
    };
 
    let margin = std_dev * z_score * (horizon as f64).sqrt();
    let lower = (forecasted_demand - margin).max(0.0);
    let upper = forecasted_demand + margin;
 
    let (reorder_point, safety_stock, lead_time_demand) = if req.include_reorder_points.unwrap_or(false) {
        let lead_time_days = avg_days_between.round().max(1.0);
        let lt_demand = daily_demand * lead_time_days;
        let s_stock = daily_demand * 2.0;
        (Some(lt_demand + s_stock), Some(s_stock), Some(lt_demand))
    } else {
        (None, None, None)
    };
 
    let current_inventory = sqlx::query(
        r#"
        SELECT si.qty_on_hand AS stock
        FROM supplier_inventory si
        JOIN products p ON p.id = si.product_id AND p.tenant_id = si.tenant_id
        WHERE si.tenant_id = $1 AND p.sku = $2
        "#,
    )
    .bind(tenant_id)
    .bind(sku)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    let current_stock = current_inventory
        .map(|r| r.get::<i32, _>("stock"))
        .unwrap_or(0) as f64;
 
    let days_of_inventory = if daily_demand > 0.0 {
        Some(current_stock / daily_demand)
    } else {
        None
    };
 
    let now = Utc::now();
    let response = AiGetInventoryForecastResponse {
        sku: sku.clone(),
        product_id: product_data.as_ref().map(|r| {
            let id: Uuid = r.get("id");
            id.to_string()
        }),
        forecasted_demand: forecasted_demand.round(),
        confidence_interval: vec![lower.round(), upper.round()],
        reorder_point: reorder_point.map(|v| v.round()),
        safety_stock: safety_stock.map(|v| v.round()),
        lead_time_demand: lead_time_demand.map(|v| v.round()),
        days_of_inventory,
        model_version: "v2.0_inventory_forecast".to_string(),
        generated_at: now,
        cached: false,
    };
 
    // UPGRADE 3: UPSERT to prevent unique constraint crashes
    sqlx::query(
        r#"
        INSERT INTO ai_inventory_forecasts (
            tenant_id, sku, forecasted_demand, confidence_lower, confidence_upper,
            confidence_level, horizon_days, generated_at, model_version
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ON CONFLICT (tenant_id, sku, horizon_days)
        DO UPDATE SET
            forecasted_demand = EXCLUDED.forecasted_demand,
            confidence_lower = EXCLUDED.confidence_lower,
            confidence_upper = EXCLUDED.confidence_upper,
            confidence_level = EXCLUDED.confidence_level,
            generated_at = EXCLUDED.generated_at,
            model_version = EXCLUDED.model_version
        "#,
    )
    .bind(tenant_id)
    .bind(sku)
    .bind(response.forecasted_demand.round() as i32)
    .bind(lower)
    .bind(upper)
    .bind(confidence_level)
    .bind(horizon as i32)
    .bind(response.generated_at)
    .bind(&response.model_version)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;
 
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await;
    }
 
    info!("Inventory forecast completed efficiently for SKU: {}", sku);
 
    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}


#[utoipa::path(
    post,
    path = "/api/v1/ai/fraud/evaluate",
    request_body = AiEvaluateFraudRiskRequest,
    responses(
        (status = 200, description = "Fraud risk evaluated", body = AiEvaluateFraudRiskResponse)
    )
)]
pub async fn ai_evaluate_fraud_risk(
    req: web::Json<AiEvaluateFraudRiskRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let order_id = Uuid::parse_str(&req.order_id)
        .map_err(|_| AppError::BadRequest("Invalid order_id UUID".to_string()))?;

    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Check Redis Cache (5-minute TTL for active order processing)
    let cache_key = format!("fraud_risk:{}_{}", tenant_id, order_id);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiEvaluateFraudRiskResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Fetch Order Data using connection pool directly
    let order = sqlx::query(
        r#"
        SELECT 
            o.id as order_id,
            o.customer_id,
            o.total_amount,
            o.currency,
            o.status,
            o.created_at,
            o.payment_method,
            o.shipping_country,
            o.shipping_city,
            o.billing_country,
            o.billing_city,
            c.email,
            c.phone,
            c.created_at as customer_since,
            c.verification_status,
            COUNT(DISTINCT oi.product_id) as unique_products,
            SUM(oi.qty) as total_quantity
        FROM orders o
        JOIN customers c ON c.id = o.customer_id AND c.tenant_id = o.tenant_id
        LEFT JOIN order_items oi ON oi.order_id = o.id
        WHERE o.id = $1 AND o.tenant_id = $2
        GROUP BY o.id, o.customer_id, c.email, c.phone, c.created_at, c.verification_status
        "#
    )
    .bind(order_id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Order not found".to_string()))?;

    let customer_id: Uuid = order.get("customer_id");
    let total_amount: i64 = order.get("total_amount");
    let shipping_country: String = order.get("shipping_country");
    let billing_country: String = order.get("billing_country");
    let customer_since: DateTime<Utc> = order.get("customer_since");
    let verification_status: String = order.get("verification_status");

    // 3. Fetch Customer History Metrics
    let history = sqlx::query(
        r#"
        SELECT 
            COUNT(*) as total_orders,
            COALESCE(AVG(o.total_amount), 0) as avg_order_value,
            COALESCE(SUM(o.total_amount), 0) as total_spent,
            COUNT(DISTINCT o.id) FILTER (WHERE o.status::text = 'cancelled') as cancelled_orders,
            COUNT(DISTINCT o.payment_method) as payment_methods_used,
            MIN(o.created_at) as first_order_date,
            COUNT(id) FILTER (WHERE o.created_at > NOW() - INTERVAL '1 hour') as orders_last_hour,
            COUNT(id) FILTER (WHERE o.created_at > NOW() - INTERVAL '24 hours') as orders_last_day
        FROM orders o
        WHERE o.customer_id = $1 AND o.tenant_id = $2
        "#
    )
    .bind(customer_id)
    .bind(tenant_id)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let total_orders: i64 = history.get("total_orders");
    let avg_order_value: f64 = history.get("avg_order_value");
    let cancelled_orders: i64 = history.get("cancelled_orders");
    let payment_methods_used: i64 = history.get("payment_methods_used");
    let orders_last_hour: i64 = history.get("orders_last_hour");
    let orders_last_day: i64 = history.get("orders_last_day");
    let first_order_date: Option<DateTime<Utc>> = history.get("first_order_date");

    // 4. Calculate Fraud Score Rules
    let mut score: f64 = 0.0;
    let mut risk_factors = Vec::new();

    // Factor 1: Order amount anomaly
    let amount_ratio = if avg_order_value > 0.0 {
        total_amount as f64 / avg_order_value
    } else {
        0.0
    };

    if amount_ratio > 5.0 {
        score += 0.3;
        risk_factors.push(FraudRiskFactor {
            factor: "unusually_high_amount".to_string(),
            severity: 0.7,
            description: format!("Order amount (${:.2}) is {:.1}x higher than average (${:.2})", total_amount as f64 / 100.0, amount_ratio, avg_order_value / 100.0),
            recommendation: "Verify with customer and request additional documentation".to_string(),
        });
    } else if amount_ratio > 3.0 {
        score += 0.15;
    }

    // Factor 2: Velocity check
    if orders_last_hour > 3 {
        score += 0.25;
        risk_factors.push(FraudRiskFactor {
            factor: "high_order_velocity".to_string(),
            severity: 0.8,
            description: format!("{} orders in the last hour", orders_last_hour),
            recommendation: "Apply rate limiting and flag for manual review".to_string(),
        });
    } else if orders_last_day > 5 {
        score += 0.15;
    }

    // Factor 3: Account age
    let account_age_days = (Utc::now() - customer_since).num_days();
    if account_age_days < 1 {
        score += 0.2;
        risk_factors.push(FraudRiskFactor {
            factor: "new_account".to_string(),
            severity: 0.6,
            description: "Account is less than 24 hours old".to_string(),
            recommendation: "Require additional verification for new accounts".to_string(),
        });
    } else if account_age_days < 7 {
        score += 0.1;
    }

    // Factor 4: Cancellation patterns
    let cancellation_rate = if total_orders > 0 {
        cancelled_orders as f64 / total_orders as f64
    } else {
        0.0
    };

    if cancellation_rate > 0.3 {
        score += 0.2;
        risk_factors.push(FraudRiskFactor {
            factor: "high_cancellation_rate".to_string(),
            severity: 0.5,
            description: format!("{:.1}% cancellation rate across {} orders", cancellation_rate * 100.0, total_orders),
            recommendation: "Review customer history and order patterns".to_string(),
        });
    }

    // Factor 5: Multiple payment methods
    if payment_methods_used > 5 {
        score += 0.1;
        risk_factors.push(FraudRiskFactor {
            factor: "multiple_payment_methods".to_string(),
            severity: 0.4,
            description: format!("Customer has used {} different payment methods", payment_methods_used),
            recommendation: "Verify payment method ownership".to_string(),
        });
    }

    // Factor 6: Billing/shipping mismatch
    if shipping_country != billing_country {
        score += 0.15;
        risk_factors.push(FraudRiskFactor {
            factor: "billing_shipping_mismatch".to_string(),
            severity: 0.5,
            description: format!("Shipping to {} but billing from {}", shipping_country, billing_country),
            recommendation: "Verify shipping address with customer".to_string(),
        });
    }

    // Factor 7: Verification status
    if verification_status != "verified" {
        score += 0.1;
    }

    // Factor 8: High velocity new customer
    if let Some(first_order) = first_order_date {
        if total_orders > 5 && first_order > Utc::now() - Duration::days(30) {
            score += 0.15;
            risk_factors.push(FraudRiskFactor {
                factor: "high_velocity_new_customer".to_string(),
                severity: 0.5,
                description: format!("{} orders in first 30 days", total_orders),
                recommendation: "Monitor for abuse patterns".to_string(),
            });
        }
    }

    let fraud_score = score.clamp(0.0, 0.99);
    let risk_level = match fraud_score {
        s if s >= 0.8 => "critical",
        s if s >= 0.5 => "high",
        s if s >= 0.2 => "medium",
        _ => "low",
    };

    // 5. Generate Recommendations (Allocation-safe check)
    let mut recommendations = Vec::new();
    for factor in &risk_factors {
        if !recommendations.contains(&factor.recommendation) {
            recommendations.push(factor.recommendation.clone());
        }
    }

    if recommendations.is_empty() {
        recommendations.push("Order appears legitimate".to_string());
        recommendations.push("Continue processing normally".to_string());
    }

    let now = Utc::now();
    let response = AiEvaluateFraudRiskResponse {
        order_id: req.order_id.clone(),
        fraud_score,
        risk_level: risk_level.to_string(),
        confidence: 0.92,
        risk_factors,
        model_version: "v2.0_fraud_detection".to_string(),
        recommendations,
        investigation_needed: fraud_score > 0.4,
        generated_at: now,
        cached: false,
    };

    // 6. Store Result Safely (UPGRADE 2: UPSERT to prevent unique constraint crashes)
    sqlx::query(
        r#"
        INSERT INTO ai_fraud_scores (
            tenant_id, order_id, fraud_score, risk_level,
            risk_factors, confidence, model_version, investigation_needed,
            recommendations, generated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
        ON CONFLICT (tenant_id, order_id)
        DO UPDATE SET
            fraud_score = EXCLUDED.fraud_score,
            risk_level = EXCLUDED.risk_level,
            risk_factors = EXCLUDED.risk_factors,
            confidence = EXCLUDED.confidence,
            model_version = EXCLUDED.model_version,
            investigation_needed = EXCLUDED.investigation_needed,
            recommendations = EXCLUDED.recommendations,
            generated_at = EXCLUDED.generated_at
        "#
    )
    .bind(tenant_id)
    .bind(order_id)
    .bind(response.fraud_score)
    .bind(&response.risk_level)
    .bind(serde_json::to_value(&response.risk_factors).unwrap_or_default())
    .bind(response.confidence)
    .bind(&response.model_version)
    .bind(response.investigation_needed)
    .bind(serde_json::to_value(&response.recommendations).unwrap_or_default())
    .bind(response.generated_at)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // 7. Store Cache (5-minute TTL)
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 300).await;
    }

    info!("Fraud evaluation completed efficiently for order {}: score={:.2}, level={}", order_id, fraud_score, risk_level);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}


#[utoipa::path(
    post,
    path = "/api/v1/ai/demand/forecast",
    request_body = AiGetDemandForecastRequest,
    responses(
        (status = 200, description = "Demand forecast generated", body = AiGetDemandForecastResponse)
    )
)]
pub async fn ai_get_demand_forecast(
    req: web::Json<AiGetDemandForecastRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let category_id = req
        .category_id
        .as_deref()
        .ok_or_else(|| AppError::BadRequest("Missing category_id".to_string()))
        .and_then(|id| Uuid::parse_str(id).map_err(|_| AppError::BadRequest("Invalid category_id UUID".to_string())))?;

    let product_id = req
        .product_id
        .as_ref()
        .map(|id| Uuid::parse_str(id))
        .transpose()
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;

    let horizon = req.horizon_days.unwrap_or(30).clamp(1, 365);
    let _granularity = req.granularity.clone().unwrap_or_else(|| "day".to_string());
    let confidence_level = req.confidence_level.unwrap_or(0.95);
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Check Redis Cache
    let cache_key = format!("demand_forecast:{}_{}_{}_{}", tenant_id, category_id, horizon, confidence_level);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiGetDemandForecastResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    let days: i32 = 90;

    // UPGRADE 1: Fixed SQL Interval Injection using `make_interval(days => $3)`
    let rows = if let Some(pid) = product_id {
        sqlx::query(
            r#"
            SELECT 
                DATE_TRUNC('day', o.created_at) as date,
                COUNT(DISTINCT o.id) as order_count,
                SUM(oi.qty) as total_quantity,
                SUM(oi.qty * oi.unit_price) as total_revenue
            FROM orders o
            JOIN order_items oi ON oi.order_id = o.id
            WHERE o.tenant_id = $1 
                AND oi.product_id = $2
                AND o.status::text IN ('completed', 'delivered', 'confirmed')
                AND o.created_at > NOW() - make_interval(days => $3)
            GROUP BY date
            ORDER BY date ASC
            "#
        )
        .bind(tenant_id)
        .bind(pid)
        .bind(days)
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?
    } else {
        sqlx::query(
            r#"
            SELECT 
                DATE_TRUNC('day', o.created_at) as date,
                COUNT(DISTINCT o.id) as order_count,
                SUM(oi.qty) as total_quantity,
                SUM(oi.qty * oi.unit_price) as total_revenue
            FROM orders o
            JOIN order_items oi ON oi.order_id = o.id
            JOIN products p ON p.id = oi.product_id AND p.tenant_id = o.tenant_id
            WHERE o.tenant_id = $1 
                AND p.category_id = $2
                AND o.status::text IN ('completed', 'delivered', 'confirmed')
                AND o.created_at > NOW() - make_interval(days => $3)
            GROUP BY date
            ORDER BY date ASC
            "#
        )
        .bind(tenant_id)
        .bind(category_id)
        .bind(days)
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?
    };

    // 2. Calculate Seasonality safely
    let seasonality = if !rows.is_empty() {
        let mut day_pattern: HashMap<u32, i64> = HashMap::new();
        for row in &rows {
            let date: DateTime<Utc> = row.get("date");
            let dow = date.weekday().num_days_from_monday();
            let value: i64 = row.get("total_quantity");
            *day_pattern.entry(dow).or_insert(0) += value;
        }
        let total: i64 = day_pattern.values().sum();
        let avg = if !day_pattern.is_empty() {
            total as f64 / day_pattern.len() as f64
        } else {
            1.0
        };

        let current_dow = Utc::now().weekday().num_days_from_monday();
        let current_avg = *day_pattern.get(&current_dow).unwrap_or(&0) as f64;
        if avg > 0.0 {
            (current_avg / avg).clamp(0.5, 2.0) // Bound seasonality factor
        } else {
            1.0
        }
    } else {
        1.0
    };

    // 3. Calculate Trend
    let values: Vec<i64> = rows.iter().map(|r| r.get("total_quantity")).collect();
    let trend = if values.len() > 1 {
        let first = *values.first().unwrap_or(&0) as f64;
        let last = *values.last().unwrap_or(&0) as f64;
        (last - first) / values.len() as f64
    } else {
        0.0
    };

    // 4. Calculate Forecast Projections
    let avg_sales = if !values.is_empty() {
        values.iter().sum::<i64>() as f64 / values.len() as f64
    } else {
        0.0
    };

    let projected = (avg_sales * seasonality * (1.0 + (trend / avg_sales.max(1.0)) * horizon as f64)).max(1.0);

    // 5. Confidence Interval Calculations (UPGRADE 2: Panic-free variance check)
    let variance = if values.len() > 1 {
        let mean = avg_sales;
        let var = values
            .iter()
            .map(|v| (*v as f64 - mean).powi(2))
            .sum::<f64>()
            / (values.len() - 1) as f64;
        var.sqrt()
    } else {
        avg_sales * 0.1
    };

    let z = match confidence_level {
        c if (c - 0.90).abs() < 0.01 => 1.645,
        c if (c - 0.99).abs() < 0.01 => 2.576,
        _ => 1.96, // Default to 95%
    };

    let margin = variance * z * (horizon as f64).sqrt();
    let lower = (projected - margin).max(0.0);
    let upper = projected + margin;

    // 6. Trend Direction & Growth Rate
    let trend_direction = if trend > 0.5 {
        "upward".to_string()
    } else if trend < -0.5 {
        "downward".to_string()
    } else {
        "stable".to_string()
    };

    let growth_rate = if avg_sales > 0.0 {
        (trend / avg_sales).clamp(-1.0, 10.0)
    } else {
        0.0
    };

    let now = Utc::now();
    let response = AiGetDemandForecastResponse {
        category_id,
        projected_sales: projected.round(),
        confidence_interval_lower: lower.round(),
        confidence_interval_upper: upper.round(),
        confidence: confidence_level,
        seasonality_factor: seasonality,
        trend_direction,
        growth_rate,
        model_version: "v2.0_demand_forecast".to_string(),
        historical_data: if req.include_history.unwrap_or(false) {
            Some(
                rows.iter()
                    .map(|r| HistoricalPoint {
                        date: r.get("date"),
                        value: r.get::<i64, _>("total_quantity") as f64,
                        revenue: Some(r.get::<i64, _>("total_revenue") as f64),
                    })
                    .collect(),
            )
        } else {
            None
        },
        generated_at: now,
        cached: false,
    };

    // 7. Store Forecast Record (Using connection pool directly without transaction locks)
    sqlx::query(
        r#"
        INSERT INTO ai_demand_forecasts (
            tenant_id, category_id, product_id, projected_volume, confidence_lower,
            confidence_upper, confidence, seasonality_factor, trend_direction,
            growth_rate, model_version, generated_at
        ) VALUES ($1, $2, $3, $4::float8::numeric, $5, $6, $7, $8, $9, $10, $11, $12)
        "#,
    )
    .bind(tenant_id)
    .bind(category_id)
    .bind(product_id)
    .bind(response.projected_sales)
    .bind(response.confidence_interval_lower)
    .bind(response.confidence_interval_upper)
    .bind(response.confidence)
    .bind(response.seasonality_factor)
    .bind(&response.trend_direction)
    .bind(response.growth_rate)
    .bind(&response.model_version)
    .bind(response.generated_at)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // 8. Cache response for 1 hour
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await;
    }

    info!("Demand forecast completed efficiently for category {}: {:.0} units", category_id, response.projected_sales);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    post,
    path = "/api/v1/ai/churn/risk",
    request_body = AiGetChurnRiskRequest,
    responses(
        (status = 200, description = "Churn risk evaluated", body = AiGetChurnRiskResponse)
    )
)]
pub async fn ai_get_churn_risk(
    req: web::Json<AiGetChurnRiskRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let company_id = Uuid::parse_str(&req.company_id)
        .map_err(|_| AppError::BadRequest("Invalid company_id UUID".to_string()))?;

    let time_window = req.time_window_days.unwrap_or(30);
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Check Redis Cache
    let cache_key = format!("churn_risk:{}_{}_{}", tenant_id, company_id, time_window);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiGetChurnRiskResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Fetch metrics using the connection pool directly (No transaction locking)
    // UPGRADE 1 & 3: Optimized native FILTER blocks and safe timestamp retrieval
    let metrics = sqlx::query(
        r#"
        SELECT 
            COUNT(DISTINCT o.id) as order_count,
            COUNT(DISTINCT DATE_TRUNC('month', o.created_at)) as active_months,
            COALESCE(AVG(o.total_amount), 0) as avg_order_value,
            COALESCE(SUM(o.total_amount), 0)::float8 as total_revenue,
            MIN(o.created_at) as first_order,
            MAX(o.created_at) as last_order,
            COALESCE(EXTRACT(EPOCH FROM (NOW() - MAX(o.created_at))) / 86400.0, 999.0) as days_since_last_order,
            COUNT(DISTINCT oi.product_id) as product_count,
            COALESCE(AVG(o.rating), 0) as avg_rating,
            COUNT(id) FILTER (WHERE status::text = 'cancelled') as cancelled_orders,
            COUNT(id) FILTER (WHERE status::text IN ('completed', 'delivered', 'confirmed')) as completed_orders,
            COALESCE(SUM(total_amount) FILTER (WHERE created_at > NOW() - INTERVAL '7 days'), 0) as revenue_last_7d,
            COALESCE(SUM(total_amount) FILTER (WHERE created_at > NOW() - INTERVAL '30 days'), 0) as revenue_last_30d,
            COALESCE(SUM(total_amount) FILTER (WHERE created_at > NOW() - INTERVAL '90 days'), 0) as revenue_last_90d,
            COUNT(DISTINCT oi.product_id) FILTER (WHERE o.created_at > NOW() - INTERVAL '30 days') as products_last_30d
        FROM orders o
        LEFT JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND o.customer_id = $2
            AND o.created_at > NOW() - INTERVAL '1 year'
        "#
    )
    .bind(tenant_id)
    .bind(company_id)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let order_count: i64 = metrics.get("order_count");
    let active_months: i64 = metrics.get("active_months");
    let avg_order_value: f64 = metrics.get("avg_order_value");
    let days_since_last_order: f64 = metrics.get("days_since_last_order");
    let avg_rating: f64 = metrics.get("avg_rating");
    let cancelled_orders: i64 = metrics.get("cancelled_orders");
    let completed_orders: i64 = metrics.get("completed_orders");
    let revenue_last_30d: i64 = metrics.get("revenue_last_30d");
    let revenue_last_90d: i64 = metrics.get("revenue_last_90d");
    let products_last_30d: i64 = metrics.get("products_last_30d");

    // 3. Calculate Churn Probability
    let mut probability: f64 = 0.05;

    if days_since_last_order > 90.0 {
        probability += 0.55;
    } else if days_since_last_order > 60.0 {
        probability += 0.35;
    } else if days_since_last_order > 30.0 {
        probability += 0.15;
    }

    if order_count < 3 && active_months > 6 {
        probability += 0.15;
    }
    if order_count == 0 {
        probability += 0.3;
    }

    let revenue_30d_vs_90d = if revenue_last_90d > 0 {
        revenue_last_30d as f64 / revenue_last_90d as f64
    } else {
        0.0
    };

    if revenue_30d_vs_90d < 0.3 {
        probability += 0.2;
    } else if revenue_30d_vs_90d < 0.5 {
        probability += 0.1;
    }

    if products_last_30d == 0 && order_count > 3 {
        probability += 0.1;
    }

    if avg_rating < 3.0 && avg_rating > 0.0 {
        probability += 0.15;
    } else if avg_rating < 3.5 && avg_rating > 0.0 {
        probability += 0.08;
    }

    let cancellation_rate = if completed_orders + cancelled_orders > 0 {
        cancelled_orders as f64 / (completed_orders + cancelled_orders) as f64
    } else {
        0.0
    };

    if cancellation_rate > 0.4 {
        probability += 0.25;
    } else if cancellation_rate > 0.2 {
        probability += 0.1;
    }

    let avg_order_30d = if revenue_last_30d > 0 && products_last_30d > 0 {
        revenue_last_30d as f64 / products_last_30d as f64
    } else {
        0.0
    };

    if avg_order_30d > 0.0 && avg_order_30d < avg_order_value * 0.5 {
        probability += 0.1;
    }

    let churn_probability = probability.clamp(0.05, 0.95);

    // 4. Identify Risk Factors
    let mut risk_factors = Vec::new();
    if days_since_last_order > 30.0 {
        risk_factors.push(ChurnRiskFactor {
            factor: "inactivity".to_string(),
            impact: 0.4,
            description: format!("No orders in {} days", days_since_last_order.round()),
            action_items: vec![
                "Send re-engagement campaign".to_string(),
                "Offer time-limited discount".to_string(),
                "Request feedback on service".to_string(),
            ],
        });
    }

    if order_count < 3 && active_months > 6 {
        risk_factors.push(ChurnRiskFactor {
            factor: "low_engagement".to_string(),
            impact: 0.3,
            description: format!("Only {} orders in {} months", order_count, active_months),
            action_items: vec![
                "Improve customer engagement".to_string(),
                "Send personalized offers".to_string(),
                "Implement loyalty program".to_string(),
            ],
        });
    }

    if revenue_30d_vs_90d < 0.5 {
        risk_factors.push(ChurnRiskFactor {
            factor: "revenue_decline".to_string(),
            impact: 0.5,
            description: format!("{:.1}% decline in spending", (1.0 - revenue_30d_vs_90d) * 100.0),
            action_items: vec![
                "Analyze spending patterns".to_string(),
                "Targeted upselling campaigns".to_string(),
                "Review product pricing".to_string(),
            ],
        });
    }

    if avg_rating < 3.5 && avg_rating > 0.0 {
        risk_factors.push(ChurnRiskFactor {
            factor: "low_satisfaction".to_string(),
            impact: 0.45,
            description: format!("Average rating of {:.1}/5", avg_rating),
            action_items: vec![
                "Send satisfaction survey".to_string(),
                "Address negative feedback".to_string(),
                "Improve product quality".to_string(),
            ],
        });
    }

    if cancellation_rate > 0.15 {
        risk_factors.push(ChurnRiskFactor {
            factor: "high_cancellation".to_string(),
            impact: 0.35,
            description: format!("{:.1}% cancellation rate", cancellation_rate * 100.0),
            action_items: vec![
                "Review order fulfillment".to_string(),
                "Improve delivery experience".to_string(),
                "Offer order tracking".to_string(),
            ],
        });
    }

    let risk_level = match churn_probability {
        p if p >= 0.8 => "critical",
        p if p >= 0.6 => "high",
        p if p >= 0.3 => "medium",
        _ => "low",
    };

    // 5. Generate Recommendations (Allocation-free deduplication)
    let mut recommendations = Vec::new();
    for factor in &risk_factors {
        for action in &factor.action_items {
            if !recommendations.contains(action) {
                recommendations.push(action.clone());
            }
        }
    }

    if recommendations.is_empty() {
        recommendations.push("Customer is healthy - maintain current engagement".to_string());
    }

    let now = Utc::now();
    let response = AiGetChurnRiskResponse {
        company_id: company_id.to_string(),
        churn_probability,
        risk_level: risk_level.to_string(),
        risk_factors,
        confidence: 0.88,
        model_version: "v2.0_churn_prediction".to_string(),
        recommendations,
        generated_at: now,
        cached: false,
    };

    // 6. Store prediction safely (UPGRADE 4: UPSERT to avoid race conditions)
    sqlx::query(
        r#"
        INSERT INTO ai_churn_predictions (
            tenant_id, company_id, churn_probability, risk_level,
            risk_factors, confidence, model_version, recommendations,
            generated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        ON CONFLICT (tenant_id, company_id)
        DO UPDATE SET
            churn_probability = EXCLUDED.churn_probability,
            risk_level = EXCLUDED.risk_level,
            risk_factors = EXCLUDED.risk_factors,
            confidence = EXCLUDED.confidence,
            model_version = EXCLUDED.model_version,
            recommendations = EXCLUDED.recommendations,
            generated_at = EXCLUDED.generated_at
        "#
    )
    .bind(tenant_id)
    .bind(company_id)
    .bind(response.churn_probability)
    .bind(&response.risk_level)
    .bind(serde_json::to_value(&response.risk_factors).unwrap_or_default())
    .bind(response.confidence)
    .bind(&response.model_version)
    .bind(serde_json::to_value(&response.recommendations).unwrap_or_default())
    .bind(now)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // 7. Store Cache
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await;
    }

    info!("Churn risk prediction completed efficiently for company {}: {:.1}%", company_id, churn_probability * 100.0);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}
#[derive(Debug, Deserialize)]
struct CvQualityResponse {
    #[serde(default = "default_score")]
    quality_score: f64,
    #[serde(default)]
    issues: Vec<String>,
}

fn default_score() -> f64 { 0.5 }


#[utoipa::path(
    post,
    path = "/api/v1/ai/image/score",
    request_body = AiScoreImageQualityRequest,
    responses(
        (status = 200, description = "Image quality scored", body = AiScoreImageQualityResponse)
    )
)]
pub async fn ai_score_image_quality(
    req: web::Json<AiScoreImageQualityRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    // SSRF defense: reject internal/loopback/metadata/non-HTTPS image URLs before cache or CV call
    platform::net::validate_external_https_url(&req.image_url, false)
        .map_err(|e| AppError::BadRequest(format!("Invalid image_url: {}", e)))?;

    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Check Redis Cache
    let cache_key = format!("image_quality:{}_{}", tenant_id, req.image_url);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiScoreImageQualityResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Check PostgreSQL Cache (Freshness within 7 days)
    let existing = sqlx::query(
        r#"
        SELECT quality_score, issues, recommendations, model_version, generated_at
        FROM ai_image_scores
        WHERE tenant_id = $1 AND image_url = $2
        ORDER BY generated_at DESC
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .bind(&req.image_url)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if let Some(row) = existing {
        let generated_at: DateTime<Utc> = row.get("generated_at");
        if generated_at > Utc::now() - Duration::days(7) {
            let quality_score: f64 = row.get("quality_score");
            let issues_val: serde_json::Value = row.get("issues");
            let recs_val: serde_json::Value = row.get("recommendations");
            let model_version: String = row.get("model_version");

            let response = AiScoreImageQualityResponse {
                image_url: req.image_url.clone(),
                quality_score,
                issues: serde_json::from_value(issues_val).unwrap_or_default(),
                recommendations: serde_json::from_value(recs_val).unwrap_or_default(),
                model_version,
                generated_at,
                cached: true,
            };

            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 3. Call CV microservice safely OUTSIDE any database transaction
    let cv_endpoint = std::env::var("CV_ENDPOINT").unwrap_or_else(|_| "http://localhost:8001".to_string());
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|_| AppError::Internal)?;

    let payload = json!({
        "image_url": req.image_url,
        "image_type": req.image_type,
        "analysis_type": "quality"
    });

    let api_res = client
        .post(&format!("{}/analyze/image", cv_endpoint))
        .json(&payload)
        .send()
        .await
        .map_err(|e| {
            error!("CV Service unreachable: {}", e);
            AppError::Internal
        })?;

    if !api_res.status().is_success() {
        error!("CV Service error status: {}", api_res.status());
        return Err(AppError::Internal);
    }

    let cv_data: CvQualityResponse = api_res.json().await.map_err(|e| {
        error!("Failed to parse CV response: {}", e);
        AppError::Internal
    })?;

    let quality_score = cv_data.quality_score.clamp(0.0, 1.0);

    // 4. Map detected issues and construct suggestions
    let mut issues = Vec::new();
    if quality_score < 0.3 {
        issues.push(ImageIssue {
            issue_type: "very_low_quality".to_string(),
            severity: "critical".to_string(),
            description: "Image quality is very poor and may negatively impact user experience".to_string(),
            suggestion: "Replace with a higher quality image meeting minimum standards".to_string(),
        });
    } else if quality_score < 0.5 {
        issues.push(ImageIssue {
            issue_type: "low_quality".to_string(),
            severity: "high".to_string(),
            description: "Image quality is below recommended standards".to_string(),
            suggestion: "Consider uploading a higher resolution image".to_string(),
        });
    }

    for issue in &cv_data.issues {
        match issue.as_str() {
            "blurry" => issues.push(ImageIssue {
                issue_type: "blurry".to_string(),
                severity: "high".to_string(),
                description: "Image appears blurry or out of focus".to_string(),
                suggestion: "Replace with a sharp, well-focused image".to_string(),
            }),
            "low_resolution" => issues.push(ImageIssue {
                issue_type: "low_resolution".to_string(),
                severity: "medium".to_string(),
                description: "Image resolution is below recommended standards".to_string(),
                suggestion: "Upload an image with minimum 1024x1024 pixels".to_string(),
            }),
            "too_dark" | "dark" => issues.push(ImageIssue {
                issue_type: "dark".to_string(),
                severity: "medium".to_string(),
                description: "Image is too dark or poorly lit".to_string(),
                suggestion: "Use proper lighting when capturing images".to_string(),
            }),
            "overexposed" => issues.push(ImageIssue {
                issue_type: "overexposed".to_string(),
                severity: "medium".to_string(),
                description: "Image is overexposed or too bright".to_string(),
                suggestion: "Adjust exposure settings or use better lighting".to_string(),
            }),
            _ => {}
        }
    }

    // 5. Generate Recommendations (Allocation-free deduplication)
    let mut recommendations = Vec::new();
    for issue in &issues {
        if !recommendations.contains(&issue.suggestion) {
            recommendations.push(issue.suggestion.clone());
        }
    }

    if recommendations.is_empty() {
        recommendations.push("Image quality is acceptable".to_string());
        recommendations.push("No action needed".to_string());
    }

    let now = Utc::now();
    let response = AiScoreImageQualityResponse {
        image_url: req.image_url.clone(),
        quality_score,
        issues,
        recommendations,
        model_version: "cv-v2.0".to_string(),
        generated_at: now,
        cached: false,
    };

    // 6. Store Result (UPSERT to avoid race conditions and unique constraints)
    sqlx::query(
        r#"
        INSERT INTO ai_image_scores (
            tenant_id, image_url, quality_score, issues,
            recommendations, model_version, generated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7)
        ON CONFLICT (tenant_id, image_url) 
        DO UPDATE SET 
            quality_score = EXCLUDED.quality_score,
            issues = EXCLUDED.issues,
            recommendations = EXCLUDED.recommendations,
            model_version = EXCLUDED.model_version,
            generated_at = EXCLUDED.generated_at
        "#,
    )
    .bind(tenant_id)
    .bind(&req.image_url)
    .bind(response.quality_score)
    .bind(serde_json::to_value(&response.issues).unwrap_or_default())
    .bind(serde_json::to_value(&response.recommendations).unwrap_or_default())
    .bind(&response.model_version)
    .bind(response.generated_at)
    .execute(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // 7. Store Cache
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 86400).await; // 24 hours
    }

    info!("Image quality scoring completed efficiently for {}: {:.2}", req.image_url, quality_score);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}


#[utoipa::path(
    get,
    path = "/api/v1/ai/recommendations",
    responses(
        (status = 200, description = "Recommendations retrieved", body = AiGetRecommendationsResponse)
    )
)]
pub async fn ai_get_recommendations(
    req: web::Json<AiGetRecommendationsRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let product_id = Uuid::parse_str(&req.product_id)
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;

    let limit = req.limit.unwrap_or(10).clamp(1, 50);
    let strategy = req.strategy.clone().unwrap_or_else(|| "hybrid".to_string());

    // 1. Check Redis Cache
    let cache_key = format!("recommendations:{}_{}_{}_{}", tenant_id, product_id, limit, strategy);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<AiGetRecommendationsResponse>(&cached) {
            response.cached = true;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // UPGRADE 1: Use connection pool directly. No transactions needed for read-only analytics.
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 2. Fetch product details and feature vector concurrently or in a single optimized block
    let product_info = sqlx::query(
        r#"
        SELECT p.name, p.category_id, p.price, m.feature_vector
        FROM products p
        LEFT JOIN product_ml_features m ON m.product_id = p.id AND m.tenant_id = p.tenant_id
        WHERE p.tenant_id = $1 AND p.id = $2 AND p.deleted_at IS NULL
        "#
    )
    .bind(tenant_id)
    .bind(product_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    let category_id: Uuid = product_info.get("category_id");
    let feature_vector_opt: Option<String> = product_info.get("feature_vector");

    // UPGRADE 2 & 3: Clean vector formatting & Handling missing embeddings
    let mut recommendations = Vec::with_capacity(limit as usize);

    if let Some(vector_str) = feature_vector_opt {
        // Clean postgres array format `{0.1,0.2...}` into pgvector format `[0.1,0.2...]` efficiently
        let cleaned = vector_str.trim_matches(|c| c == '{' || c == '}');
        let mut pg_vector_str = String::with_capacity(cleaned.len() + 2);
        pg_vector_str.push('[');
        pg_vector_str.push_str(cleaned);
        pg_vector_str.push(']');

        // 3. Execute Hybrid Recommendation Query (Vector Similarity + Collaborative Filtering)
        let rows = sqlx::query(
            r#"
            WITH similarity AS (
                SELECT 
                    p.id as product_id,
                    p.name,
                    p.price,
                    p.image_url,
                    (1 - (e.embedding <=> $1::vector)) as similarity_score,
                    ROW_NUMBER() OVER (ORDER BY (1 - (e.embedding <=> $1::vector)) DESC) as rn
                FROM product_ml_features e
                JOIN products p ON p.id = e.product_id AND p.tenant_id = e.tenant_id
                WHERE e.tenant_id = $2
                    AND p.id != $3
                    AND (1 - (e.embedding <=> $1::vector)) > 0.3
                    AND p.deleted_at IS NULL
            ),
            collaborative AS (
                SELECT 
                    pi2.product_id,
                    COUNT(*) as interaction_count,
                    AVG(pi2.engagement_score) as avg_engagement
                FROM product_interactions pi
                JOIN product_interactions pi2 ON pi2.user_id = pi.user_id AND pi2.tenant_id = pi.tenant_id
                WHERE pi.product_id = $3
                    AND pi2.product_id != $3
                    AND pi.engagement_score > 0.5
                GROUP BY pi2.product_id
            )
            SELECT 
                s.product_id,
                s.name,
                s.price,
                s.image_url,
                COALESCE(
                    (s.similarity_score * 0.6 + COALESCE(c.avg_engagement, 0) * 0.4),
                    s.similarity_score
                ) as final_score
            FROM similarity s
            LEFT JOIN collaborative c ON c.product_id = s.product_id
            WHERE s.rn <= $4
            ORDER BY final_score DESC
            LIMIT $5
            "#
        )
        .bind(&pg_vector_str)
        .bind(tenant_id)
        .bind(product_id)
        .bind(limit * 3)
        .bind(limit)
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;

        for row in rows {
            let id: Uuid = row.get("product_id");
            let name: String = row.get("name");
            let price: i64 = row.get("price");
            let image_url: Option<String> = row.get("image_url");
            let score: f64 = row.get::<f64, _>("final_score").clamp(0.0, 1.0);

            let reason = if score > 0.8 {
                Some("Highly similar to this product".to_string())
            } else if score > 0.5 {
                Some("Customers also purchased this".to_string())
            } else {
                Some("Recommended for you".to_string())
            };

            recommendations.push(RecommendedProduct {
                product_id: id.to_string(),
                name,
                similarity_score: score,
                reason,
                price: Some(price as f64),
                image_url,
                metadata: Some(serde_json::json!({
                    "strategy": strategy,
                    "category_id": category_id,
                })),
            });
        }
    }

    // 4. Backfill with Popular Products if vector search returned insufficient results
    if recommendations.len() < (limit as usize) {
        let remaining = limit as usize - recommendations.len();
        let existing_ids: Vec<Uuid> = recommendations
            .iter()
            .filter_map(|r| Uuid::parse_str(&r.product_id).ok())
            .collect();

        let popular = sqlx::query(
            r#"
            SELECT 
                p.id, p.name, p.price, p.image_url,
                COUNT(DISTINCT o.id) as order_count
            FROM products p
            JOIN order_items oi ON oi.product_id = p.id
            JOIN orders o ON o.id = oi.order_id
            WHERE p.tenant_id = $1
                AND p.id != $2
                AND p.id != ANY($3)
                AND p.deleted_at IS NULL
            GROUP BY p.id
            ORDER BY order_count DESC
            LIMIT $4
            "#
        )
        .bind(tenant_id)
        .bind(product_id)
        .bind(&existing_ids)
        .bind(remaining as i32)
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;

        for row in popular {
            let id: Uuid = row.get("id");
            let name: String = row.get("name");
            let price: i64 = row.get("price");
            let image_url: Option<String> = row.get("image_url");

            recommendations.push(RecommendedProduct {
                product_id: id.to_string(),
                name,
                similarity_score: 0.3, // Baseline fallback score
                reason: Some("Popular with other customers".to_string()),
                price: Some(price as f64),
                image_url,
                metadata: Some(serde_json::json!({
                    "strategy": "popularity_fallback",
                    "category_id": category_id,
                })),
            });
        }
    }

    let confidence = if recommendations.is_empty() {
        0.0
    } else {
        (recommendations.iter().map(|r| r.similarity_score).sum::<f64>() / recommendations.len() as f64).clamp(0.0, 1.0)
    };

    let response = AiGetRecommendationsResponse {
        product_id: req.product_id.clone(),
        recommendations,
        confidence,
        model_version: "v2.0_hybrid".to_string(),
        strategy,
        generated_at: Utc::now(),
        cached: false,
    };

    // 5. Cache response for 1 hour
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await;
    }

    info!("Recommendations generated efficiently for product {}: {} items", product_id, response.recommendations.len());

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}

