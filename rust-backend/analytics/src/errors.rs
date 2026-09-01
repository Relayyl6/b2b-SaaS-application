use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AnalyticsError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for AnalyticsError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AnalyticsError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            AnalyticsError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            AnalyticsError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
