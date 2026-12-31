use actix_web::{web, HttpResponse, Responder};
use chrono::{DateTime, Utc};
use platform::errors::AppError;
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use utoipa::ToSchema;
use uuid::Uuid;
use validator::{Validate, ValidationError};

// ============================================================================
// Constants
// ============================================================================

const DEFAULT_PAGE_SIZE: i64 = 20;
const MAX_PAGE_SIZE: i64 = 100;

const VALID_ALGORITHMS: &[&str] = &[
    "collaborative_filtering",
    "content_based",
    "hybrid",
    "personalized",
    "popularity",
    "trending",
];

const VALID_STATUSES: &[&str] = &["draft", "active", "paused", "archived"];

// ============================================================================
// DTOs
// ============================================================================

#[derive(Debug, Deserialize, ToSchema, Validate)]
pub struct CreateRecommendationConfigRequest {
    #[validate(length(min = 1, max = 255, message = "name must be 1-255 chars"))]
    pub name: String,

    #[validate(length(min = 1, max = 100, message = "algorithm must be 1-100 chars"), custom(function = "validate_algorithm_field"))]
    pub algorithm: String,

    pub target_audience: Option<Value>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Deserialize, ToSchema, Validate, Default)]
pub struct UpdateRecommendationConfigRequest {
    #[validate(length(min = 1, max = 255))]
    pub name: Option<String>,

    #[validate(length(min = 1, max = 100), custom(function = "validate_algorithm_field"))]
    pub algorithm: Option<String>,

    #[validate(custom(function = "validate_status_field"))]
    pub status: Option<String>,
    
    pub target_audience: Option<Value>,
    pub metadata: Option<Value>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ListRecommendationConfigsQuery {
    /// Page number (1-indexed)
    #[serde(default = "default_page")]
    pub page: i64,
    /// Items per page (max 100)
    #[serde(default = "default_page_size")]
    pub page_size: i64,
    /// Filter by status
    pub status: Option<String>,
    /// Filter by algorithm
    pub algorithm: Option<String>,
    /// Case-insensitive search on name
    pub search: Option<String>,
    /// Sort field: created_at | updated_at | name
    #[serde(default = "default_sort_by")]
    pub sort_by: String,
    /// Sort order: asc | desc
    #[serde(default = "default_sort_order")]
    pub sort_order: String,
}

fn default_page() -> i64 { 1 }
fn default_page_size() -> i64 { DEFAULT_PAGE_SIZE }
fn default_sort_by() -> String { "created_at".to_string() }
fn default_sort_order() -> String { "desc".to_string() }

#[derive(Debug, Serialize, ToSchema, FromRow, Clone)]
pub struct RecommendationConfig {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub algorithm: String,
    pub status: String,
    pub target_audience: Value,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct PaginatedResponse<T> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub page_size: i64,
    pub total_pages: i64,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct DeleteResponse {
    pub id: Uuid,
    pub deleted: bool,
}

// ============================================================================
// Validation Helpers
// ============================================================================

fn validate_algorithm_field(algorithm: &str) -> Result<(), ValidationError> {
    if VALID_ALGORITHMS.contains(&algorithm) {
        Ok(())
    } else {
        Err(ValidationError::new("invalid_algorithm"))
    }
}

fn validate_status_field(status: &str) -> Result<(), ValidationError> {
    if VALID_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(ValidationError::new("invalid_status"))
    }
}

fn validate_algorithm(algorithm: &str) -> Result<(), AppError> {
    if VALID_ALGORITHMS.contains(&algorithm) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "Invalid algorithm '{}'. Must be one of: {}",
            algorithm,
            VALID_ALGORITHMS.join(", ")
        )))
    }
}

fn validate_status(status: &str) -> Result<(), AppError> {
    if VALID_STATUSES.contains(&status) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "Invalid status '{}'. Must be one of: {}",
            status,
            VALID_STATUSES.join(", ")
        )))
    }
}

fn validate_sort(sort_by: &str, sort_order: &str) -> Result<(String, String), AppError> {
    let col = match sort_by {
        "created_at" => "created_at",
        "updated_at" => "updated_at",
        "name" => "name",
        other => {
            return Err(AppError::BadRequest(format!(
                "Invalid sort_by '{}'. Allowed: created_at, updated_at, name",
                other
            )))
        }
    };
    let ord = match sort_order.to_ascii_lowercase().as_str() {
        "asc" => "ASC",
        "desc" => "DESC",
        other => {
            return Err(AppError::BadRequest(format!(
                "Invalid sort_order '{}'. Allowed: asc, desc",
                other
            )))
        }
    };
    Ok((col.to_string(), ord.to_string()))
}

fn normalize_pagination_safe(page: i64, page_size: i64) -> Result<(i64, i64, i64), AppError> {
    let page = page.max(1);
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    
    // Checked arithmetic to prevent i64 overflow on massive offset requests
    let offset = page.checked_sub(1)
        .and_then(|p| p.checked_mul(page_size))
        .ok_or_else(|| AppError::BadRequest("Pagination offset overflow".to_string()))?;
        
    Ok((page, page_size, offset))
}

fn escape_like_pattern(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len() + 2);
    for c in input.chars() {
        match c {
            '%' | '_' | '\\' => {
                escaped.push('\\');
                escaped.push(c);
            }
            _ => escaped.push(c),
        }
    }
    escaped
}

fn validate_json_object(field: &str, value: &Option<Value>) -> Result<(), AppError> {
    if let Some(v) = value {
        if !v.is_object() {
            return Err(AppError::BadRequest(format!(
                "'{}' must be a JSON object",
                field
            )));
        }
    }
    Ok(())
}

// ============================================================================
// Handlers
// ============================================================================

/// Create a new recommendation configuration.
#[utoipa::path(
    post,
    path = "/api/v1/ai/recommendations",
    request_body = CreateRecommendationConfigRequest,
    responses(
        (status = 201, description = "Created", body = RecommendationConfig),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Duplicate name"),
    ),
    tag = "recommendation"
)]
pub async fn create_recommendation_config(
    req: web::Json<CreateRecommendationConfigRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<impl Responder, AppError> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    // Defense in depth
    validate_algorithm(&req.algorithm)?;
    validate_json_object("target_audience", &req.target_audience)?;
    validate_json_object("metadata", &req.metadata)?;

    let tenant_id = tenant_ctx.tenant_id;

    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;
    let config_id = Uuid::new_v4();

    let record = sqlx::query_as::<_, RecommendationConfig>(
        r#"
        INSERT INTO ai_recommendation_configs (
            id, tenant_id, name, algorithm, target_audience, metadata
        ) VALUES (
            $1, $2, $3, $4,
            COALESCE($5, '{}'::jsonb),
            COALESCE($6, '{}'::jsonb)
        )
        RETURNING *
        "#,
    )
    .bind(config_id)
    .bind(tenant_id)
    .bind(req.name.trim())
    .bind(&req.algorithm)
    .bind(&req.target_audience)
    .bind(&req.metadata)
    .fetch_one(&mut *__rls_tx)
    .await
    .map_err(map_db_error)?;

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Created().json(record))
}

/// List recommendation configurations with pagination and filtering.
#[utoipa::path(
    get,
    path = "/api/v1/ai/recommendations",
    params(
        ("page" = Option<i64>, Query, description = "Page (1-indexed)"),
        ("page_size" = Option<i64>, Query, description = "Items per page (max 100)"),
        ("status" = Option<String>, Query, description = "Filter by status"),
        ("algorithm" = Option<String>, Query, description = "Filter by algorithm"),
        ("search" = Option<String>, Query, description = "Case-insensitive search on name"),
        ("sort_by" = Option<String>, Query, description = "Sort field: created_at | updated_at | name"),
        ("sort_order" = Option<String>, Query, description = "Sort order: asc | desc"),
    ),
    responses(
        (status = 200, description = "OK", body = PaginatedResponse<RecommendationConfig>),
    ),
    tag = "recommendation"
)]
pub async fn list_recommendation_configs(
    query: web::Query<ListRecommendationConfigsQuery>,
    db: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<impl Responder, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;
    let (page, page_size, offset) = normalize_pagination_safe(query.page, query.page_size)?;
    let (sort_col, sort_ord) = validate_sort(&query.sort_by, &query.sort_order)?;

    if let Some(ref status) = query.status {
        validate_status(status)?;
    }
    if let Some(ref algo) = query.algorithm {
        validate_algorithm(algo)?;
    }

    let search_pattern = query
        .search
        .as_ref()
        .map(|s| format!("%{}%", escape_like_pattern(s.trim())));

    // Use dynamic SQL with parameters; columns/order come from whitelisted values.
    let sql = format!(
        r#"
        SELECT * FROM ai_recommendation_configs
        WHERE tenant_id = $1
          AND ($2::text IS NULL OR status = $2)
          AND ($3::text IS NULL OR algorithm = $3)
          AND ($4::text IS NULL OR name ILIKE $4)
        ORDER BY {} {}
        LIMIT $5 OFFSET $6
        "#,
        sort_col, sort_ord
    );

    let count_sql = r#"
        SELECT COUNT(*) FROM ai_recommendation_configs
        WHERE tenant_id = $1
          AND ($2::text IS NULL OR status = $2)
          AND ($3::text IS NULL OR algorithm = $3)
          AND ($4::text IS NULL OR name ILIKE $4)
    "#;

    let records = sqlx::query_as::<_, RecommendationConfig>(&sql)
        .bind(tenant_id)
        .bind(&query.status)
        .bind(&query.algorithm)
        .bind(&search_pattern)
        .bind(page_size)
        .bind(offset)
        .fetch_all(&mut *__rls_tx)
        .await
        .map_err(map_db_error)?;

    let total: i64 = sqlx::query_scalar(count_sql)
        .bind(tenant_id)
        .bind(&query.status)
        .bind(&query.algorithm)
        .bind(&search_pattern)
        .fetch_one(&mut *__rls_tx)
        .await
        .map_err(map_db_error)?;

    let total_pages = if page_size > 0 {
        (total + page_size - 1) / page_size
    } else {
        0
    };

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(PaginatedResponse {
        items: records,
        total,
        page,
        page_size,
        total_pages,
    }))
}

/// Fetch a single recommendation configuration by ID.
#[utoipa::path(
    get,
    path = "/api/v1/ai/recommendations/{id}",
    responses(
        (status = 200, description = "OK", body = RecommendationConfig),
        (status = 404, description = "Not found"),
    ),
    tag = "recommendation"
)]
pub async fn get_recommendation_config(
    path: web::Path<Uuid>,
    db: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<impl Responder, AppError> {
    let id = path.into_inner();
    let tenant_id = tenant_ctx.tenant_id;
    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;

    let record = sqlx::query_as::<_, RecommendationConfig>(
        "SELECT * FROM ai_recommendation_configs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(map_db_error)?;
    __rls_tx.commit().await.map_err(AppError::Database)?;

    record
        .map(|c| HttpResponse::Ok().json(c))
        .ok_or_else(|| AppError::NotFound("Recommendation config not found".to_string()))
}

/// Update a recommendation configuration.
#[utoipa::path(
    patch,
    path = "/api/v1/ai/recommendations/{id}",
    request_body = UpdateRecommendationConfigRequest,
    responses(
        (status = 200, description = "OK", body = RecommendationConfig),
        (status = 400, description = "Validation error"),
        (status = 404, description = "Not found"),
    ),
    tag = "recommendation"
)]
pub async fn update_recommendation_config(
    path: web::Path<Uuid>,
    req: web::Json<UpdateRecommendationConfigRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<impl Responder, AppError> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let id = path.into_inner();
    let tenant_id = tenant_ctx.tenant_id;

    // Defense in depth
    if let Some(ref algo) = req.algorithm {
        validate_algorithm(algo)?;
    }
    if let Some(ref status) = req.status {
        validate_status(status)?;
    }
    validate_json_object("target_audience", &req.target_audience)?;
    validate_json_object("metadata", &req.metadata)?;

    let name = req.name.as_ref().map(|s| s.trim().to_string());
    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;

    let record = sqlx::query_as::<_, RecommendationConfig>(
        r#"
        UPDATE ai_recommendation_configs
        SET
            name            = COALESCE($1, name),
            algorithm       = COALESCE($2, algorithm),
            status          = COALESCE($3, status),
            target_audience = COALESCE($4, target_audience),
            metadata        = COALESCE($5, metadata),
            updated_at      = NOW()
        WHERE id = $6 AND tenant_id = $7
        RETURNING *
        "#,
    )
    .bind(&name)
    .bind(&req.algorithm)
    .bind(&req.status)
    .bind(&req.target_audience)
    .bind(&req.metadata)
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(&mut *__rls_tx)
    .await
    .map_err(map_db_error)?;
    __rls_tx.commit().await.map_err(AppError::Database)?;

    record
        .map(|c| HttpResponse::Ok().json(c))
        .ok_or_else(|| AppError::NotFound("Recommendation config not found".to_string()))
}

/// Delete a recommendation configuration.
#[utoipa::path(
    delete,
    path = "/api/v1/ai/recommendations/{id}",
    responses(
        (status = 200, description = "Deleted", body = DeleteResponse),
        (status = 404, description = "Not found"),
    ),
    tag = "recommendation"
)]
pub async fn delete_recommendation_config(
    path: web::Path<Uuid>,
    db: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<impl Responder, AppError> {
    let id = path.into_inner();
    let tenant_id = tenant_ctx.tenant_id;
    let mut __rls_tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;

    let result = sqlx::query(
        "DELETE FROM ai_recommendation_configs WHERE id = $1 AND tenant_id = $2",
    )
    .bind(id)
    .bind(tenant_id)
    .execute(&mut *__rls_tx)
    .await
    .map_err(map_db_error)?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Recommendation config not found".to_string()));
    }

    __rls_tx.commit().await.map_err(AppError::Database)?;
    Ok(HttpResponse::Ok().json(DeleteResponse { id, deleted: true }))
}

// ============================================================================
// Error Mapping
// ============================================================================

fn map_db_error(e: sqlx::Error) -> AppError {
    match &e {
        sqlx::Error::Database(db_err) => {
            // Postgres unique violation
            if db_err.code().as_deref() == Some("23505") {
                return AppError::BadRequest("Resource already exists".to_string());
            }
            // Foreign key violation
            if db_err.code().as_deref() == Some("23503") {
                return AppError::BadRequest("Referenced resource does not exist".to_string());
            }
            AppError::Database(e)
        }
        _ => AppError::Database(e),
    }
}





