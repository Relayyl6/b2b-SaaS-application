use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum PaymentsError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for PaymentsError {
    fn error_response(&self) -> HttpResponse {
        match self {
            PaymentsError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            PaymentsError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            PaymentsError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
