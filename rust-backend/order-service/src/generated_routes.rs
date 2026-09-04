use actix_web::{web, HttpResponse, Responder};
use crate::generated_models::*;

pub async fn carts_collaborate(_req: web::Json<CartsCollaborateRequest>) -> impl Responder {
    // TODO: Implement actual business logic
    let res: CartsCollaborateResponse = serde_json::from_str(r#"{"target":500000,"achieved":425000,"progress_percent":85}"#).unwrap();
    HttpResponse::Ok().json(res)
}

pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {
    cfg.route("/api/v1/quotas/current", web::get().to(carts_collaborate));
}
