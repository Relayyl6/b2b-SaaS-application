use actix_web::{HttpResponse, ResponseError};

#[derive(Debug, thiserror::Error)]
pub enum RecommendationError {
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("validation error: {0}")]
    Validation(String),
    #[error("database error: {0}")]
    Database(String),
    #[error("external service error: {0}")]
    ExternalService(String),
    #[error("error: {0}")]
    General(String),
}

impl ResponseError for RecommendationError {
    fn error_response(&self) -> HttpResponse {
        match self {
            RecommendationError::Unauthorized(msg) => {
                HttpResponse::Unauthorized().json(serde_json::json!({ "error": msg }))
            }
            RecommendationError::Validation(msg) => {
                HttpResponse::BadRequest().json(serde_json::json!({ "error": msg }))
            }
            RecommendationError::Database(msg) => {
                tracing::error!("database error: {msg}");
                HttpResponse::InternalServerError()
                    .json(serde_json::json!({ "error": "internal error" }))
            }
            RecommendationError::ExternalService(msg) => {
                tracing::error!("external service error: {msg}");
                HttpResponse::BadGateway()
                    .json(serde_json::json!({ "error": "upstream service error" }))
            }
            RecommendationError::General(msg) => {
                tracing::error!("recommendation error: {msg}");
                HttpResponse::InternalServerError()
                    .json(serde_json::json!({ "error": "internal error" }))
            }
        }
    }
}
