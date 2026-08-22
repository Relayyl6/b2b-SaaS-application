use actix_web::{web, HttpResponse, Responder, HttpMessage, HttpRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::PgPool;
use utoipa::{ToSchema};
use platform::tenant::TenantContext;
use crate::redis_pub::RedisPublisher;
use chrono::Utc;
use crate::models::ProductEvent;

#[derive(Deserialize, ToSchema)]
pub struct VectorSearchRequest {
    pub embedding: Vec<f32>,
    pub limit: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct SearchResult {
    pub product_id: Uuid,
    pub similarity: f64,
}

#[utoipa::path(
    post,
    path = "/search/products",
    request_body = VectorSearchRequest,
    responses(
        (status = 200, description = "Search results", body = Vec<SearchResult>)
    )
)]
pub async fn search_products(
    pool: web::Data<PgPool>,
    redis_pub: web::Data<RedisPublisher>,
    req_body: web::Json<VectorSearchRequest>,
    req: HttpRequest,
) -> impl Responder {
    let tenant_ctx = match req.extensions().get::<TenantContext>() {
        Some(ctx) => ctx.clone(),
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Missing tenant context"})),
    };
    
    let tenant_id = tenant_ctx.tenant_id;
    let user_id = match tenant_ctx.user_id {
        Some(uid) => uid,
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "User authentication required"})),
    };

    let limit = req_body.limit.unwrap_or(10);
    // Formatting the vector as a string for pgvector parsing
    let vector_str = format!("[{}]", req_body.embedding.iter().map(|f| f.to_string()).collect::<Vec<_>>().join(","));

    // Multi-step transaction
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    if let Err(_) = tenant_ctx.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().finish();
    }

    match sqlx::query_as::<_, (Uuid, f64)>(
        "SELECT id, 1 - (embedding <=> $1::vector) as similarity FROM products WHERE embedding IS NOT NULL AND tenant_id = $2 ORDER BY embedding <=> $1::vector LIMIT $3"
    )
    .bind(vector_str)
    .bind(tenant_id)
    .bind(limit)
    .fetch_all(&mut *tx)
    .await {
        Ok(rows) => {
            let _ = tx.commit().await;
            
            let results: Vec<SearchResult> = rows.into_iter().map(|(id, sim)| SearchResult { product_id: id, similarity: sim }).collect();
            
            let event = ProductEvent {
                tenant_id: tenant_id,
                event_type: "product.vector_searched".to_string(),
                product_id: Uuid::default(), // No specific product id for search event
                supplier_id: Default::default(),
                ..Default::default()
            };
            redis_pub.publish_async("product.vector_searched", event);

            HttpResponse::Ok().json(results)
        }
        Err(e) => {
            eprintln!("Vector search error: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/search/products")
            .route(web::post().to(search_products))
    );
}

