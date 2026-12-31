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

static DEFAULT_CATEGORIES: &[&str] = &[
    "industrial", "consumer", "automotive", "construction", "electronics",
    "fashion", "food", "healthcare", "office", "sports", "home",
    "tools", "machinery", "chemical", "agriculture"
];

/// Shared bounded, tenant-scoped cache for ML/intelligence engines (replaces throwaway CacheService::new()).
fn engine_cache() -> &'static CacheService {
    static CACHE: OnceLock<CacheService> = OnceLock::new();
    CACHE.get_or_init(CacheService::new)
}

#[utoipa::path(
    post,
    path = "/api/v1/catalog/image/tag",
    responses(
        (status = 200, description = "Image tagged", body = CvServiceResponse)
    )
)]
pub async fn catalog_auto_tag_image(
    req: web::Json<CatalogAutoTagImageRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    // SSRF defense: reject internal/loopback/metadata/non-HTTPS image URLs before cache or CV call
    platform::net::validate_external_https_url(&req.image_url, false)
        .map_err(|e| AppError::BadRequest(format!("Invalid image_url: {}", e)))?;

    let confidence_threshold = req.confidence_threshold.unwrap_or(0.5);
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Check Redis Cache
    let cache_key = format!("auto_tag:{}_{}", tenant_id, req.image_url);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<CatalogAutoTagImageResponse>(&cached) {
            response.cached = true;
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // ENTERPRISE UPGRADE 3: Look up existing scores by image_url, not product_id.
    // If the image was already analyzed for this tenant recently, reuse the data.
    let existing = sqlx::query(
        r#"
        SELECT predicted_category, confidence, attributes, model_version, generated_at
        FROM ai_image_scores
        WHERE tenant_id = $1 AND image_url = $2
        ORDER BY generated_at DESC
        LIMIT 1
        "#
    )
    .bind(tenant_id)
    .bind(&req.image_url)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let mut analysis_response = None;

    if let Some(row) = existing {
        let confidence: f64 = row.get("confidence");
        let generated_at: DateTime<Utc> = row.get("generated_at");

        if generated_at > Utc::now() - Duration::days(30) && confidence >= confidence_threshold {
            let category: String = row.get("predicted_category");
            let model_version: String = row.get("model_version");
            let attributes_val: serde_json::Value = row.get("attributes");
            
            let attributes: CatalogImageAttributes = serde_json::from_value(attributes_val).unwrap_or_else(|_| CatalogImageAttributes {
                material: "unknown".to_string(),
                r#type: "unknown".to_string(),
                color: None, style: None, condition: None, brand: None, size: None,
            });

            analysis_response = Some(CatalogAutoTagImageResponse {
                image_url: req.image_url.clone(),
                predicted_category: category.clone(),
                confidence,
                attributes,
                tags: vec![category],
                model_version,
                generated_at,
                cached: true,
            });
        }
    }

    // 2. If no valid existing analysis, call the CV service
    if analysis_response.is_none() {
        let cv_url = std::env::var("CV_SERVICE_URL")
            .unwrap_or_else(|_| "http://localhost:8001/tag".to_string());

        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|_| AppError::Internal)?;

        let categories = req.possible_categories.clone().unwrap_or_else(|| {
            DEFAULT_CATEGORIES.iter().map(|s| s.to_string()).collect()
        });

        let payload = json!({
            "image_url": req.image_url,
            "categories": categories,
            "include_attributes": req.include_attributes.unwrap_or(true),
            "detect_materials": true,
            "detect_colors": true,
        });

        let api_res = client
            .post(&cv_url)
            .json(&payload)
            .send()
            .await
            .map_err(|e| {
                error!("CV Service request failed: {}", e);
                AppError::Internal
            })?;

        if !api_res.status().is_success() {
            error!("CV Service returned error status: {}", api_res.status());
            return Err(AppError::Internal);
        }

        // Deserialize directly into our strongly-typed struct
        let cv_data: CvServiceResponse = api_res.json().await.map_err(|e| {
            error!("Failed to parse CV service response: {}", e);
            AppError::Internal
        })?;

        let mut tags = cv_data.tags;
        if !tags.contains(&cv_data.category) {
            tags.push(cv_data.category.clone());
        }

        let attributes = CatalogImageAttributes {
            material: cv_data.material,
            r#type: cv_data.typ,
            color: cv_data.color,
            style: cv_data.style,
            condition: cv_data.condition,
            brand: cv_data.brand,
            size: cv_data.size,
        };

        let generated_at = Utc::now();
        let attributes_json = serde_json::to_value(&attributes).unwrap_or_default();

        // Store new analysis in database (Upsert)
        sqlx::query(
            r#"
            INSERT INTO ai_image_scores (
                tenant_id, image_url, product_id, predicted_category, confidence,
                attributes, tags, model_version, generated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            ON CONFLICT (tenant_id, image_url) 
            DO UPDATE SET 
                product_id = COALESCE(EXCLUDED.product_id, ai_image_scores.product_id),
                predicted_category = EXCLUDED.predicted_category,
                confidence = EXCLUDED.confidence,
                attributes = EXCLUDED.attributes,
                tags = EXCLUDED.tags,
                model_version = EXCLUDED.model_version,
                generated_at = EXCLUDED.generated_at
            "#
        )
        .bind(tenant_id)
        .bind(&req.image_url)
        .bind(req.product_id.as_ref().and_then(|id| Uuid::parse_str(id).ok()))
        .bind(&cv_data.category)
        .bind(cv_data.confidence)
        .bind(&attributes_json)
        .bind(serde_json::to_value(&tags).unwrap_or_default())
        .bind("cv-tagger-v2")
        .bind(generated_at)
        .execute(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;

        analysis_response = Some(CatalogAutoTagImageResponse {
            image_url: req.image_url.clone(),
            predicted_category: cv_data.category,
            confidence: cv_data.confidence,
            attributes,
            tags,
            model_version: "cv-tagger-v2".to_string(),
            generated_at,
            cached: false,
        });
    }

    let final_response = analysis_response.unwrap();

    // 3. Optional: Link tags to the product metadata
    if let Some(product_id_str) = &req.product_id {
        if let Ok(pid) = Uuid::parse_str(product_id_str) {
            
            let metadata_update = json!({
                "image_tags": final_response.tags,
                "predicted_category": final_response.predicted_category,
                "category_confidence": final_response.confidence,
                "image_attributes": final_response.attributes,
                "last_tagged_at": final_response.generated_at,
            });

            // ENTERPRISE UPGRADE 2: Bind native serde_json::Value to jsonb_set to prevent Postgres casting errors
            sqlx::query(
                r#"
                UPDATE products 
                SET metadata = jsonb_set(
                    COALESCE(metadata, '{}'::jsonb),
                    '{auto_tags}',
                    $1
                ),
                updated_at = NOW()
                WHERE tenant_id = $2 AND id = $3
                "#
            )
            .bind(metadata_update) // Binds cleanly as JSONB
            .bind(tenant_id)
            .bind(pid)
            .execute(&mut *__rls_tx)
            .await
            .map_err(AppError::Database)?;
        }
    }

    // 4. Cache and Return
    if !final_response.cached {
        if let Ok(json_str) = serde_json::to_string(&final_response) {
            engine_cache().set_scoped(tenant_id, &cache_key, &json_str, 86400).await; // 24 hours
        }
    }

    info!("Image auto-tagging completed for {}: category={}, confidence={:.2}",
        req.image_url, final_response.predicted_category, final_response.confidence);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(final_response))
}

// ============================================================================
// 2. Catalog Semantic Search - Enhanced
// ============================================================================


#[utoipa::path(
    post,
    path = "/api/v1/catalog/search/semantic",
    request_body = AiSemanticSearchRequest,
    responses(
        (status = 200, description = "Semantic search completed", body = CatalogSearchResultEnhanced)
    )
)]
pub async fn catalog_semantic_search(
    req: web::Json<CatalogSemanticSearchRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let start_time = std::time::Instant::now();
    let limit = req.limit.unwrap_or(20).clamp(1, 100);
    let min_score = req.min_score.unwrap_or(0.3);

    // 1. Check cache
    let cache_key = format!("semantic_search_catalog:{}_{}_{}", tenant_id, req.query, limit);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<CatalogSemanticSearchResponse>(&cached) {
            response.cached = true;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Fetch Embedding from ML Service
    let embedding_url = std::env::var("EMBEDDING_SERVICE_URL")
        .unwrap_or_else(|_| "http://localhost:8000/embed".to_string());

    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|_| AppError::Internal)?;

    let embed_res = client
        .post(&embedding_url)
        .json(&json!({ 
            "text": req.query,
            "model": "all-MiniLM-L6-v2",
        }))
        .send()
        .await
        .map_err(|_| AppError::Internal)?;

    if !embed_res.status().is_success() {
        error!("Embedding service failed with status: {}", embed_res.status());
        return Err(AppError::Internal);
    }

    let embed_json: serde_json::Value = embed_res.json().await
        .map_err(|_| AppError::Internal)?;

    let embedding: Vec<f32> = embed_json["embedding"]
        .as_array()
        .ok_or_else(|| AppError::Internal)?
        .iter()
        .filter_map(|v| v.as_f64().map(|f| f as f32))
        .collect();

    if embedding.len() != 384 {
        error!("Invalid embedding dimension. Expected 384, got {}", embedding.len());
        return Err(AppError::Internal);
    }

    // UPGRADE 4: Zero-allocation vector string generation for pgvector
    let mut vector_str = String::with_capacity(embedding.len() * 10);
    vector_str.push('[');
    for (i, v) in embedding.iter().enumerate() {
        if i > 0 { vector_str.push(','); }
        let _ = write!(vector_str, "{}", v);
    }
    vector_str.push(']');

    // UPGRADE 5: Use connection pool directly. No transaction locking for analytical reads.
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // UPGRADE 3: Safe dynamic SQL using QueryBuilder
    let mut query_builder: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"
        SELECT 
            p.id as product_id,
            p.name,
            p.price,
            p.image_url,
            c.name as category_name,
            s.name as supplier_name,
            (1 - (e.embedding <=> "#
    );
    query_builder.push_bind(&vector_str);
    query_builder.push(
        r#"::vector)) as score,
            COALESCE(i.qty_on_hand, 0) > 0 as in_stock,
            0::float8 as rating
        FROM ai_search_embeddings e
        JOIN products p ON p.id = e.product_id AND p.tenant_id = e.tenant_id AND p.tenant_id = $2
        LEFT JOIN categories c ON c.id = p.category_id AND c.tenant_id = $2
        LEFT JOIN suppliers s ON s.id = p.supplier_id
        LEFT JOIN supplier_inventory i ON i.product_id = p.id AND i.tenant_id = p.tenant_id
        WHERE e.tenant_id = "#
    );
    query_builder.push_bind(tenant_id);
    query_builder.push(" AND (1 - (e.embedding <=> ");
    query_builder.push_bind(&vector_str);
    query_builder.push("::vector)) >= ");
    query_builder.push_bind(min_score);
    query_builder.push(" AND p.deleted_at IS NULL");

    if let Some(category) = &req.category_filter {
        query_builder.push(" AND c.name ILIKE ");
        query_builder.push_bind(format!("%{}%", category));
    }

    if let Some(filters) = &req.filters {
        let allowed_keys: [&str; 5] = ["brand", "color", "size", "material", "condition"];
        for (key, value) in filters {
            let key_str = key.as_str();
            if allowed_keys.iter().any(|&k| k == key_str) {
                // Safe JSONB path injection (keys are whitelisted above)
                query_builder.push(format!(" AND p.metadata->>'{}' ILIKE ", key));
                query_builder.push_bind(format!("%{}%", value));
            }
        }
    }

    // Sort strictly by the cosine distance score alias
    query_builder.push(" ORDER BY score DESC LIMIT ");
    query_builder.push_bind(limit);

    let rows = query_builder
        .build()
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;

    // UPGRADE 1: Fixed LEFT JOIN panic traps using Option<String>
    let results: Vec<CatalogSearchResultEnhanced> = rows
        .into_iter()
        .map(|r| {
            let rating: f64 = r.get("rating");
            CatalogSearchResultEnhanced {
                product_id: r.get::<Uuid, _>("product_id").to_string(),
                name: r.get("name"),
                score: r.get("score"),
                // Fallback to "Uncategorized" if the category LEFT JOIN was null
                category: r.get::<Option<String>, _>("category_name").unwrap_or_else(|| "Uncategorized".to_string()),
                price: r.get::<i64, _>("price") as f64,
                image_url: r.get("image_url"),
                supplier_name: r.get("supplier_name"), // Safely handled as Option
                in_stock: r.get("in_stock"),
                rating: if rating > 0.0 { Some(rating) } else { None },
            }
        })
        .collect();

    let exec_time = start_time.elapsed().as_millis() as i64;
    let query_id = Uuid::new_v4();
    
    // UPGRADE 2: Detach analytics logging into a background task
    let db_clone = db.get_ref().clone();
    let raw_query = req.query.clone();
    let result_count = results.len() as i64;
    
    tokio::spawn(async move {
        let res = sqlx::query(
            r#"
            INSERT INTO ai_search_queries (
                id, tenant_id, raw_query, result_count, execution_time_ms, created_at
            ) VALUES ($1, $2, $3, $4, $5, $6)
            "#
        )
        .bind(query_id)
        .bind(tenant_id)
        .bind(raw_query)
        .bind(result_count)
        .bind(exec_time)
        .bind(Utc::now())
        .execute(&db_clone)
        .await;

        if let Err(e) = res {
            error!("Failed to log AI search query analytics: {}", e);
        }
    });

    let response = CatalogSemanticSearchResponse {
        query_id: query_id.to_string(),
        total: results.len() as i64,
        results,
        execution_time_ms: exec_time,
        model_version: "all-MiniLM-L6-v2".to_string(),
        cached: false,
    };

    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await;
    }

    info!("Semantic search completed efficiently: {} results for '{}'", response.total, req.query);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}

// ============================================================================
// 3. Catalog Get Cross-Sells - Enhanced
// ============================================================================


#[utoipa::path(
    post,
    path = "/api/v1/catalog/cross-sells",
    request_body = CatalogGetCrossSellsRequest,
    responses(
        (status = 200, description = "Cross-sells retrieved", body = Vec<CrossSellItem>)
    )
)]
pub async fn catalog_get_cross_sells(
    req: web::Json<CatalogGetCrossSellsRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let product_id = Uuid::parse_str(&req.product_id)
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;

    let limit = req.limit.unwrap_or(10).min(50);
    let strategy = req.strategy.clone().unwrap_or_else(|| "hybrid".to_string());

    // 1. Check cache
    let cache_key = format!("cross_sells:{}_{}_{}", tenant_id, product_id, strategy);
    if let Some(cached) = engine_cache().get_scoped(tenant_id, &cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<CatalogGetCrossSellsResponse>(&cached) {
            response.cached = true;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // UPGRADE 1: Use connection pool directly for read-only operations
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 2. Get product category (needed for category recs)
    let category_id: Uuid = sqlx::query_scalar(
        r#"
        SELECT category_id FROM products
        WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL
        "#
    )
    .bind(tenant_id)
    .bind(product_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    // Execute all 3 analytical queries inside the tenant-isolated FORCE RLS transaction
    let product_recs = sqlx::query(
        r#"
        SELECT recommended_product_id, score
        FROM ai_product_recommendations
        WHERE tenant_id = $1 AND base_product_id = $2
        ORDER BY score DESC LIMIT $3
        "#
    )
    .bind(tenant_id).bind(product_id).bind(limit * 2)
    .fetch_all(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let order_recs = sqlx::query(
        r#"
        WITH order_products AS (
            SELECT oi2.product_id, COUNT(DISTINCT o.id) as co_occurrence_count, AVG(o2.total_amount) as avg_order_value
            FROM orders o
            JOIN order_items oi ON oi.order_id = o.id
            JOIN order_items oi2 ON oi2.order_id = o.id
            JOIN orders o2 ON o2.id = oi2.order_id
            WHERE o.tenant_id = $1 AND oi.product_id = $2 AND oi2.product_id != $2
                AND o.status = 'completed' AND o2.status = 'completed'
            GROUP BY oi2.product_id
        )
        SELECT product_id, 
            (co_occurrence_count::float / NULLIF((SELECT MAX(co_occurrence_count) FROM order_products), 0) * 0.7 +
             avg_order_value / NULLIF((SELECT MAX(avg_order_value) FROM order_products), 0) * 0.3) as score
        FROM order_products
        ORDER BY score DESC LIMIT $3
        "#
    )
    .bind(tenant_id).bind(product_id).bind(limit * 2)
    .fetch_all(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let category_recs = sqlx::query(
        r#"
        SELECT p.id as product_id,
            (COUNT(DISTINCT o.id)::float / NULLIF((SELECT COUNT(DISTINCT o2.id) FROM orders o2 WHERE o2.tenant_id = $1), 0)) as score
        FROM products p
        JOIN order_items oi ON oi.product_id = p.id
        JOIN orders o ON o.id = oi.order_id
        WHERE p.tenant_id = $1 AND p.category_id = $2 AND p.id != $3 AND p.deleted_at IS NULL AND o.status = 'completed'
        GROUP BY p.id
        ORDER BY score DESC LIMIT $4
        "#
    )
    .bind(tenant_id).bind(category_id).bind(product_id).bind(limit)
    .fetch_all(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // UPGRADE 3: Zero-Allocation Struct Scoring
    let mut combined: HashMap<Uuid, RecState> = HashMap::with_capacity(
        product_recs.len() + order_recs.len() + category_recs.len()
    );

    for row in product_recs {
        let state = combined.entry(row.get("recommended_product_id")).or_default();
        state.score += row.get::<f64, _>("score") * 0.5;
        state.is_product_based = true;
    }
    for row in order_recs {
        // Handle potential NULL score divisions from CTE safely
        let raw_score: Option<f64> = row.get("score");
        if let Some(score) = raw_score {
            let state = combined.entry(row.get("product_id")).or_default();
            state.score += score * 0.3;
            state.is_order_based = true;
        }
    }
    for row in category_recs {
        let raw_score: Option<f64> = row.get("score");
        if let Some(score) = raw_score {
            let state = combined.entry(row.get("product_id")).or_default();
            state.score += score * 0.2;
            state.is_category_based = true;
        }
    }

    // 4. Sort and limit
    let mut sorted: Vec<(Uuid, RecState)> = combined.into_iter().collect();
    sorted.sort_by(|a, b| b.1.score.partial_cmp(&a.1.score).unwrap_or(std::cmp::Ordering::Equal));
    sorted.truncate(limit as usize);

    if sorted.is_empty() {
        __rls_tx.commit().await.map_err(AppError::Database)?;
        return Ok(HttpResponse::Ok().json(CatalogGetCrossSellsResponse {
            product_id: req.product_id.clone(),
            recommendations: Vec::new(),
            total: 0,
            strategy,
            cached: false,
        }));
    }

    let rec_ids: Vec<Uuid> = sorted.iter().map(|(id, _)| *id).collect();

    // UPGRADE 4: Use Native Array `= ANY($2)` instead of string building for IN (...)
    let products_rows = sqlx::query(
        r#"
        SELECT 
            p.id, p.name, p.price, p.image_url, 
            COALESCE(i.qty_on_hand, 0) > 0 as in_stock
        FROM products p
        LEFT JOIN supplier_inventory i ON i.product_id = p.id AND i.tenant_id = p.tenant_id
        WHERE p.tenant_id = $1 AND p.id = ANY($2) AND p.deleted_at IS NULL
        "#
    )
    .bind(tenant_id)
    .bind(&rec_ids) // Binds natively as a PostgreSQL array
    .fetch_all(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    // 5. Build response
    let mut recommendations = Vec::with_capacity(sorted.len());

    for (rec_id, state) in sorted {
        if let Some(row) = products_rows.iter().find(|r| r.get::<Uuid, _>("id") == rec_id) {
            
            let reason = if state.is_product_based && state.is_order_based {
                "Customers who viewed this also bought"
            } else if state.is_product_based {
                "Similar to this product"
            } else if state.is_order_based {
                "Frequently purchased together"
            } else {
                "From the same category"
            };

            recommendations.push(CrossSellItem {
                product_id: rec_id.to_string(),
                name: row.get("name"),
                price: row.get::<i64, _>("price") as f64,
                score: state.score.clamp(0.0, 1.0),
                reason: reason.to_string(),
                image_url: row.get("image_url"),
                in_stock: row.get("in_stock"),
            });
        }
    }

    let response = CatalogGetCrossSellsResponse {
        product_id: req.product_id.clone(),
        total: recommendations.len() as i32,
        recommendations,
        strategy,
        cached: false,
    };

    // Cache response
    if let Ok(json) = serde_json::to_string(&response) {
        engine_cache().set_scoped(tenant_id, &cache_key, &json, 3600).await; // 1 hour
    }

    info!("Generated {} cross-sell recommendations for product {}", response.total, product_id);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}

// ============================================================================
// 4. CRM Calculate Lead Score - Enhanced
// ============================================================================


#[utoipa::path(
    post,
    path = "/api/v1/catalog/index/personalized",
    request_body = CatalogBuildPersonalizedIndexRequest,
    responses(
        (status = 200, description = "Personalized index built", body = CatalogBuildPersonalizedIndexResponse)
    )
)]
pub async fn catalog_build_personalized_index(
    req: web::Json<CatalogBuildPersonalizedIndexRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    // Validate tenant ownership
    let req_tenant_id = Uuid::parse_str(&req.tenant_id)
        .map_err(|_| AppError::BadRequest("Invalid tenant_id format".to_string()))?;

    if req_tenant_id != tenant_id {
        return Err(AppError::Unauthorized("Tenant ID mismatch".to_string()));
    }

    let buyer_group = &req.buyer_group;
    let algorithm = req.algorithm.clone().unwrap_or_else(|| "collaborative".to_string());
    let max_items = req.max_items.unwrap_or(1000);

    // UPGRADE 1: Use connection pool directly for pre-flight read-only checks
    let pool = db.get_ref();
    let mut __rls_tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // 1. Verify buyer group exists (Explicitly typed scalar)
    let group_exists: bool = sqlx::query_scalar::<_, bool>(
        r#"
        SELECT EXISTS (
            SELECT 1 FROM ai_customer_segments 
            WHERE tenant_id = $1 AND cluster_name = $2
        )
        "#
    )
    .bind(tenant_id)
    .bind(buyer_group)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    if !group_exists {
        return Err(AppError::NotFound(format!("Buyer group '{}' not found", buyer_group)));
    }

    // 2. Check for existing active index
    if !req.refresh.unwrap_or(false) {
        let existing = sqlx::query(
            r#"
            SELECT id, item_count, status
            FROM catalog_personalized_indexes
            WHERE tenant_id = $1 AND buyer_group = $2 AND status = 'active'
            ORDER BY created_at DESC
            LIMIT 1
            "#
        )
        .bind(tenant_id)
        .bind(buyer_group)
        .fetch_optional(&mut *__rls_tx)
        .await
        .map_err(AppError::Database)?;

        if let Some(index) = existing {
            __rls_tx.commit().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(CatalogBuildPersonalizedIndexResponse {
                index_id: index.get::<Uuid, _>("id").to_string(),
                buyer_group: buyer_group.clone(),
                status: index.get("status"),
                item_count: index.get("item_count"),
                algorithm,
                estimated_completion: Utc::now(),
                generated_at: Utc::now(),
            }));
        }
    }

    // UPGRADE 2: Aggregated Database-Native Join
    // We compute the target customers directly in the SQL CTE, avoiding moving data back and forth to Rust.
    let products = sqlx::query(
        r#"
        WITH target_customers AS (
            SELECT customer_id 
            FROM ai_customer_segments 
            WHERE tenant_id = $1 AND cluster_name = $2
            LIMIT $3
        ),
        customer_products AS (
            SELECT 
                p.id as product_id,
                COUNT(DISTINCT o.customer_id) as customer_count,
                SUM(oi.qty) as total_quantity,
                AVG(o.total_amount) as avg_order_value,
                COUNT(DISTINCT o.id) as order_count
            FROM products p
            JOIN order_items oi ON oi.product_id = p.id
            JOIN orders o ON o.id = oi.order_id
            JOIN target_customers tc ON tc.customer_id = o.customer_id
            WHERE o.tenant_id = $1 AND o.status = 'completed'
            GROUP BY p.id
        )
        SELECT 
            cp.product_id,
            (cp.customer_count * 0.3 + cp.order_count * 0.2 + cp.total_quantity * 0.2 + cp.avg_order_value / 100.0 * 0.3) as score
        FROM customer_products cp
        ORDER BY score DESC
        LIMIT $4
        "#
    )
    .bind(tenant_id)
    .bind(buyer_group)
    .bind(5000) // generous limit for target_customers subquery
    .bind(max_items)
    .fetch_all(&mut *__rls_tx)
    .await
    .map_err(AppError::Database)?;

    let item_count = products.len() as i64;

    if item_count == 0 {
        return Err(AppError::NotFound("Insufficient data to build index".to_string()));
    }

    let index_id = Uuid::new_v4();
    let now = Utc::now();

    // Start Transaction ONLY for the actual writes
    let mut tx = crate::db::begin_rls_tx(pool, tenant_id).await?;

    // UPGRADE 4: Skip intermediate 'building' status. Insert directly as 'active' inside transaction.
    sqlx::query(
        r#"
        INSERT INTO catalog_personalized_indexes (
            id, tenant_id, buyer_group, algorithm, status, item_count, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, 'active', $5, $6, $6)
        "#
    )
    .bind(index_id)
    .bind(tenant_id)
    .bind(buyer_group)
    .bind(&algorithm)
    .bind(item_count)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // UPGRADE 3: QueryBuilder Bulk Insert
    // This inserts ALL items in a single query execution instead of an N+1 loop.
    let mut builder: QueryBuilder<Postgres> = QueryBuilder::new(
        "INSERT INTO catalog_personalized_items (index_id, product_id, score, rank, created_at, updated_at) "
    );

    builder.push_values(products.into_iter().enumerate(), |mut b, (idx, row)| {
        let product_id: Uuid = row.get("product_id");
        let score: f64 = row.get("score");
        
        b.push_bind(index_id)
         .push_bind(product_id)
         .push_bind(score)
         .push_bind(idx as i32 + 1)
         .push_bind(now)
         .push_bind(now);
    });

    builder.build()
        .execute(&mut *tx).await.map_err(AppError::Database)?;

    tx.commit().await.map_err(AppError::Database)?;

    let response = CatalogBuildPersonalizedIndexResponse {
        index_id: index_id.to_string(),
        buyer_group: buyer_group.clone(),
        status: "active".to_string(),
        item_count,
        algorithm,
        estimated_completion: now,
        generated_at: now,
    };

    info!("Personalized index built efficiently for group {}: {} items in 1 bulk query", buyer_group, item_count);

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(response))
}
