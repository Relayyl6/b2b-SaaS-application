use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProductCatalogError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for ProductCatalogError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ProductCatalogError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            ProductCatalogError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            ProductCatalogError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
