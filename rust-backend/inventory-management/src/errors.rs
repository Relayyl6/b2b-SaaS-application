use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum InventoryManagementError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for InventoryManagementError {
    fn error_response(&self) -> HttpResponse {
        match self {
            InventoryManagementError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            InventoryManagementError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            InventoryManagementError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
