use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::str::FromStr;
use tracing::error;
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

// Allowed report types, checked explicitly instead of trusting client input
// verbatim — this string likely drives which generator code path runs
// downstream, so an unrecognized value should fail here, not there.
const ALLOWED_REPORT_TYPES: &[&str] = &["sales", "inventory", "customer", "financial", "custom"];

#[utoipa::path(
    post,
    path = "/reports",
    request_body = CreateReportRequest,
    responses(
        (status = 201, description = "Report created", body = ReportResponse),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn create_report(
    pool: web::Data<PgPool>,
    req_body: web::Json<CreateReportRequest>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    // Never fabricate a tenant on missing context — that's an auth bypass,
    // not a fallback. Reject the request instead.
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .map(|c| c.tenant_id)
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing tenant context"))?;

    if req_body.name.trim().is_empty() {
        return Err(actix_web::error::ErrorBadRequest("name cannot be empty"));
    }
    if !ALLOWED_REPORT_TYPES.contains(&req_body.report_type.as_str()) {
        return Err(actix_web::error::ErrorBadRequest(format!(
            "invalid report_type; expected one of {:?}",
            ALLOWED_REPORT_TYPES
        )));
    }
    if let Some(schedule) = &req_body.schedule {
        if cron::Schedule::from_str(schedule).is_err() {
            // Using the `cron` crate here as an example validator — swap for
            // whatever your scheduler actually parses. The point is: don't
            // let an unparseable cron string reach the scheduler at all.
            return Err(actix_web::error::ErrorBadRequest("invalid cron schedule expression"));
        }
    }

    let report_id = Uuid::new_v4();
    let query = r#"
        INSERT INTO saved_reports (id, tenant_id, name, description, report_type, configuration, schedule)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, report_type, created_at
    "#;

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id)
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("failed to start transaction"))?;

    let row = sqlx::query_as::<_, (Uuid, String, String, DateTime<Utc>)>(query)
        .bind(report_id)
        .bind(tenant_id)
        .bind(&req_body.name)
        .bind(&req_body.description)
        .bind(&req_body.report_type)
        .bind(&req_body.configuration)
        .bind(&req_body.schedule)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            error!("failed to create report for tenant {}: {}", tenant_id, e);
            actix_web::error::ErrorInternalServerError("failed to create report")
        })?;
    tx.commit()
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("failed to commit report"))?;

    Ok(HttpResponse::Created().json(ReportResponse {
        id: row.0,
        name: row.1,
        report_type: row.2,
        status: "created".to_string(),
        created_at: row.3,
    }))
}

#[utoipa::path(
    post,
    path = "/reports/{report_id}/generate",
    responses(
        (status = 202, description = "Report generation queued", body = TaskResponse),
        (status = 401, description = "Unauthorized"),
        (status = 404, description = "Report not found"),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn generate_report_now(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .map(|c| c.tenant_id)
        .ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing tenant context"))?;

    let report_id = path.into_inner();

    // Verify the report exists AND belongs to this tenant before queuing
    // work against it — otherwise any authenticated caller could enqueue
    // generation for a report_id belonging to a different tenant just by
    // guessing/enumerating UUIDs, since the INSERT below never checked.
    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id)
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("internal error"))?;

    let exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM saved_reports WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(report_id)
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        error!("failed to look up report {}: {}", report_id, e);
        actix_web::error::ErrorInternalServerError("internal error")
    })?;

    if !exists {
        let _ = tx.rollback().await;
        return Err(actix_web::error::ErrorNotFound("report not found"));
    }

    let task_id = Uuid::new_v4();
    let query = r#"
        INSERT INTO report_generation_tasks (id, tenant_id, report_id, status)
        VALUES ($1, $2, $3, 'pending')
        RETURNING id
    "#;

    sqlx::query_as::<_, (Uuid,)>(query)
        .bind(task_id)
        .bind(tenant_id)
        .bind(report_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| {
            error!("failed to queue report generation for {}: {}", report_id, e);
            actix_web::error::ErrorInternalServerError("failed to queue report generation")
        })?;
    tx.commit()
        .await
        .map_err(|_| actix_web::error::ErrorInternalServerError("failed to commit report task"))?;

    Ok(HttpResponse::Accepted().json(TaskResponse {
        task_id,
        status: "pending".to_string(),
    }))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    use platform::middleware::RequirePermission;
    cfg.service(
        web::scope("/reports")
            .route(
                "",
                web::post()
                    .to(create_report)
                    .wrap(RequirePermission::new("analytics:write")),
            )
            .route(
                "/{report_id}/generate",
                web::post()
                    .to(generate_report_now)
                    .wrap(RequirePermission::new("analytics:write")),
            ),
    );
}