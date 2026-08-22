use actix_web::{web, HttpResponse, Responder, HttpMessage, HttpRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::PgPool;
use utoipa::{ToSchema};
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;

#[derive(Deserialize, ToSchema)]
pub struct TranslationRequest {
    pub product_id: Uuid,
    pub language_code: String,
    pub title: String,
    pub description: String,
}

#[derive(Serialize, ToSchema)]
pub struct TranslationResponse {
    pub product_id: Uuid,
    pub language_code: String,
    pub title: String,
    pub description: String,
}

#[utoipa::path(
    post,
    path = "/translations",
    request_body = TranslationRequest,
    responses(
        (status = 201, description = "Translation added", body = TranslationResponse)
    )
)]
pub async fn add_translation(
    pool: web::Data<PgPool>,
    req_body: web::Json<TranslationRequest>,
    req: HttpRequest,
) -> impl Responder {
    let tenant_id = req.extensions().get::<TenantContext>().map(|c| c.tenant_id).unwrap_or_else(Uuid::new_v4);
    
    let query = r#"
        INSERT INTO product_translations (product_id, language_code, title, description)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (product_id, language_code) DO UPDATE
        SET title = EXCLUDED.title, description = EXCLUDED.description
        RETURNING product_id, language_code, title, description
    "#;

    match sqlx::query_as::<_, (Uuid, String, String, String)>(query)
        .bind(req_body.product_id)
        .bind(&req_body.language_code)
        .bind(&req_body.title)
        .bind(&req_body.description)
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(row) => {
            let res = TranslationResponse { product_id: row.0, language_code: row.1, title: row.2, description: row.3 };
            HttpResponse::Created().json(res)
        }
        Err(e) => {
            eprintln!("Failed to add translation: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/translations")
            .route(web::post().to(add_translation))
    );
}
