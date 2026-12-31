use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, Transaction};
use utoipa::ToSchema;
use uuid::Uuid;
use tracing::warn;
use std::collections::HashMap;

use crate::errors::RecommendationError;
use crate::cache::CacheService;
use sqlx::FromRow;

// ============================================================================
// Request/Response DTOs
// ============================================================================

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationAlgorithm {
    CollaborativeFiltering,
    ContentBased,
    Hybrid,
    Personalized,
    Popularity,
    Trending,
}

#[derive(Debug, Clone, Deserialize, Serialize, ToSchema, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RecommendationReason {
    CollaborativeFiltering,
    ContentBased,
    Personalized,
    Popular,
    Trending,
    Hybrid,
}

// Decodes straight from the TEXT literal ('Trending', 'Popular', etc.)
// returned by the SQL queries below.
impl sqlx::Type<sqlx::Postgres> for RecommendationReason {
    fn type_info() -> sqlx::postgres::PgTypeInfo {
        <String as sqlx::Type<sqlx::Postgres>>::type_info()
    }
}

impl<'r> sqlx::Decode<'r, sqlx::Postgres> for RecommendationReason {
    fn decode(value: sqlx::postgres::PgValueRef<'r>) -> Result<Self, sqlx::error::BoxDynError> {
        let s = <String as sqlx::Decode<sqlx::Postgres>>::decode(value)?;
        Ok(match s.as_str() {
            "CollaborativeFiltering" => RecommendationReason::CollaborativeFiltering,
            "ContentBased" => RecommendationReason::ContentBased,
            "Personalized" => RecommendationReason::Personalized,
            "Popular" => RecommendationReason::Popular,
            "Trending" => RecommendationReason::Trending,
            other => {
                tracing::warn!("unrecognized recommendation reason from DB: {other}");
                RecommendationReason::Hybrid
            }
        })
    }
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct RecommendationQuery {
    pub buyer_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub product_id: Option<Uuid>,
    pub limit: Option<i32>,
    pub offset: Option<i32>,
    pub algorithm: Option<RecommendationAlgorithm>,
    pub exclude_seen: Option<bool>,
}

/// Internal row shape used inside the service layer, populated either
/// directly from SQL (via sqlx::query_as) or built in-memory by the
/// hybrid ensemble merge — hence `reasons` is optional/default.
#[derive(Debug, Clone, FromRow)]
pub struct RecommendationItem {
    pub product_id: Uuid,
    pub category_id: Option<Uuid>,
    pub score: f64,
    #[sqlx(default)]
    pub reason: Option<String>,
    #[sqlx(default)]
    pub metadata: Option<serde_json::Value>,
    #[sqlx(default)]
    pub reasons: Vec<String>,
}

/// Public-facing row, returned directly by sqlx::query_as in the
/// trending/similar-products handlers.
#[derive(Debug, Serialize, FromRow)]
pub struct RecommendedItem {
    pub product_id: Uuid,
    pub category_id: Uuid,
    pub score: f64,
    pub reason: RecommendationReason,
    pub metadata: serde_json::Value,
    pub rank: i32,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginationInfo {
    pub limit: i32,
    pub offset: i32,
    pub total: i64,
    pub pages: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecommendationMetadata {
    pub computation_time_ms: i64,
    pub cache_hit: bool,
    pub alternative_count: i32,
    pub algorithm_version: String,
    pub model_metadata: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct RecommendationsResponse {
    pub algorithm_version: String,
    pub algorithm: RecommendationAlgorithm,
    pub items: Vec<RecommendedItem>,
    pub pagination: PaginationInfo,
    pub metadata: RecommendationMetadata,
}

// ============================================================================
// ML Model Integration
// ============================================================================

#[derive(Clone)]
pub struct MLModelService {
    model_endpoint: String,
    client: reqwest::Client,
    cache: CacheService,
}

impl MLModelService {
    pub fn new(model_endpoint: String) -> Self {
        Self {
            model_endpoint,
            client: reqwest::Client::builder()
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .expect("Failed to build HTTP client"),
            cache: CacheService::new(),
        }
    }

    pub async fn get_embeddings(
        &self,
        entity_type: &str,
        entity_ids: &[Uuid],
        tenant_id: Uuid,
    ) -> Result<Vec<(Uuid, Vec<f32>)>, RecommendationError> {
        let mut sorted_ids: Vec<String> = entity_ids.iter().map(|u| u.to_string()).collect();
        sorted_ids.sort();
        let ids_hash = crate::webhook_auth::sha256_hex(&sorted_ids.join(","));
        let cache_key = format!("embeddings:{}:{}", entity_type, ids_hash);
        
        if let Some(cached) = self.cache.get_scoped(tenant_id, &cache_key).await {
            return serde_json::from_str(&cached)
                .map_err(|e| RecommendationError::General(format!("Cache deserialization: {}", e)));
        }

        let request = serde_json::json!({
            "entity_type": entity_type,
            "entity_ids": entity_ids,
            "tenant_id": tenant_id,
        });

        let response = self.client
            .post(&format!("{}/embeddings", self.model_endpoint))
            .json(&request)
            .send()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        let embeddings: Vec<(Uuid, Vec<f32>)> = response
            .json()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        // Cache for 5 minutes (tenant-scoped)
        if let Ok(json) = serde_json::to_string(&embeddings) {
            self.cache.set_scoped(tenant_id, &cache_key, &json, 300).await;
        }

        Ok(embeddings)
    }

    pub async fn get_text_embedding(&self, text: &str) -> Result<Vec<f32>, RecommendationError> {
        let request = serde_json::json!({
            "text": text,
            "model": "all-MiniLM-L6-v2"
        });

        let response = self.client
            .post(&format!("{}/embed", self.model_endpoint))
            .json(&request)
            .send()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        let json_result: serde_json::Value = response
            .json()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        let embedding: Vec<f32> = json_result["embedding"]
            .as_array()
            .ok_or_else(|| RecommendationError::ExternalService("Missing embedding array".to_string()))?
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();

        Ok(embedding)
    }

    pub async fn get_similarity(
        &self,
        source_id: Uuid,
        target_ids: &[Uuid],
        tenant_id: Uuid,
        algorithm: RecommendationAlgorithm,
    ) -> Result<Vec<(Uuid, f64)>, RecommendationError> {
        let mut sorted_targets: Vec<String> = target_ids.iter().map(|u| u.to_string()).collect();
        sorted_targets.sort();
        let targets_hash = crate::webhook_auth::sha256_hex(&sorted_targets.join(","));
        let cache_key = format!("similarity:{}:{}:{:?}", source_id, targets_hash, algorithm);
        
        if let Some(cached) = self.cache.get_scoped(tenant_id, &cache_key).await {
            return serde_json::from_str(&cached)
                .map_err(|e| RecommendationError::General(format!("Cache deserialization: {}", e)));
        }

        let request = serde_json::json!({
            "source_id": source_id,
            "target_ids": target_ids,
            "tenant_id": tenant_id,
            "algorithm": algorithm,
        });

        let response = self.client
            .post(&format!("{}/similarity", self.model_endpoint))
            .json(&request)
            .send()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        let similarities: Vec<(Uuid, f64)> = response
            .json()
            .await
            .map_err(|e| RecommendationError::ExternalService(e.to_string()))?;

        if let Ok(json) = serde_json::to_string(&similarities) {
            self.cache.set_scoped(tenant_id, &cache_key, &json, 600).await; // 10 minutes
        }

        Ok(similarities)
    }
}

// ============================================================================
// Recommendation Service
// ============================================================================

#[derive(Clone)]
#[allow(dead_code)]
pub struct RecommendationService {
    pool: PgPool,
    ml_service: MLModelService,
    cache: CacheService,
}

impl RecommendationService {
    pub fn new(pool: PgPool, model_endpoint: String) -> Self {
        Self {
            pool,
            ml_service: MLModelService::new(model_endpoint),
            cache: CacheService::new(),
        }
    }

    pub async fn sync_product_embedding(
        &self,
        tenant_id: uuid::Uuid,
        product_id: uuid::Uuid,
        product_name: &str,
        product_description: &str,
        category: &str,
    ) -> Result<(), platform::errors::AppError> {
        let text = format!("{} {} {}", product_name, product_description, category);
        
        let embeddings = self.ml_service.get_text_embedding(&text).await
            .map_err(|e| { tracing::error!("Error: {}", e); platform::errors::AppError::Internal })?;
        
        let vec_str = serde_json::to_string(&embeddings).unwrap_or_else(|_| "[]".to_string());
        
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
        sqlx::query(
            r#"
            INSERT INTO product_ml_features (product_id, tenant_id, feature_vector, updated_at)
            VALUES ($1, $2, $3::vector, NOW())
            ON CONFLICT (product_id, tenant_id)
            DO UPDATE SET feature_vector = EXCLUDED.feature_vector, updated_at = NOW()
            "#,
        )
        .bind(product_id)
        .bind(tenant_id)
        .bind(&vec_str)
        .execute(&mut *tx)
        .await
        .map_err(platform::errors::AppError::Database)?;
        tx.commit().await.map_err(platform::errors::AppError::Database)?;
        
        tracing::info!(product_id = %product_id, "Product embedding synced");
        Ok(())
    }

    // Fix 3: collaborative_filtering with correlated subquery and feature check
    async fn collaborative_filtering(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<Vec<RecommendationItem>, RecommendationError> {
        let buyer_id = query.buyer_id.ok_or_else(|| {
            RecommendationError::Validation("buyer_id required for collaborative filtering".to_string())
        })?;
        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);

        let has_features: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM user_ml_features WHERE tenant_id = $1 AND user_id = $2)",
        )
        .bind(tenant_id)
        .bind(buyer_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;

        if !has_features {
            return Ok(Vec::new());
        }

        let items = sqlx::query_as::<_, RecommendationItem>(
            r#"
            WITH target_vec AS (
                SELECT feature_vector FROM user_ml_features WHERE tenant_id = $1 AND user_id = $2
            ),
            similar_users AS (
                SELECT
                    u2.user_id,
                    (u2.feature_vector <=> (SELECT feature_vector FROM target_vec)) as distance
                FROM user_ml_features u2
                WHERE u2.tenant_id = $1 AND u2.user_id != $2
                ORDER BY distance ASC
                LIMIT 50
            ),
            weighted_products AS (
                SELECT
                    pi.product_id,
                    p.category_id,
                    SUM((1 - su.distance) * pi.engagement_score) as weighted_score,
                    COUNT(DISTINCT su.user_id) as user_count,
                    AVG(pi.engagement_score) as avg_score
                FROM similar_users su
                JOIN product_interactions pi ON pi.user_id = su.user_id AND pi.tenant_id = $1
                JOIN products p ON p.id = pi.product_id AND p.tenant_id = $1
                WHERE pi.product_id NOT IN (
                    SELECT product_id FROM product_interactions
                    WHERE tenant_id = $1 AND user_id = $2 AND engagement_score > 0.5
                )
                GROUP BY pi.product_id, p.category_id
            )
            SELECT
                wp.product_id,
                wp.category_id,
                (wp.weighted_score / NULLIF(wp.user_count, 0)) as score,
                'CollaborativeFiltering' as reason,
                jsonb_build_object(
                    'similar_users_count', wp.user_count,
                    'avg_score', wp.avg_score,
                    'recommendation_type', 'collaborative'
                ) as metadata,
                ARRAY[]::text[] as reasons
            FROM weighted_products wp
            WHERE wp.weighted_score > 0
            ORDER BY score DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(tenant_id)
        .bind(buyer_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;

        Ok(items)
    }

    // Fix 4: trending_recommendations with two-window comparison
    async fn trending_recommendations(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<Vec<RecommendationItem>, RecommendationError> {
        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);

        let items = sqlx::query_as::<_, RecommendationItem>(
            r#"
            WITH recent AS (
                SELECT p.id as product_id, p.category_id, COUNT(*) as recent_count
                FROM products p
                JOIN product_interactions pi ON pi.product_id = p.id AND pi.tenant_id = $1
                WHERE p.tenant_id = $1 AND pi.created_at > NOW() - INTERVAL '7 days'
                GROUP BY p.id, p.category_id
            ),
            previous AS (
                SELECT p.id as product_id, COUNT(*) as previous_count
                FROM products p
                JOIN product_interactions pi ON pi.product_id = p.id AND pi.tenant_id = $1
                WHERE p.tenant_id = $1
                    AND pi.created_at > NOW() - INTERVAL '14 days'
                    AND pi.created_at <= NOW() - INTERVAL '7 days'
                GROUP BY p.id
            )
            SELECT
                r.product_id,
                r.category_id,
                (r.recent_count * 0.7 + (r.recent_count - COALESCE(pr.previous_count, 0)) * 0.3) as score,
                'Trending' as reason,
                jsonb_build_object(
                    'recent_interactions', r.recent_count,
                    'previous_interactions', COALESCE(pr.previous_count, 0),
                    'growth', r.recent_count - COALESCE(pr.previous_count, 0),
                    'recommendation_type', 'trending'
                ) as metadata,
                ARRAY[]::text[] as reasons
            FROM recent r
            LEFT JOIN previous pr ON pr.product_id = r.product_id
            WHERE (r.recent_count - COALESCE(pr.previous_count, 0)) > 0
            ORDER BY score DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;

        Ok(items)
    }

    // Fix 5: hybrid_recommendations with category preservation and error logging
    async fn hybrid_recommendations(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<Vec<RecommendationItem>, RecommendationError> {
        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);
        // Fetch top candidates from offset=0 in each sub-algorithm to avoid double-offset pagination loss
        let candidate_limit = (offset.saturating_add(limit)).clamp(limit, 100);
        let candidate_query = RecommendationQuery {
            buyer_id: query.buyer_id,
            category_id: query.category_id,
            product_id: query.product_id,
            limit: Some(candidate_limit),
            offset: Some(0),
            algorithm: query.algorithm.clone(),
            exclude_seen: query.exclude_seen,
        };

        let collaborative = self.collaborative_filtering(tx, tenant_id, &candidate_query).await.unwrap_or_else(|e| {
            warn!("collaborative_filtering failed in hybrid ensemble: {e}");
            Vec::new()
        });
        let content = self.content_based(tx, tenant_id, &candidate_query).await.unwrap_or_else(|e| {
            warn!("content_based failed in hybrid ensemble: {e}");
            Vec::new()
        });
        let popularity = self.popularity_recommendations(tx, tenant_id, &candidate_query).await.unwrap_or_else(|e| {
            warn!("popularity_recommendations failed in hybrid ensemble: {e}");
            Vec::new()
        });
        let trending = self.trending_recommendations(tx, tenant_id, &candidate_query).await.unwrap_or_else(|e| {
            warn!("trending_recommendations failed in hybrid ensemble: {e}");
            Vec::new()
        });

        // Normalize each sub-algorithm's score to [0.0, 1.0] before applying ensemble weights
        let mut ensemble_map: HashMap<Uuid, (f64, Option<Uuid>, Vec<String>)> = HashMap::new();
        for (weight, items) in [
            (0.4, collaborative),
            (0.3, content),
            (0.2, popularity),
            (0.1, trending),
        ] {
            let max_score = items
                .iter()
                .map(|i| i.score)
                .filter(|s| s.is_finite() && *s > 0.0)
                .fold(0.0_f64, f64::max);
            let denom = if max_score > 0.0 { max_score } else { 1.0 };

            for item in items {
                let norm_score = if item.score.is_finite() && item.score > 0.0 {
                    (item.score / denom).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let entry = ensemble_map.entry(item.product_id).or_insert((0.0, None, Vec::new()));
                entry.0 += norm_score * weight;
                if entry.1.is_none() {
                    entry.1 = item.category_id;
                }
                if let Some(reason) = &item.reason {
                    entry.2.push(reason.clone());
                }
            }
        }

        let mut results: Vec<RecommendationItem> = ensemble_map
            .into_iter()
            .map(|(product_id, (score, category_id, reasons))| RecommendationItem {
                product_id,
                category_id,
                score,
                reason: Some("Hybrid".to_string()),
                metadata: Some(serde_json::json!({
                    "ensemble_score": score,
                    "reasons": reasons,
                    "recommendation_type": "hybrid"
                })),
                reasons,
            })
            .collect();

        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap_or(std::cmp::Ordering::Equal));

        Ok(results.into_iter().skip(offset as usize).take(limit as usize).collect())
    }

    async fn content_based(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<Vec<RecommendationItem>, RecommendationError> {
        let product_id = query.product_id.ok_or_else(|| {
            RecommendationError::Validation("product_id required for content based filtering".to_string())
        })?;
        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);
        
        let items = sqlx::query_as::<_, RecommendationItem>(
            r#"
            WITH target_vec AS (
                SELECT feature_vector FROM product_ml_features WHERE tenant_id = $1 AND product_id = $2
            )
            SELECT 
                p.product_id,
                pr.category_id,
                (1 - (p.feature_vector <=> (SELECT feature_vector FROM target_vec)))::float8 as score,
                'ContentBased' as reason,
                jsonb_build_object('recommendation_type', 'content_based') as metadata
            FROM product_ml_features p
            JOIN products pr ON p.product_id = pr.id AND pr.tenant_id = $1
            WHERE p.tenant_id = $1 AND p.product_id != $2
            ORDER BY score DESC
            LIMIT $3 OFFSET $4
            "#
        )
        .bind(tenant_id)
        .bind(product_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;
        
        Ok(items)
    }

    async fn popularity_recommendations(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<Vec<RecommendationItem>, RecommendationError> {
        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);
        
        let items = sqlx::query_as::<_, RecommendationItem>(
            r#"
            SELECT 
                p.id as product_id,
                p.category_id,
                COALESCE(SUM(pi.engagement_score), 0)::float8 as score,
                'Popularity' as reason,
                jsonb_build_object('recommendation_type', 'popularity') as metadata
            FROM products p
            LEFT JOIN product_interactions pi ON p.id = pi.product_id AND pi.tenant_id = $1
            WHERE p.tenant_id = $1
            GROUP BY p.id, p.category_id
            ORDER BY score DESC
            LIMIT $2 OFFSET $3
            "#
        )
        .bind(tenant_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;
        
        Ok(items)
    }

    // Fix 6: get_recommendation_count with proper error handling
    async fn get_recommendation_count(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        query: &RecommendationQuery,
    ) -> Result<i64, RecommendationError> {
        // 1. Build a dynamic SQL query that honors RecommendationQuery filters
        let mut sql = String::from(
            r#"
            SELECT COUNT(DISTINCT p.id) 
            FROM products p 
            WHERE p.tenant_id = $1 AND p.deleted_at IS NULL
            "#,
        );

        let mut param_index = 2;

        // Optional filter by category
        if query.category_id.is_some() {
            sql.push_str(&format!(" AND p.category_id = ${}", param_index));
            param_index += 1;
        }

        // Optional filter or exclusion context for product_id
        if query.product_id.is_some() {
            sql.push_str(&format!(" AND p.id != ${}", param_index));
            // Note: If you meant exact match instead of exclusion, change `!=` to `=`
            param_index += 1;
            tracing::debug!("Param index updated: {}", param_index);
        }

        // 2. Build and bind parameters safely
        let mut query_builder = sqlx::query_scalar(&sql).bind(tenant_id);

        if let Some(category_id) = query.category_id {
            query_builder = query_builder.bind(category_id);
        }

        if let Some(product_id) = query.product_id {
            query_builder = query_builder.bind(product_id);
        }

        // 3. Execute query with proper error mapping
        query_builder
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| RecommendationError::Database(e.to_string()))
    }

    pub async fn get_personalized_feed(
        &self,
        tenant_id: Uuid,
        query: &RecommendationQuery,
        _req: &HttpRequest,
    ) -> Result<RecommendationsResponse, RecommendationError> {
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await
            .map_err(|e| RecommendationError::Database(e.to_string()))?;

        let limit = query.limit.unwrap_or(20).clamp(1, 100);
        let offset = query.offset.unwrap_or(0).max(0);

        let items = self.hybrid_recommendations(&mut tx, tenant_id, query).await?;
        let total = self.get_recommendation_count(&mut tx, tenant_id, query).await?;

        tx.commit().await
            .map_err(|e| RecommendationError::Database(e.to_string()))?;

        // Convert RecommendationItem to RecommendedItem
        let recommended_items = items
            .into_iter()
            .enumerate()
            .map(|(idx, item)| RecommendedItem {
                product_id: item.product_id,
                category_id: item.category_id.unwrap_or_else(Uuid::nil),
                score: item.score,
                reason: item.reason
                    .as_deref()
                    .and_then(|r| match r {
                        "CollaborativeFiltering" => Some(RecommendationReason::CollaborativeFiltering),
                        "ContentBased" => Some(RecommendationReason::ContentBased),
                        "Hybrid" => Some(RecommendationReason::Hybrid),
                        _ => None,
                    })
                    .unwrap_or(RecommendationReason::Hybrid),
                metadata: item.metadata.unwrap_or_else(|| serde_json::json!({})),
                rank: (idx + 1) as i32,
            })
            .collect();

        Ok(RecommendationsResponse {
            algorithm_version: "v4.0_hybrid".to_string(),
            algorithm: RecommendationAlgorithm::Hybrid,
            items: recommended_items,
            pagination: PaginationInfo {
                limit,
                offset,
                total,
                pages: (total as f64 / limit as f64).ceil() as i64,
            },
            metadata: RecommendationMetadata {
                computation_time_ms: 0,
                cache_hit: false,
                alternative_count: 0,
                algorithm_version: "v4.0_hybrid".to_string(),
                model_metadata: None,
            },
        })
    }
}

// ============================================================================
// HTTP Handlers
// ============================================================================

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/recommendations")
            .wrap(platform::middleware::RequirePermission::new("analytics:read"))
            .route("/feed", web::get().to(get_personalized_feed))
            .route("/trending", web::get().to(get_trending_recommendations))
            .route("/similar/{product_id}", web::get().to(get_similar_products))
    );
}

#[utoipa::path(
    get,
    path = "/recommendations/feed",
    params(
        ("buyer_id" = Option<Uuid>, Query, description = "Filter by user ID"),
        ("category_id" = Option<Uuid>, Query, description = "Seed category for recommendations"),
        ("product_id" = Option<Uuid>, Query, description = "Seed product for content-based recommendations"),
        ("limit" = Option<i32>, Query, description = "Max results (default: 20, max: 100)"),
        ("offset" = Option<i32>, Query, description = "Pagination offset"),
        ("algorithm" = Option<RecommendationAlgorithm>, Query, description = "Algorithm to use"),
        ("exclude_seen" = Option<bool>, Query, description = "Exclude previously seen items")
    ),
    responses(
        (status = 200, description = "Recommendations feed", body = RecommendationsResponse),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
// Fix 7: Use web::Data<RecommendationService> injected at app startup
pub async fn get_personalized_feed(
    service: web::Data<RecommendationService>,
    query: web::Query<RecommendationQuery>,
    req: HttpRequest,
) -> Result<impl Responder, RecommendationError> {
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .ok_or_else(|| RecommendationError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;
    let response = service.get_personalized_feed(tenant_id, &query, &req).await?;
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    get,
    path = "/recommendations/trending",
    params(
        ("limit" = Option<i32>, Query, description = "Max results"),
        ("category_id" = Option<Uuid>, Query, description = "Filter by category")
    ),
    responses(
        (status = 200, description = "Trending recommendations", body = RecommendationsResponse)
    )
)]
// Fix 1: Capture length before moving items
pub async fn get_trending_recommendations(
    pool: web::Data<PgPool>,
    query: web::Query<HashMap<String, String>>,
    req: HttpRequest,
) -> Result<impl Responder, RecommendationError> {
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .ok_or_else(|| RecommendationError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let limit: i32 = query.get("limit")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20)
        .clamp(1, 100);

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;

    let items = sqlx::query_as::<_, RecommendedItem>(
        r#"
        WITH daily_interactions AS (
            SELECT 
                p.id as product_id,
                p.category_id,
                COUNT(*) as interactions,
                RANK() OVER (ORDER BY COUNT(*) DESC) as trend_rank
            FROM products p
            JOIN product_interactions pi ON pi.product_id = p.id AND pi.tenant_id = $1
            WHERE p.tenant_id = $1
                AND pi.created_at > NOW() - INTERVAL '7 days'
                AND ($2::uuid IS NULL OR p.category_id = $2::uuid)
            GROUP BY p.id, p.category_id
        )
        SELECT 
            di.product_id,
            di.category_id,
            di.interactions::float as score,
            'Trending' as reason,
            jsonb_build_object(
                'trend_rank', di.trend_rank,
                'recommendation_type', 'trending'
            ) as metadata,
            di.trend_rank as rank
        FROM daily_interactions di
        ORDER BY di.trend_rank
        LIMIT $3
        "#
    )
    .bind(tenant_id)
    .bind(query.get("category_id").and_then(|s| Uuid::parse_str(s).ok()))
    .bind(limit)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| RecommendationError::Database(e.to_string()))?;
    let _ = tx.commit().await;

    let total = items.len() as i64;
    Ok(HttpResponse::Ok().json(RecommendationsResponse {
        algorithm_version: "v4.0_trending".to_string(),
        algorithm: RecommendationAlgorithm::Trending,
        items,
        pagination: PaginationInfo {
            limit,
            offset: 0,
            total,
            pages: 1,
        },
        metadata: RecommendationMetadata {
            computation_time_ms: 0,
            cache_hit: false,
            alternative_count: 0,
            algorithm_version: "v4.0_trending".to_string(),
            model_metadata: None,
        },
    }))
}

#[utoipa::path(
    get,
    path = "/recommendations/similar/{product_id}",
    params(
        ("product_id" = Uuid, Path, description = "Product ID to find similar items for"),
        ("limit" = Option<i32>, Query, description = "Max results")
    ),
    responses(
        (status = 200, description = "Similar products", body = RecommendationsResponse)
    )
)]
// Fix 2: Real rank from ROW_NUMBER() instead of hardcoded 1
pub async fn get_similar_products(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    query: web::Query<HashMap<String, String>>,
    req: HttpRequest,
) -> Result<impl Responder, RecommendationError> {
    let product_id = path.into_inner();
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .ok_or_else(|| RecommendationError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let limit: i32 = query.get("limit")
        .and_then(|s| s.parse().ok())
        .unwrap_or(10)
        .clamp(1, 50);

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id)
        .await
        .map_err(|e| RecommendationError::Database(e.to_string()))?;

    let items = sqlx::query_as::<_, RecommendedItem>(
        r#"
        WITH seed_vector AS (
            SELECT feature_vector 
            FROM product_ml_features 
            WHERE tenant_id = $1 AND product_id = $2
        ),
        similar_products AS (
            SELECT 
                pf.product_id,
                p.category_id,
                (1 - (pf.feature_vector <=> (SELECT feature_vector FROM seed_vector))) as similarity
            FROM product_ml_features pf
            JOIN products p ON p.id = pf.product_id AND p.tenant_id = $1
            WHERE pf.tenant_id = $1 AND pf.product_id != $2
                AND (1 - (pf.feature_vector <=> (SELECT feature_vector FROM seed_vector))) > 0.2
            ORDER BY similarity DESC
            LIMIT $3
        )
        SELECT
            sp.product_id,
            sp.category_id,
            sp.similarity as score,
            'ContentBased' as reason,
            jsonb_build_object(
                'similarity_score', sp.similarity,
                'recommendation_type', 'similar_products'
            ) as metadata,
            ROW_NUMBER() OVER (ORDER BY sp.similarity DESC) as rank
        FROM similar_products sp
        "#
    )
    .bind(tenant_id)
    .bind(product_id)
    .bind(limit)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| RecommendationError::Database(e.to_string()))?;
    let _ = tx.commit().await;

    let total = items.len() as i64;
    Ok(HttpResponse::Ok().json(RecommendationsResponse {
        algorithm_version: "v4.0_similarity".to_string(),
        algorithm: RecommendationAlgorithm::ContentBased,
        items,
        pagination: PaginationInfo {
            limit,
            offset: 0,
            total,
            pages: 1,
        },
        metadata: RecommendationMetadata {
            computation_time_ms: 0,
            cache_hit: false,
            alternative_count: 0,
            algorithm_version: "v4.0_similarity".to_string(),
            model_metadata: None,
        },
    }))
}

// ============================================================================
// App Configuration (Fix 7: Service Registration)
// ============================================================================
// In your main.rs or app setup, register the service once at startup:
//
//   let pool = create_db_pool().await;
//   let model_endpoint = "https://ml-service:8080".to_string();
//   let service = RecommendationService::new(pool, model_endpoint);
//   
//   App::new()
//       .app_data(web::Data::new(service))
//       .configure(recommendations::configure)
//       // ... other routes
