use actix_web::{HttpResponse, ResponseError};
use uuid::Uuid;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SupplierError {
    #[error("Supplier not found: {0}")]
    NotFound(Uuid),
    
    #[error("Validation error: {0}")]
    Validation(String),
    
    #[error("Conflict: {0}")]
    Conflict(String),
    
    #[error("Database error: {0}")]
    Database(String),
    
    #[error("Event publication error: {0}")]
    EventPublish(String),
    
    #[error("Webhook delivery error: {0}")]
    WebhookDelivery(String),
    
    #[error("Unauthorized: {0}")]
    Unauthorized(String),
    
    #[error("Rate limited")]
    RateLimited,
    
    #[error("Internal error: {0}")]
    Internal(String),
}

impl ResponseError for SupplierError {
    fn error_response(&self) -> HttpResponse {
        match self {
            SupplierError::NotFound(id) => {
                HttpResponse::NotFound().json(serde_json::json!({
                    "error": "not_found",
                    "message": format!("Supplier not found: {}", id),
                    "supplier_id": id
                }))
            }
            SupplierError::Validation(msg) => {
                HttpResponse::BadRequest().json(serde_json::json!({
                    "error": "validation_error",
                    "message": msg
                }))
            }
            SupplierError::Conflict(msg) => {
                HttpResponse::Conflict().json(serde_json::json!({
                    "error": "conflict",
                    "message": msg
                }))
            }
            SupplierError::Database(msg) => {
                tracing::error!("Database error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "database_error",
                    "message": "A database error occurred"
                }))
            }
            SupplierError::EventPublish(msg) => {
                tracing::error!("Event publish error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "event_publish_error",
                    "message": "Failed to publish event"
                }))
            }
            SupplierError::WebhookDelivery(msg) => {
                HttpResponse::BadGateway().json(serde_json::json!({
                    "error": "webhook_delivery_error",
                    "message": msg
                }))
            }
            SupplierError::Unauthorized(msg) => {
                HttpResponse::Unauthorized().json(serde_json::json!({
                    "error": "unauthorized",
                    "message": msg
                }))
            }
            SupplierError::RateLimited => {
                HttpResponse::TooManyRequests().json(serde_json::json!({
                    "error": "rate_limited",
                    "message": "Too many requests"
                }))
            }
            SupplierError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "internal_error",
                    "message": "An internal error occurred"
                }))
            }
        }
    }
}
