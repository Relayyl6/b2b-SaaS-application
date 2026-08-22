use actix_web::{web, HttpResponse, Responder, HttpMessage, HttpRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::{PgPool, Row};
use utoipa::ToSchema;
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;
use sha2::{Sha256, Digest};

#[derive(Deserialize, ToSchema)]
pub struct CreateAuditLogRequest {
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub details: Option<serde_json::Value>,
}

#[derive(Deserialize, ToSchema)]
pub struct AuditLogRequest {
    pub limit: Option<i64>,
}

#[derive(Serialize, ToSchema)]
pub struct AuditLogResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub user_id: Option<Uuid>,
    pub action: String,
    pub entity_type: String,
    pub entity_id: Option<Uuid>,
    pub prev_hash: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[utoipa::path(
    post,
    path = "/audit",
    request_body = CreateAuditLogRequest,
    responses((status = 201, description = "Audit log created"))
)]
pub async fn create_audit_log(
    pool: web::Data<PgPool>,
    req_body: web::Json<CreateAuditLogRequest>,
    req: HttpRequest,
) -> impl Responder {
    let tenant_id = match req.extensions().get::<TenantContext>() {
        Some(ctx) => ctx.tenant_id,
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Missing Tenant Context"})),
    };

    let user_id = req.extensions().get::<TenantContext>().map(|c| c.user_id).flatten();

    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(_) => return HttpResponse::InternalServerError().finish(),
    };

    // Advanced logic: Cryptographic chain linking
    let prior_row = sqlx::query(
        "SELECT id, action, created_at FROM audit_logs WHERE tenant_id = $1 ORDER BY created_at DESC LIMIT 1 FOR UPDATE"
    )
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await;

    let prev_hash = match prior_row {
        Ok(Some(row)) => {
            let id: Uuid = row.get("id");
            let action: String = row.get("action");
            let created_at: DateTime<Utc> = row.get("created_at");
            let content = format!("{}:{}:{}", id, action, created_at.timestamp());
            let mut hasher = Sha256::new();
            hasher.update(content.as_bytes());
            Some(hex::encode(hasher.finalize()))
        },
        _ => None,
    };

    let id = Uuid::new_v4();
    let query = r#"
        INSERT INTO audit_logs (id, tenant_id, user_id, action, entity_type, entity_id, prev_hash, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
    "#;

    match sqlx::query(query)
        .bind(id)
        .bind(tenant_id)
        .bind(user_id)
        .bind(&req_body.action)
        .bind(&req_body.entity_type)
        .bind(req_body.entity_id)
        .bind(&prev_hash)
        .execute(&mut *tx)
        .await
    {
        Ok(_) => {
            let _ = tx.commit().await;
            HttpResponse::Created().json(serde_json::json!({"id": id}))
        },
        Err(e) => {
            eprintln!("Failed to create audit log: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

#[utoipa::path(
    get,
    path = "/audit",
    params(
        ("limit" = Option<i64>, Query, description = "Number of records to fetch")
    ),
    responses(
        (status = 200, description = "List of audit logs", body = Vec<AuditLogResponse>)
    )
)]
pub async fn get_audit_logs(
    pool: web::Data<PgPool>,
    req_query: web::Query<AuditLogRequest>,
    req: HttpRequest,
) -> impl Responder {
    let tenant_id = match req.extensions().get::<TenantContext>() {
        Some(ctx) => ctx.tenant_id,
        None => return HttpResponse::Unauthorized().json(serde_json::json!({"error": "Missing Tenant Context"})),
    };
    let limit = req_query.limit.unwrap_or(50);

    let query = r#"
        SELECT id, tenant_id, user_id, action, entity_type, entity_id, prev_hash, created_at
        FROM audit_logs
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        LIMIT $2
    "#;

    match sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, String, Option<Uuid>, Option<String>, DateTime<Utc>)>(query)
        .bind(tenant_id)
        .bind(limit)
        .fetch_all(pool.get_ref())
        .await
    {
        Ok(rows) => {
            let logs: Vec<AuditLogResponse> = rows.into_iter().map(|row| AuditLogResponse {
                id: row.0, tenant_id: row.1, user_id: row.2, action: row.3, entity_type: row.4, entity_id: row.5, prev_hash: row.6, created_at: row.7
            }).collect();
            HttpResponse::Ok().json(logs)
        }
        Err(e) => {
            eprintln!("Failed to fetch audit logs: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::resource("/audit")
            .route(web::post().to(create_audit_log))
            .route(web::get().to(get_audit_logs))
    );
}
