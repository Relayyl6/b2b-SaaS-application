use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum OrderServiceError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for OrderServiceError {
    fn error_response(&self) -> HttpResponse {
        match self {
            OrderServiceError::InternalError => {
                HttpResponse::InternalServerError().json("Internal Server Error")
            }
            OrderServiceError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            OrderServiceError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
