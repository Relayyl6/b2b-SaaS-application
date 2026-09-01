use actix_web::{HttpResponse, ResponseError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum NotificationsError {
    #[error("Internal server error")]
    InternalError,
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("Not found")]
    NotFound,
}

impl ResponseError for NotificationsError {
    fn error_response(&self) -> HttpResponse {
        match self {
            NotificationsError::InternalError => HttpResponse::InternalServerError().json("Internal Server Error"),
            NotificationsError::BadRequest(ref msg) => HttpResponse::BadRequest().json(msg),
            NotificationsError::NotFound => HttpResponse::NotFound().json("Not Found"),
        }
    }
}
