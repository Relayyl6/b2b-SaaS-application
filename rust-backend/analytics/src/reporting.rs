use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct CreateReportRequest {
    pub name: String,
    pub description: Option<String>,
    pub report_type: String,
    pub configuration: serde_json::Value,
    pub schedule: Option<String>,
}

#[derive(Serialize, ToSchema)]
pub struct ReportResponse {
    pub id: Uuid,
    pub name: String,
    pub report_type: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, ToSchema)]
pub struct TaskResponse {
    pub task_id: Uuid,
    pub status: String,
}

#[utoipa::path(
    post,
    path = "/reports",
    request_body = CreateReportRequest,
    responses(
        (status = 201, description = "Report created", body = ReportResponse)
    )
)]
pub async fn create_report(
    pool: web::Data<PgPool>,
    req_body: web::Json<CreateReportRequest>,
    req: HttpRequest,
) -> impl Responder {
    let report_id = Uuid::new_v4();
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .map(|c| c.tenant_id)
        .unwrap_or_else(Uuid::new_v4);

    let query = r#"
        INSERT INTO saved_reports (id, tenant_id, name, description, report_type, configuration, schedule)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, report_type, created_at
    "#;

    match sqlx::query_as::<_, (Uuid, String, String, DateTime<Utc>)>(query)
        .bind(report_id)
        .bind(tenant_id)
        .bind(&req_body.name)
        .bind(&req_body.description)
        .bind(&req_body.report_type)
        .bind(&req_body.configuration)
        .bind(&req_body.schedule)
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(row) => {
            let res = ReportResponse {
                id: row.0,
                name: row.1,
                report_type: row.2,
                status: "created".to_string(),
                created_at: row.3,
            };
            HttpResponse::Created().json(res)
        }
        Err(e) => {
            eprintln!("Failed to create report: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    post,
    path = "/reports/{report_id}/generate",
    responses(
        (status = 202, description = "Report generation queued", body = TaskResponse)
    )
)]
pub async fn generate_report_now(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> impl Responder {
    let report_id = path.into_inner();
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .map(|c| c.tenant_id)
        .unwrap_or_else(Uuid::new_v4);

    let task_id = Uuid::new_v4();
    let query = r#"
        INSERT INTO report_generation_tasks (id, tenant_id, report_id, status)
        VALUES ($1, $2, $3, 'pending')
        RETURNING id
    "#;

    match sqlx::query_as::<_, (Uuid,)>(query)
        .bind(task_id)
        .bind(tenant_id)
        .bind(report_id)
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(_) => {
            let res = TaskResponse {
                task_id,
                status: "pending".to_string(),
            };
            HttpResponse::Accepted().json(res)
        }
        Err(e) => {
            eprintln!("Failed to queue report generation: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/reports")
            .route("", web::post().to(create_report))
            .route("/{report_id}/generate", web::post().to(generate_report_now)),
    );
}
