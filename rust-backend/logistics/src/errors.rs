use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum LogisticsError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for LogisticsError {
    fn error_response(&self) -> HttpResponse {
        match self {
            LogisticsError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            LogisticsError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            LogisticsError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
