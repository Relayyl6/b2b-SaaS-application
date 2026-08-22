use thiserror::Error;
use actix_web::{HttpResponse, ResponseError};

#[derive(Debug, Error)]
pub enum TenantError {
    #[error("Tenant not found")] NotFound,
    #[error("Tenant already exists")] Conflict,
    #[error("Invalid request: {0}")] Validation(String),
    #[error("Database error: {0}")] Database(#[from] sqlx::Error),
    #[error("Internal server error")] Internal,
}

impl ResponseError for TenantError {
    fn error_response(&self) -> HttpResponse {
        match self {
            TenantError::NotFound => HttpResponse::NotFound().json(serde_json::json!({ "error": "Tenant not found" })),
            TenantError::Conflict => HttpResponse::Conflict().json(serde_json::json!({ "error": "Tenant already exists" })),
            TenantError::Validation(msg) => HttpResponse::BadRequest().json(serde_json::json!({ "error": msg })),
            _ => HttpResponse::InternalServerError().json(serde_json::json!({ "error": "Internal server error" })),
        }
    }
}
