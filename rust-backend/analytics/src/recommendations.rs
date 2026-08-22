use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct RecommendationQuery {
    pub buyer_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub limit: Option<i32>,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct RecommendedCategory {
    pub category_id: Uuid,
    pub similarity_score: f64,
}

#[derive(Serialize, ToSchema)]
pub struct RecommendationsResponse {
    pub algorithm_version: String,
    pub items: Vec<RecommendedCategory>,
}

#[utoipa::path(
    get,
    path = "/recommendations/feed",
    params(
        ("buyer_id" = Option<Uuid>, Query, description = "Filter by user ID"),
        ("category_id" = Option<Uuid>, Query, description = "Seed category for item-to-item recommendation"),
        ("limit" = Option<i32>, Query, description = "Max results")
    ),
    responses((status = 200, description = "Recommendations feed", body = RecommendationsResponse))
)]
pub async fn get_personalized_feed(
    pool: web::Data<PgPool>,
    query: web::Query<RecommendationQuery>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let tenant_id = match req.extensions().get::<TenantContext>() {
        Some(ctx) => ctx.tenant_id,
        None => {
            return Ok(HttpResponse::Unauthorized()
                .json(serde_json::json!({"error": "Missing Tenant Context"})))
        }
    };
    let limit = query.limit.unwrap_or(10).min(50) as i64;

    // Core Logic: Real Recommendations using pgvector
    // If a buyer_id is provided, we fetch their feature_vector from category_ml_features
    // Then we do an order by `<->` (L2 distance or cosine distance) to find similar categories

    let items = if let Some(buyer_id) = query.buyer_id {
        // Query semantic neighbors based on buyer's ML feature vector using ivfflat / hnsw
        let q = r#"
            WITH user_vector AS (
                SELECT feature_vector FROM category_ml_features 
                WHERE tenant_id = $1 AND buyer_id = $2 
                LIMIT 1
            )
            SELECT category_id, (1 - (feature_vector <=> (SELECT feature_vector FROM user_vector))) as similarity_score
            FROM category_ml_features
            WHERE tenant_id = $1 AND buyer_id != $2
            ORDER BY feature_vector <=> (SELECT feature_vector FROM user_vector)
            LIMIT $3
        "#;

        match sqlx::query_as::<_, RecommendedCategory>(q)
            .bind(tenant_id)
            .bind(buyer_id)
            .bind(limit)
            .fetch_all(pool.get_ref())
            .await
        {
            Ok(res) => res,
            Err(e) => {
                tracing::error!("Vector search failed: {:?}", e);
                vec![]
            }
        }
    } else if let Some(category_id) = query.category_id {
        // Item-to-item similarity
        let q = r#"
            WITH seed_vector AS (
                SELECT feature_vector FROM category_ml_features 
                WHERE tenant_id = $1 AND category_id = $2 
                LIMIT 1
            )
            SELECT category_id, (1 - (feature_vector <=> (SELECT feature_vector FROM seed_vector))) as similarity_score
            FROM category_ml_features
            WHERE tenant_id = $1 AND category_id != $2
            ORDER BY feature_vector <=> (SELECT feature_vector FROM seed_vector)
            LIMIT $3
        "#;

        match sqlx::query_as::<_, RecommendedCategory>(q)
            .bind(tenant_id)
            .bind(category_id)
            .bind(limit)
            .fetch_all(pool.get_ref())
            .await
        {
            Ok(res) => res,
            Err(e) => {
                tracing::error!("Item-to-item Vector search failed: {:?}", e);
                vec![]
            }
        }
    } else {
        vec![]
    };

    Ok(HttpResponse::Ok().json(RecommendationsResponse {
        algorithm_version: "v3.0_pgvector_cosine".to_string(),
        items,
    }))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/recommendations").route("/feed", web::get().to(get_personalized_feed)),
    );
}
