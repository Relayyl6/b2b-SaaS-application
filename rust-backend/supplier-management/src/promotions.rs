use actix_web::{web, HttpResponse, Responder, HttpRequest, HttpMessage};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::PgPool;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;

#[derive(Deserialize, ToSchema)]
pub struct CreatePromotionRequest {
    pub supplier_id: Uuid,
    pub promo_code: String,
    pub discount_type: String,
    pub discount_value: f64,
    pub min_spend: Option<f64>,
    pub is_stackable: bool,
    pub total_budget: Option<f64>,
    pub start_date: DateTime<Utc>,
    pub end_date: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct PromotionResponse {
    pub id: Uuid,
    pub promo_code: String,
    pub status: String,
    pub conflicts_detected: bool,
}

#[utoipa::path(
    post,
    path = "/promotions",
    request_body = CreatePromotionRequest,
    responses(
        (status = 201, description = "Promotion created", body = PromotionResponse)
    )
)]
pub async fn create_promotion(
    pool: web::Data<PgPool>,
    req_body: web::Json<CreatePromotionRequest>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let promo_id = Uuid::new_v4();
    let tenant_id = req.extensions().get::<TenantContext>().map(|c| c.tenant_id).ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing tenant ID"))?;

    // ADVANCED LOGIC 1: Conflict & Stackability Resolution Engine
    // If a promotion is not stackable, we must ensure the supplier doesn't already have an active non-stackable promo
    let mut conflicts_detected = false;
    if !req_body.is_stackable {
        let active_conflict_query = r#"
            SELECT id FROM supplier_promotions 
            WHERE tenant_id = $1 AND supplier_id = $2 
            AND is_stackable = FALSE
            AND start_date <= $4 AND end_date >= $3
            AND status = 'active'
        "#;
        
        let conflicting_ids: Vec<(Uuid,)> = sqlx::query_as(active_conflict_query)
            .bind(tenant_id)
            .bind(req_body.supplier_id)
            .bind(req_body.start_date)
            .bind(req_body.end_date)
            .fetch_all(pool.get_ref())
            .await
            .unwrap_or_default();
            
        if !conflicting_ids.is_empty() {
            let ids: Vec<Uuid> = conflicting_ids.into_iter().map(|row| row.0).collect();
            conflicts_detected = true;
            tracing::warn!("Promo {} conflicts with existing non-stackable promos.", req_body.promo_code);
            return Ok(HttpResponse::Conflict().json(serde_json::json!({
                "error": "Cannot create overlapping non-stackable promotions for this supplier.",
                "conflicting_promotion_ids": ids
            })));
        }
    }

    // ADVANCED LOGIC 2: Budget Caps & Insert
    let query = r#"
        INSERT INTO supplier_promotions (id, supplier_id, tenant_id, promo_code, discount_type, discount_value, min_spend, is_stackable, total_budget, start_date, end_date)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
        RETURNING id, promo_code
    "#;

    match sqlx::query_as::<_, (Uuid, String)>(query)
        .bind(promo_id)
        .bind(req_body.supplier_id)
        .bind(tenant_id)
        .bind(&req_body.promo_code)
        .bind(&req_body.discount_type)
        .bind(req_body.discount_value)
        .bind(req_body.min_spend)
        .bind(req_body.is_stackable)
        .bind(req_body.total_budget)
        .bind(req_body.start_date)
        .bind(req_body.end_date)
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(row) => {
            let res = PromotionResponse { id: row.0, promo_code: row.1, status: "active".to_string(), conflicts_detected };
            Ok(HttpResponse::Created().json(res))
        }
        Err(e) => {
            tracing::error!("Failed to create promotion: {}", e);
            Ok(HttpResponse::InternalServerError().finish())
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/promotions")
            .route(web::post().to(create_promotion))
    );
}
