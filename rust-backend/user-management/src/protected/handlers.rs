use crate::models::{UpdateUserRequest, Users, UserRole};
use actix_web::{HttpResponse, web};
use actix_web::web::ReqData;
use platform::tenant::TenantContext;
use platform::db_router::DynamicPoolRouter;
use uuid::Uuid;

#[utoipa::path(
    put,
    path = "/protected/update/{id}",
    params(
        ("id" = Uuid, Path, description = "User ID")
    ),
    request_body = UpdateUserRequest,
    responses(
        (status = 200, description = "user updated successfully", body = crate::models::Users)
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn update_user_handler(
    tenant: ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    redis_pub: web::Data<platform::streams::StreamPublisher>,
    path: web::Path<Uuid>,
    payload: web::Json<UpdateUserRequest>,
) -> HttpResponse {
    let auth_user_id = match tenant.user_id {
        Some(id) => id,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let user_id = path.into_inner();

    let pool = match db_router.get_pool(&tenant).await {
        Ok(p) => p,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    if let Err(e) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().body(e.to_string());
    }

    // Phase 4: Validate custom metadata against Tenant schemas
    if let Some(metadata) = &payload.metadata {
        use sqlx::Row;
        let fields_rows = sqlx::query::<sqlx::Postgres>(
            "SELECT entity_type, field_name, field_type, is_required FROM tenant_field_schemas WHERE tenant_id = $1 AND entity_type = 'user'"
        )
        .bind(tenant.tenant_id)
        .fetch_all(&mut *tx)
        .await
        .unwrap_or_default();

        let schemas: Vec<platform::metadata::CustomFieldSchema> = fields_rows.into_iter().map(|row: sqlx::postgres::PgRow| {
            platform::metadata::CustomFieldSchema {
                entity_type: row.get("entity_type"),
                field_name: row.get("field_name"),
                field_type: row.get("field_type"),
                is_required: row.get("is_required"),
            }
        }).collect();

        if let Err(e) = platform::metadata::validate_metadata(metadata, &schemas) {
            return HttpResponse::BadRequest().json(serde_json::json!({
                "error": "validation_failed",
                "message": e.to_string()
            }));
        }
    }

    // RBAC: only self or admin can update
    let auth_user = match sqlx::query_as::<_, Users>("SELECT * FROM users WHERE id = $1")
        .bind(auth_user_id)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(u) => u,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    if auth_user.id != user_id && auth_user.role != UserRole::Admin {
        return HttpResponse::Forbidden().body("Not authorized");
    }

    let new_email = payload.email.as_ref();
    let new_full_name = payload.full_name.as_ref();
    let new_password_hashed = payload.password.as_ref().map(|p| crate::auth::hash_password(p));
    let new_password = new_password_hashed.as_deref();
    let new_role = payload.role.as_ref();
    let new_is_active = payload.is_active;

    let res = sqlx::query_as::<_, Users>(
        r#"
        UPDATE users
        SET
            email = COALESCE($1, email),
            full_name = COALESCE($2, full_name),
            password = COALESCE($3, password),
            role = COALESCE($4, role),
            is_active = COALESCE($5, is_active),
            updated_at = NOW()
        WHERE id = $6
        RETURNING id, tenant_id, email, password, full_name, role, is_active, email_verified, created_at, updated_at
        "#,
    )
    .bind(new_email)
    .bind(new_full_name)
    .bind(new_password)
    .bind(new_role)
    .bind(new_is_active)
    .bind(user_id)
    .fetch_one(&mut *tx)
    .await;

    match res {
        Ok(user) => {
            #[derive(serde::Serialize)]
            struct UserUpdatedEvent {
                tenant_id: Uuid,
                user_id: String,
                full_name: String,
                email: String,
                role: String,
                timestamp: chrono::DateTime<chrono::Utc>,
            }

            let event_val = serde_json::to_value(UserUpdatedEvent {
                tenant_id: tenant.tenant_id,
                user_id: user.id.to_string(),
                full_name: user.full_name.clone(),
                email: user.email.clone(),
                role: format!("{:?}", user.role),
                timestamp: chrono::Utc::now(),
            }).unwrap();
            
            let _ = platform::streams::insert_outbox_event(&mut tx, "user.updated", event_val.clone()).await;
            if let Err(e) = tx.commit().await {
                return HttpResponse::InternalServerError().body(e.to_string());
            }
            redis_pub.publish_async(platform::contracts::events::event_types::USER_UPDATED, event_val);

            HttpResponse::Ok().json(serde_json::json!({
                "message": "user updated successfully",
                "user": user,
            }))
        },
        Err(err) => HttpResponse::InternalServerError().body(err.to_string()),
    }
}

#[utoipa::path(
    delete,
    path = "/protected/delete/{id}",
    params(
        ("id" = Uuid, Path, description = "User ID")
    ),
    responses(
        (status = 200, description = "User deleted successfully")
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn delete_user_handler(
    tenant: ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
    redis_pub: web::Data<platform::streams::StreamPublisher>,
    path: web::Path<Uuid>,
) -> HttpResponse {
    let auth_user_id = match tenant.user_id {
        Some(id) => id,
        None => return HttpResponse::Unauthorized().finish(),
    };
    let target_user_id = path.into_inner();

    let pool = match db_router.get_pool(&tenant).await {
        Ok(p) => p,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    if let Err(e) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().body(e.to_string());
    }

    // RBAC: only self or admin can delete
    let auth_user = match sqlx::query_as::<_, Users>("SELECT * FROM users WHERE id = $1")
        .bind(auth_user_id)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(u) => u,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    if auth_user.id != target_user_id && auth_user.role != UserRole::Admin {
        return HttpResponse::Forbidden().body("Not authorized");
    }

    // Soft delete: preserve audit trail
    match sqlx::query(
        "UPDATE users SET is_active = false, updated_at = NOW(), email = CONCAT(email, '.deleted.', gen_random_uuid()) WHERE id = $1"
    )
        .bind(target_user_id)
        .execute(&mut *tx)
        .await
    {
        Ok(_) => {
            #[derive(serde::Serialize)]
            struct UserDeletedEvent {
                tenant_id: Uuid,
                deleted_user_id: Uuid,
                deleted_by: Uuid,
                timestamp: chrono::DateTime<chrono::Utc>,
            }

            let event_val = serde_json::to_value(UserDeletedEvent {
                tenant_id: tenant.tenant_id,
                deleted_user_id: target_user_id,
                deleted_by: auth_user_id,
                timestamp: chrono::Utc::now(),
            }).unwrap();

            let _ = platform::streams::insert_outbox_event(&mut tx, "user.deleted", event_val.clone()).await;
            if let Err(e) = tx.commit().await {
                return HttpResponse::InternalServerError().body(e.to_string());
            }
            redis_pub.publish_async(platform::contracts::events::event_types::USER_DELETED, event_val);

            HttpResponse::Ok().json(serde_json::json!({"message": "User deactivated successfully"}))
        },
        Err(err) => HttpResponse::InternalServerError().body(err.to_string()),
    }
}

#[utoipa::path(
    get,
    path = "/admin/stats",
    responses(
        (status = 200, description = "Admin stats retrieved successfully", body = serde_json::Value)
    ),
    security(
        ("BearerAuth" = [])
    )
)]
pub async fn admin_stats_handler(
    tenant: ReqData<TenantContext>,
    db_router: web::Data<DynamicPoolRouter>,
) -> HttpResponse {
    let pool = match db_router.get_pool(&tenant).await {
        Ok(p) => p,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(e) => return HttpResponse::InternalServerError().body(e.to_string()),
    };
    if let Err(e) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().body(e.to_string());
    }

    // Strict RBAC: admin-only endpoint
    let auth_user_id = match tenant.user_id {
        Some(id) => id,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let auth_user = match sqlx::query_as::<_, Users>("SELECT * FROM users WHERE id = $1")
        .bind(auth_user_id)
        .fetch_one(&mut *tx)
        .await
    {
        Ok(u) => u,
        Err(_) => return HttpResponse::Unauthorized().finish(),
    };

    if auth_user.role != UserRole::Admin {
        return HttpResponse::Forbidden().body("Only administrators can view stats");
    }

    // Multi-query tenant-scoped telemetry
    let total: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx).await.unwrap_or((0,));

    let active: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND is_active = true")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx).await.unwrap_or((0,));

    let verified: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND email_verified = true")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx).await.unwrap_or((0,));

    let new_24h: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND created_at >= NOW() - INTERVAL '24 HOURS'")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx).await.unwrap_or((0,));

    // Role breakdown
    let admins: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND role = 'admin'")
        .bind(tenant.tenant_id)
        .fetch_one(&mut *tx).await.unwrap_or((0,));

    tx.commit().await.unwrap();

    HttpResponse::Ok().json(serde_json::json!({
        "tenant_id": tenant.tenant_id,
        "total_users": total.0,
        "active_users": active.0,
        "verified_users": verified.0,
        "new_users_24h": new_24h.0,
        "admin_users": admins.0,
    }))
}

#[utoipa::path(
    post,
    path = "/admin/invite",
    request_body = crate::models::InviteUserRequest,
    responses(
        (status = 201, description = "Invite created successfully")
    )
)]
pub async fn invite_user(
    tenant_ctx: Option<ReqData<TenantContext>>,
    redis_client: web::Data<redis::Client>,
    payload: web::Json<crate::models::InviteUserRequest>,
) -> HttpResponse {
    let tenant_id = if let Some(ctx) = tenant_ctx {
        ctx.tenant_id
    } else {
        return HttpResponse::Unauthorized().json(serde_json::json!({"message": "Missing tenant context"}));
    };

    let invite_token = Uuid::new_v4().to_string();
    let invite_payload = crate::models::InvitePayload {
        email: payload.email.clone(),
        role: payload.role.clone(),
        tenant_id,
    };

    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        let redis_key = format!("invite:{}", invite_token);
        let invite_json = serde_json::to_string(&invite_payload).unwrap();
        // 48 hours TTL
        let _: Result<(), _> = redis::cmd("SETEX").arg(&redis_key).arg(172800).arg(&invite_json).query_async(&mut conn).await;
        
        HttpResponse::Created().json(serde_json::json!({
            "message": "Invite generated successfully",
            "invite_token": invite_token
        }))
    } else {
        HttpResponse::InternalServerError().json(serde_json::json!({"message": "Failed to connect to Redis"}))
    }
}
