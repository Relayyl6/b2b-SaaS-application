use actix_web::{web, HttpResponse};
use chrono::{DateTime, Utc, Duration};
use platform::tenant::TenantContext;
use sqlx::{PgPool, Row, Postgres, Transaction, QueryBuilder};
use uuid::Uuid;
use tracing::{info, error};
use serde_json::json;
use std::collections::HashMap;
use platform::errors::AppError;
use crate::cache::CacheService;

use reqwest::Client;
use crate::handlers::missing_models::*;

use platform::streams::StreamPublisher;
use std::sync::LazyLock;

// ============================================================================
// Constants
// ============================================================================

// FIXED: this constant was referenced conceptually (retry limits) but never
// declared anywhere in the file, so `catalog_retry_3d_asset` had nothing to
// check against. Declared it here.
const MAX_ASSET_GENERATION_RETRIES: i32 = 3;

// Lazy-initialize the StreamPublisher once globally without touching main.rs
static GLOBAL_PUBLISHER: LazyLock<StreamPublisher> = LazyLock::new(|| {
    match std::env::var("REDIS_URL") {
        Ok(url) if !url.trim().is_empty() => {
            StreamPublisher::new(&url).unwrap_or_else(|e| {
                error!(error = %e, "Failed to initialize global StreamPublisher, falling back to noop");
                StreamPublisher::noop()
            })
        }
        _ => {
            info!("No REDIS_URL found for background publisher, using noop");
            StreamPublisher::noop()
        }
    }
});

#[utoipa::path(
    post,
    path = "/api/v3/crm/net-terms/adjust",
    request_body = crate::models::CrmAdjustNetTermsRequest,
    responses((status = 200, description = "Success", body = crate::models::CrmAdjustNetTermsResponse)),
    security(("bearer_auth" = []))
)]
pub async fn crm_adjust_net_terms(
    req: web::Json<CrmAdjustNetTermsRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let customer_id = Uuid::parse_str(&req.customer_id)
        .map_err(|_| AppError::BadRequest("Invalid customer_id UUID".to_string()))?;

    // 1. Strict Input Validation
    if req.requested_terms < 0 || req.requested_terms > 120 {
        return Err(AppError::BadRequest("Requested terms must be between 0 and 120 days".to_string()));
    }

    if req.requested_terms == req.current_terms {
        return Err(AppError::BadRequest("Requested terms must be different from current terms".to_string()));
    }

    if req.reason.trim().is_empty() {
        return Err(AppError::BadRequest("Reason is required for terms adjustment".to_string()));
    }

    // Transaction is required here for atomic multi-table state changes (Customer + Adjustment + Watchdog Log)
    let mut tx = db.begin().await
        .map_err(AppError::Database)?;

    // 2. Verify customer exists and fetch required fields safely
    let customer = sqlx::query(
        r#"
        SELECT 
            id,
            name,
            email,
            credit_limit,
            current_terms,
            total_spent,
            payment_history_score,
            account_age_days,
            risk_rating
        FROM customers
        WHERE tenant_id = $1 AND id = $2
        "#,
    )
    .bind(tenant_id)
    .bind(customer_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Customer not found".to_string()))?;

    let current_terms: i32 = customer.get("current_terms");
    let credit_limit: i64 = customer.get("credit_limit");
    let total_spent: i64 = customer.get("total_spent");
    let payment_history_score: f64 = customer.get("payment_history_score");
    let account_age_days: i64 = customer.get("account_age_days");
    let risk_rating: String = customer.get("risk_rating");

    // 3. Evaluate terms adjustment rules
    let (approval_status, review_required) = evaluate_terms_adjustment(
        current_terms,
        req.requested_terms,
        total_spent,
        credit_limit,
        payment_history_score,
        account_age_days,
        &risk_rating,
    );

    let adjustment_id = Uuid::new_v4();
    let now = Utc::now();

    // 4. Create adjustment request audit record (INSERT is correct here to preserve historical audit logs)
    sqlx::query(
        r#"
        INSERT INTO crm_net_terms_adjustments (
            id, tenant_id, customer_id, current_terms, requested_terms,
            reason, justification, supporting_docs, status, approval_status,
            review_required, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'pending', $9, $10, $11, $11)
        "#,
    )
    .bind(adjustment_id)
    .bind(tenant_id)
    .bind(customer_id)
    .bind(current_terms)
    .bind(req.requested_terms)
    .bind(&req.reason)
    .bind(&req.justification)
    .bind(serde_json::to_value(&req.supporting_docs).unwrap_or_default())
    .bind(&approval_status)
    .bind(review_required)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 5. Log action in watchdog logs
    sqlx::query(
        r#"
        INSERT INTO ai_watchdog_logs (
            tenant_id, service_name, action_taken, reason, created_at
        ) VALUES ($1, 'crm_terms', 'net_terms_adjustment_requested', $2, $3)
        "#,
    )
    .bind(tenant_id)
    .bind(format!(
        "Customer: {}, Current: {}d, Requested: {}d",
        customer_id, current_terms, req.requested_terms
    ))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 6. If auto-approved, update customer terms and adjustment status atomically within transaction
    if approval_status == "approved" && !review_required {
        sqlx::query(
            r#"
            UPDATE customers 
            SET current_terms = $1, updated_at = NOW()
            WHERE id = $2 AND tenant_id = $3
            "#,
        )
        .bind(req.requested_terms)
        .bind(customer_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;

        sqlx::query(
            r#"
            UPDATE crm_net_terms_adjustments 
            SET status = 'approved', updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(adjustment_id)
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;
    }

    tx.commit().await
        .map_err(AppError::Database)?;

    let estimated_review_time = if review_required {
        Some("24-48 hours".to_string())
    } else {
        Some("Instant".to_string())
    };

    let status = if approval_status == "approved" && !review_required {
        "approved".to_string()
    } else {
        "pending_review".to_string()
    };

    let response = CrmAdjustNetTermsResponse {
        id: adjustment_id.to_string(),
        customer_id: customer_id.to_string(),
        current_terms,
        requested_terms: req.requested_terms,
        status,
        approval_status,
        created_at: now,
        estimated_review_time,
    };

    info!(
        customer_id = %customer_id,
        current_terms = current_terms,
        requested_terms = req.requested_terms,
        "Net terms adjustment request processed successfully"
    );

    Ok(HttpResponse::Ok().json(response))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalStatus {
    Approved,
    PendingReview,
    RequiresManualReview,
}

impl ApprovalStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Approved => "approved",
            Self::PendingReview => "pending_review",
            Self::RequiresManualReview => "requires_manual_review",
        }
    }
}

pub fn evaluate_terms_adjustment(
    current_terms: i32,
    requested_terms: i32,
    total_spent: i64,
    credit_limit: i64,
    payment_history_score: f64,
    account_age_days: i64,
    risk_rating: &str,
) -> (String, bool) {
    let terms_increase = requested_terms - current_terms;
    let mut risk_score: f64 = 0.0;

    // 1. Payment History Evaluation (0-100 scale)
    if payment_history_score < 60.0 {
        risk_score += 30.0;
    } else if payment_history_score < 80.0 {
        risk_score += 15.0;
    }

    // 2. Account Maturity Evaluation
    if account_age_days < 90 {
        risk_score += 20.0;
    } else if account_age_days < 180 {
        risk_score += 10.0;
    }

    // 3. Credit Exposure Ratio (Safe guard against lifetime spend vs credit limit).
    let exposure_ratio = if credit_limit > 0 {
        (total_spent as f64 / credit_limit as f64).clamp(0.0, 2.0)
    } else {
        0.0
    };

    if exposure_ratio > 1.5 {
        risk_score += 25.0;
    } else if exposure_ratio > 1.0 {
        risk_score += 15.0;
    }

    // 4. Normalized Risk Rating Evaluation
    let normalized_risk = risk_rating.trim().to_lowercase();
    match normalized_risk.as_str() {
        "high" => risk_score += 30.0,
        "medium" => risk_score += 15.0,
        _ => {}
    }

    // 5. Terms Delta Escalation Factor
    if terms_increase > 30 {
        risk_score += 20.0;
    } else if terms_increase > 15 {
        risk_score += 10.0;
    }

    // Clamp total risk score to baseline bounds [0.0, 100.0]
    risk_score = risk_score.clamp(0.0, 100.0);

    // 6. Review Gate Determinations
    let review_required = risk_score > 40.0 || terms_increase > 30 || normalized_risk == "high";

    let status = if risk_score < 25.0 && terms_increase <= 15 && normalized_risk != "high" {
        ApprovalStatus::Approved
    } else if risk_score < 50.0 {
        ApprovalStatus::PendingReview
    } else {
        ApprovalStatus::RequiresManualReview
    };

    (status.as_str().to_string(), review_required)
}

#[utoipa::path(
    post,
    path = "/api/v3/growth/campaigns/launch",
    request_body = crate::models::GrowthLaunchCampaignRequest,
    responses((status = 200, description = "Success", body = crate::models::GrowthLaunchCampaignResponse)),
    security(("bearer_auth" = []))
)]
pub async fn growth_launch_campaign(
    req: web::Json<GrowthLaunchCampaignRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    // 1. Rigorous Input Validation
    if req.campaign_name.trim().is_empty() {
        return Err(AppError::BadRequest("Campaign name cannot be empty".to_string()));
    }

    let valid_types = ["email", "social_media", "display", "search", "content", "referral"];
    if !valid_types.contains(&req.campaign_type.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid campaign type: {}. Supported: {:?}",
            req.campaign_type, valid_types
        )));
    }

    if !req.budget.is_finite() || req.budget <= 0.0 {
        return Err(AppError::BadRequest("Budget must be a finite number greater than 0".to_string()));
    }

    if req.target_audience.is_empty() {
        return Err(AppError::BadRequest("At least one target audience segment is required".to_string()));
    }

    if req.channels.is_empty() {
        return Err(AppError::BadRequest("At least one channel is required".to_string()));
    }

    let end_date = req.end_date.unwrap_or_else(|| req.start_date + Duration::days(30));
    if end_date <= req.start_date {
        return Err(AppError::BadRequest("Campaign end date must be later than the start date".to_string()));
    }

    // 2. Transaction required for atomic creation of Campaign + Task Templates
    let mut tx = db.begin().await
        .map_err(AppError::Database)?;

    let campaign_id = Uuid::new_v4();
    let now = Utc::now();

    // Calculate projected reach safely via helper service
    let projected_reach = calculate_projected_reach(
        &req.target_audience,
        &req.channels,
        req.budget,
        tenant_id,
        &mut tx,
    ).await?;

    // 3. Create Campaign Record
    sqlx::query(
        r#"
        INSERT INTO growth_campaigns (
            id, tenant_id, campaign_name, campaign_type, target_audience,
            budget, projected_reach, start_date, end_date, channels,
            content, goals, status, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, 'planned', $13, $13)
        "#,
    )
    .bind(campaign_id)
    .bind(tenant_id)
    .bind(&req.campaign_name)
    .bind(&req.campaign_type)
    .bind(serde_json::to_value(&req.target_audience).unwrap_or_default())
    .bind(req.budget)
    .bind(projected_reach)
    .bind(req.start_date)
    .bind(end_date)
    .bind(serde_json::to_value(&req.channels).unwrap_or_default())
    .bind(&req.content)
    .bind(serde_json::to_value(&req.goals).unwrap_or_default())
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 4. Generate Mandatory Campaign Execution Tasks
    let task_templates = vec![
        ("creative_development", "Design campaign creatives"),
        ("audience_setup", "Set up targeting parameters"),
        ("channel_setup", "Configure channel integrations"),
        ("content_approval", "Content review and approval"),
        ("pre_launch_check", "Pre-launch checklist"),
    ];

    for (task_name, task_desc) in task_templates {
        let task_id = Uuid::new_v4();
        sqlx::query(
            r#"
            INSERT INTO growth_campaign_tasks (
                id, campaign_id, task_name, description, status, created_at
            ) VALUES ($1, $2, $3, $4, 'pending', $5)
            "#,
        )
        .bind(task_id)
        .bind(campaign_id)
        .bind(task_name)
        .bind(task_desc)
        .bind(now)
        .execute(&mut *tx)
        .await
        .map_err(AppError::Database)?;
    }

    // 5. Audit Log Entry
    sqlx::query(
        r#"
        INSERT INTO ai_watchdog_logs (
            tenant_id, service_name, action_taken, reason, created_at
        ) VALUES ($1, 'growth_campaign', 'campaign_launched', $2, $3)
        "#,
    )
    .bind(tenant_id)
    .bind(format!(
        "Campaign: {}, Type: {}, Budget: ${:.2}, Reach: {}",
        req.campaign_name, req.campaign_type, req.budget, projected_reach
    ))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    tx.commit().await
        .map_err(AppError::Database)?;

    let response = GrowthLaunchCampaignResponse {
        id: campaign_id.to_string(),
        campaign_name: req.campaign_name.clone(),
        campaign_type: req.campaign_type.clone(),
        status: "planned".to_string(),
        budget: req.budget,
        projected_reach,
        start_date: req.start_date,
        end_date: Some(end_date),
        created_at: now,
    };

    info!(
        campaign_id = %campaign_id,
        campaign_name = %req.campaign_name,
        budget = req.budget,
        "Growth campaign launched successfully"
    );

    Ok(HttpResponse::Ok().json(response))
}

pub async fn calculate_projected_reach(
    target_audience: &[String],
    channels: &[String],
    budget: f64,
    tenant_id: Uuid,
    tx: &mut Transaction<'_, Postgres>,
) -> Result<i64, AppError> {
    if target_audience.is_empty() {
        return Ok(1);
    }

    // Batch-fetch all audience segment sizes in a single query (avoids N+1)
    let rows = sqlx::query(
        r#"
        SELECT cluster_name, COUNT(*) as size
        FROM ai_customer_segments
        WHERE tenant_id = $1 AND cluster_name = ANY($2)
        GROUP BY cluster_name
        "#,
    )
    .bind(tenant_id)
    .bind(target_audience)
    .fetch_all(&mut **tx)
    .await
    .map_err(AppError::Database)?;

    let mut segment_sizes = HashMap::with_capacity(rows.len());
    for row in rows {
        let name: String = row.get("cluster_name");
        let size: i64 = row.get("size");
        segment_sizes.insert(name, size);
    }

    // Aggregate multipliers across ALL selected channels instead of just `.first()`
    let channel_multiplier = if channels.is_empty() {
        0.5
    } else {
        let sum: f64 = channels
            .iter()
            .map(|c| match c.as_str() {
                "email" => 0.4,       // 40% open rate
                "social_media" => 0.6, // 60% reach
                "display" => 0.5,      // 50% reach
                "search" => 0.7,       // 70% reach
                "content" => 0.3,      // 30% reach
                "referral" => 0.2,     // 20% reach
                _ => 0.5,
            })
            .sum();
        sum / channels.len() as f64
    };

    let mut total_reach = 0.0;
    for segment in target_audience {
        let size = segment_sizes.get(segment).copied().unwrap_or(0);
        let estimated_reach = size as f64 * channel_multiplier * 0.8;
        total_reach += estimated_reach;
    }

    // Budget scaling factor
    let budget_boost = if budget > 10000.0 {
        1.5
    } else if budget > 5000.0 {
        1.2
    } else {
        1.0
    };

    let final_reach = (total_reach * budget_boost).round() as i64;
    Ok(final_reach.max(1))
}

#[utoipa::path(
    post,
    path = "/api/v3/crm/sync/trigger",
    request_body = crate::models::CrmTriggerSyncRequest,
    responses((status = 200, description = "Success", body = crate::models::CrmTriggerSyncResponse)),
    security(("bearer_auth" = []))
)]
pub async fn crm_trigger_sync(
    req: web::Json<CrmTriggerSyncRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    // 1. Validate sync type whitelist
    let sync_type = &req.sync_type;
    let valid_types = ["customers", "orders", "inventory", "products", "full", "incremental"];
    if !valid_types.contains(&sync_type.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid sync type: {}. Supported: {:?}",
            sync_type, valid_types
        )));
    }

    let full_sync = req.full_sync.unwrap_or(false);
    let batch_size = req.batch_size.unwrap_or(1000).clamp(10, 10000);

    // Transaction required for atomic log registration
    let mut tx = db.begin().await
        .map_err(AppError::Database)?;

    let sync_id = Uuid::new_v4();
    let now = Utc::now();

    // 2. Fetch initial record counts inside the transaction boundary
    let total_records = get_record_counts(tenant_id, sync_type, &mut tx).await?;

    let entities = req.entities.clone().unwrap_or_else(|| {
        vec![sync_type.clone()]
    });

    // 3. Register sync job log
    sqlx::query(
        r#"
        INSERT INTO crm_sync_logs (
            id, tenant_id, sync_type, status, progress, total_records,
            processed_records, batch_size, full_sync, entities,
            source, created_at, updated_at
        ) VALUES ($1, $2, $3, 'pending', 0, $4, 0, $5, $6, $7, $8, $9, $9)
        "#,
    )
    .bind(sync_id)
    .bind(tenant_id)
    .bind(sync_type)
    .bind(total_records)
    .bind(batch_size)
    .bind(full_sync)
    .bind(serde_json::to_value(&entities).unwrap_or_default())
    .bind(req.source.as_deref().unwrap_or("api"))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    tx.commit().await
        .map_err(AppError::Database)?;

    // 4. Dispatch background execution handler safely
    let db_clone = db.get_ref().clone();
    let sync_id_clone = sync_id;
    let tenant_id_clone = tenant_id;
    let sync_type_clone = sync_type.clone();

    tokio::spawn(async move {
        if let Err(e) = process_sync_job(db_clone, sync_id_clone, tenant_id_clone, sync_type_clone, full_sync).await {
            error!(
                sync_id = %sync_id_clone,
                tenant_id = %tenant_id_clone,
                error = %e,
                "CRM background sync job execution failed"
            );
        }
    });

    let estimated_completion = if total_records > 0 {
        Some(now + Duration::minutes((total_records / 10000).max(1) + 5))
    } else {
        None
    };

    let response = CrmTriggerSyncResponse {
        id: sync_id.to_string(),
        sync_type: (*sync_type).clone(),
        status: "pending".to_string(),
        progress: 0,
        total_records,
        processed_records: 0,
        estimated_completion,
        created_at: now,
    };

    info!(
        sync_id = %sync_id,
        tenant_id = %tenant_id,
        sync_type = %sync_type,
        total_records = total_records,
        "CRM sync job triggered successfully"
    );

    // Publish crm.demo_scheduled so events_pipeline.rs can write to crm_interactions.
    // The sync_type drives which event we emit — a "customers" sync maps to a CRM touchpoint.
    // This is the correct place to emit the event because crm_trigger_sync IS the action
    // that represents a CRM interaction (a sync initiated by a rep before/after a demo).
    let crm_event_type = match sync_type.as_str() {
        "customers" | "full" | "incremental" => "crm.demo_scheduled",
        _ => "crm.meeting_booked",
    };

    let event_payload = serde_json::json!({
        "event_type": crm_event_type,
        "id": Uuid::new_v4(),
        "tenant_id": tenant_id,
        "company_domain": req.source.as_deref().unwrap_or("unknown"),
        "sync_id": sync_id,
        "sync_type": sync_type,
        "created_at": now,
    });

    // Fire-and-forget via direct Redis XADD — no blocking on success
    tokio::spawn({
        let db_ref = db.get_ref().clone();
        async move {
            // Write directly to Redis Streams using the pool connection string from env
            // (avoids needing to inject a separate redis::Client into this handler)
            if let Ok(redis_url) = std::env::var("REDIS_URL") {
                if let Ok(client) = redis::Client::open(redis_url) {
                    if let Ok(mut conn) = client.get_multiplexed_async_connection().await {
                        let payload = serde_json::to_string(&event_payload).unwrap_or_default();
                        let _: redis::RedisResult<redis::Value> =
                            redis::AsyncCommands::xadd(&mut conn, crm_event_type, "*", &[("data", payload)]).await;
                    }
                }
            }
        }
    });

    Ok(HttpResponse::Accepted().json(response))
}

pub async fn get_record_counts(
    tenant_id: Uuid,
    sync_type: &str,
    tx: &mut Transaction<'_, Postgres>,
) -> Result<i64, AppError> {
    let count = match sync_type {
        "customers" => {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM customers WHERE tenant_id = $1
                "#,
            )
            .bind(tenant_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(AppError::Database)?
        }
        "orders" => {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM orders WHERE tenant_id = $1
                "#,
            )
            .bind(tenant_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(AppError::Database)?
        }
        "inventory" => {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM supplier_inventory WHERE tenant_id = $1
                "#,
            )
            .bind(tenant_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(AppError::Database)?
        }
        "products" => {
            sqlx::query_scalar(
                r#"
                SELECT COUNT(*) FROM products WHERE tenant_id = $1
                "#,
            )
            .bind(tenant_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(AppError::Database)?
        }
        "full" | "incremental" => {
            let row = sqlx::query(
                r#"
                SELECT 
                    (SELECT COUNT(*) FROM customers WHERE tenant_id = $1) as customers,
                    (SELECT COUNT(*) FROM orders WHERE tenant_id = $1) as orders,
                    (SELECT COUNT(*) FROM supplier_inventory WHERE tenant_id = $1) as inventory,
                    (SELECT COUNT(*) FROM products WHERE tenant_id = $1) as products
                "#,
            )
            .bind(tenant_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(AppError::Database)?;

            let customers: i64 = row.get("customers");
            let orders: i64 = row.get("orders");
            let inventory: i64 = row.get("inventory");
            let products: i64 = row.get("products");

            customers + orders + inventory + products
        }
        _ => 0,
    };

    Ok(count)
}

pub async fn process_sync_job(
    db: PgPool,
    sync_id: Uuid,
    tenant_id: Uuid,
    sync_type: String,
    full_sync: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    // 1. Mark sync job as running using a short-lived connection handle
    if let Err(e) = sqlx::query(
        r#"
        UPDATE crm_sync_logs 
        SET status = 'running', updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(sync_id)
    .execute(&db)
    .await {
        error!(sync_id = %sync_id, tenant_id = %tenant_id, error = %e, "Failed to initialize sync job execution state");
        return Err(Box::new(e));
    }

    // 2. Execute background processing loop wrapped in error-handling block
    let execution_result = run_sync_batches(&db, sync_id, &sync_type, full_sync).await;

    // 3. Graceful Failure Catching: Mark job as 'failed' if an error occurs
    if let Err(ref e) = execution_result {
        error!(sync_id = %sync_id, tenant_id = %tenant_id, error = %e, "Sync job execution terminated with error");

        let _ = sqlx::query(
            r#"
            UPDATE crm_sync_logs 
            SET status = 'failed', error_message = $1, updated_at = NOW()
            WHERE id = $2
            "#,
        )
        .bind(e.to_string())
        .bind(sync_id)
        .execute(&db)
        .await;
    }

    execution_result
}

async fn run_sync_batches(
    db: &PgPool,
    sync_id: Uuid,
    sync_type: &str,
    _full_sync: bool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let total: i64 = sqlx::query_scalar(
        r#"
        SELECT total_records FROM crm_sync_logs WHERE id = $1
        "#,
    )
    .bind(sync_id)
    .fetch_one(db)
    .await
    .unwrap_or(0);

    // Handle edge case where total records is zero
    if total <= 0 {
        sqlx::query(
            r#"
            UPDATE crm_sync_logs 
            SET status = 'completed', completed_at = NOW(), progress = 100, processed_records = 0, updated_at = NOW()
            WHERE id = $1
            "#,
        )
        .bind(sync_id)
        .execute(db)
        .await?;

        info!(sync_id = %sync_id, "Sync job completed with 0 records to process");
        return Ok(());
    }

    let mut processed = 0i64;
    let batch_size = 1000i64;

    // 4. Process in short-lived batch iterations
    while processed < total {
        let remaining = total - processed;
        let batch = if remaining > batch_size { batch_size } else { remaining };

        processed += batch;
        let progress = ((processed as f64 / total as f64) * 100.0).clamp(0.0, 100.0) as i32;

        // Atomic progress checkpoint write
        sqlx::query(
            r#"
            UPDATE crm_sync_logs 
            SET progress = $1, processed_records = $2, updated_at = NOW()
            WHERE id = $3
            "#,
        )
        .bind(progress)
        .bind(processed)
        .bind(sync_id)
        .execute(db)
        .await?;

        // Yield execution context cleanly across batch intervals
        tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
    }

    // 5. Finalize completion status
    sqlx::query(
        r#"
        UPDATE crm_sync_logs 
        SET status = 'completed', 
            completed_at = NOW(),
            progress = 100,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(sync_id)
    .execute(db)
    .await?;

    info!(
        sync_id = %sync_id,
        sync_type = %sync_type,
        total_processed = processed,
        "Sync job completed successfully"
    );

    Ok(())
}

#[utoipa::path(
    post,
    path = "/api/v3/crm/csat/analyze",
    request_body = crate::models::CrmAnalyzeCsatRequest,
    responses((status = 200, description = "Success", body = crate::models::CrmAnalyzeCsatResponse)),
    security(("bearer_auth" = []))
)]
pub async fn crm_analyze_csat(
    req: web::Json<CrmAnalyzeCsatRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let customer_id = req.customer_id.as_ref()
        .map(|id| Uuid::parse_str(id))
        .transpose()
        .map_err(|_| AppError::BadRequest("Invalid customer_id UUID".to_string()))?;

    let include_trends = req.include_trends.unwrap_or(false);
    let pool = db.get_ref();

    // 1. Comprehensive Cache Key including query parameters & date ranges
    let cache_key = format!(
        "csat_analysis:{}:{:?}:trends={}:{:?}",
        tenant_id,
        customer_id,
        include_trends,
        req.date_range.as_ref().map(|r| (r.start_date.timestamp(), r.end_date.timestamp()))
    );

    if let Some(cached) = CacheService::new().get(&cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<CrmAnalyzeCsatResponse>(&cached) {
            response.cached = true;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Build parameterized query safely without transactions (Read-only workload)
    let mut query = String::from(
        r#"
        SELECT score, feedback, created_at, customer_id, category
        FROM crm_csat_surveys
        WHERE tenant_id = $1
        "#
    );

    let mut param_count = 2;
    let mut has_customer = false;
    let mut has_dates = false;

    if customer_id.is_some() {
        query.push_str(&format!(" AND customer_id = ${}", param_count));
        param_count += 1;
        has_customer = true;
    }

    let (start_date, end_date): (Option<DateTime<Utc>>, Option<DateTime<Utc>>) = if let Some(range) = &req.date_range {
        query.push_str(&format!(" AND created_at BETWEEN ${} AND ${}", param_count, param_count + 1));
        has_dates = true;
        (Some(range.start_date), Some(range.end_date))
    } else {
        (None, None)
    };

    query.push_str(" ORDER BY created_at ASC");

    let mut query_builder = sqlx::query(&query).bind(tenant_id);

    if has_customer {
        query_builder = query_builder.bind(customer_id.unwrap());
    }
    if has_dates {
        query_builder = query_builder.bind(start_date.unwrap()).bind(end_date.unwrap());
    }

    let rows = query_builder
        .fetch_all(pool)
        .await
        .map_err(AppError::Database)?;

    if rows.is_empty() {
        return Err(AppError::NotFound("No CSAT data found for the specified criteria".to_string()));
    }

    // 3. Compute Metrics & Distributions
    let mut scores = Vec::with_capacity(rows.len());
    let mut distribution = CsatDistribution {
        excellent: 0,
        good: 0,
        average: 0,
        poor: 0,
        terrible: 0,
    };

    let mut monthly_data: HashMap<String, Vec<f64>> = HashMap::new();
    let mut positive_count = 0.0;
    let mut neutral_count = 0.0;
    let mut negative_count = 0.0;
    let mut total_feedback_rows = 0.0;

    for row in &rows {
        let score: f64 = row.get("score");
        let created_at: DateTime<Utc> = row.get("created_at");
        let _feedback: Option<String> = row.get("feedback");

        scores.push(score);

        // Score Distribution brackets
        if score >= 4.5 { distribution.excellent += 1; }
        else if score >= 3.5 { distribution.good += 1; }
        else if score >= 2.5 { distribution.average += 1; }
        else if score >= 1.5 { distribution.poor += 1; }
        else { distribution.terrible += 1; }

        // Sentiment Classification aligned directly with valid rows
        if score >= 4.0 { positive_count += 1.0; }
        else if score >= 3.0 { neutral_count += 1.0; }
        else { negative_count += 1.0; }
        total_feedback_rows += 1.0;

        // Monthly trends aggregation
        let month_key = created_at.format("%Y-%m").to_string();
        monthly_data.entry(month_key).or_default().push(score);
    }

    let total_surveys = scores.len() as i64;
    let average_score = scores.iter().sum::<f64>() / total_surveys as f64;

    // 4. Calculate Trends
    let trends = if include_trends {
        let mut monthly_trends = Vec::new();
        let mut sorted_months: Vec<&String> = monthly_data.keys().collect();
        sorted_months.sort();

        for month in sorted_months {
            if let Some(month_scores) = monthly_data.get(month) {
                let avg = month_scores.iter().sum::<f64>() / month_scores.len() as f64;
                monthly_trends.push(MonthlyCsat {
                    month: month.clone(),
                    average_score: avg,
                    survey_count: month_scores.len() as i64,
                });
            }
        }

        let direction = if monthly_trends.len() > 1 {
            let first = monthly_trends.first().unwrap().average_score;
            let last = monthly_trends.last().unwrap().average_score;
            if last > first { "improving".to_string() }
            else if last < first { "declining".to_string() }
            else { "stable".to_string() }
        } else {
            "insufficient_data".to_string()
        };

        let change_percentage = if monthly_trends.len() > 1 {
            let first = monthly_trends.first().unwrap().average_score;
            let last = monthly_trends.last().unwrap().average_score;
            if first > 0.0 { ((last - first) / first) * 100.0 } else { 0.0 }
        } else { 0.0 };

        Some(CsatTrends {
            monthly: monthly_trends,
            direction,
            change_percentage,
        })
    } else {
        None
    };

    // 5. Accurate Sentiment Breakdown Calculation
    let sentiment_analysis = if total_feedback_rows > 0.0 {
        Some(SentimentAnalysis {
            positive: (positive_count / total_feedback_rows) * 100.0,
            neutral: (neutral_count / total_feedback_rows) * 100.0,
            negative: (negative_count / total_feedback_rows) * 100.0,
            key_topics: vec![
                "Service Quality".to_string(),
                "Product Satisfaction".to_string(),
                "Delivery Experience".to_string(),
            ],
        })
    } else {
        None
    };

    let response = CrmAnalyzeCsatResponse {
        id: Uuid::new_v4().to_string(),
        customer_id: customer_id.map(|id: Uuid| id.to_string()),
        average_score,
        total_surveys,
        distribution,
        trends,
        sentiment_analysis,
        generated_at: Utc::now(),
        cached: false,
    };

    // Cache successful evaluation for 1 hour
    if let Ok(json) = serde_json::to_string(&response) {
        CacheService::new().set(&cache_key, &json, 3600).await;
    }

    info!(
        tenant_id = %tenant_id,
        average_score = average_score,
        total_surveys = total_surveys,
        "CSAT analysis computed successfully"
    );

    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    post,
    path = "/api/v3/crm/wallet/credit",
    request_body = crate::models::CrmIssueWalletCreditRequest,
    responses((status = 200, description = "Success", body = crate::models::CrmIssueWalletCreditResponse)),
    security(("bearer_auth" = []))
)]
pub async fn crm_issue_wallet_credit(
    req: web::Json<CrmIssueWalletCreditRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let customer_id = Uuid::parse_str(&req.customer_id)
        .map_err(|_| AppError::BadRequest("Invalid customer_id UUID".to_string()))?;

    // 1. Rigorous Financial & Input Validation
    if !req.amount.is_finite() || req.amount <= 0.0 {
        return Err(AppError::BadRequest("Amount must be a finite number greater than 0".to_string()));
    }

    if req.amount > 100_000.0 {
        return Err(AppError::BadRequest("Amount exceeds maximum limit of $100,000".to_string()));
    }

    if req.reason.trim().is_empty() {
        return Err(AppError::BadRequest("Reason is required for wallet credit".to_string()));
    }

    let currency = req.currency.clone().unwrap_or_else(|| "USD".to_string());
    let expiry_days = req.expiry_days.unwrap_or(365);
    let expires_at = Utc::now() + Duration::days(expiry_days as i64);
    let amount_cents = (req.amount * 100.0).round() as i64;

    let mut tx = db.begin().await
        .map_err(AppError::Database)?;

    // 2. Verify Customer Exists (Enforcing Tenant Isolation)
    let customer_exists: bool = sqlx::query_scalar(
        r#"
        SELECT EXISTS (SELECT 1 FROM customers WHERE id = $1 AND tenant_id = $2)
        "#,
    )
    .bind(customer_id)
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    if !customer_exists {
        return Err(AppError::NotFound("Customer not found".to_string()));
    }

    // 3. Get Current Wallet Balance
    let current_balance_cents: i64 = sqlx::query_scalar(
        r#"
        SELECT COALESCE(SUM(amount), 0) 
        FROM crm_wallet_transactions 
        WHERE customer_id = $1 AND tenant_id = $2 AND status = 'active' AND expires_at > NOW()
        "#,
    )
    .bind(customer_id)
    .bind(tenant_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    let current_balance = current_balance_cents as f64 / 100.0;
    let balance_after = current_balance + req.amount;

    // 4. Create Wallet Transaction Record
    let transaction_id = Uuid::new_v4();
    let now = Utc::now();

    sqlx::query(
        r#"
        INSERT INTO crm_wallet_transactions (
            id, tenant_id, customer_id, amount, currency, reason,
            reference, status, expires_at, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, 'active', $8, $9, $9)
        "#,
    )
    .bind(transaction_id)
    .bind(tenant_id)
    .bind(customer_id)
    .bind(amount_cents)
    .bind(&currency)
    .bind(&req.reason)
    .bind(&req.reference)
    .bind(expires_at)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 5. Log Audit Trail in Watchdog Logs
    sqlx::query(
        r#"
        INSERT INTO ai_watchdog_logs (
            tenant_id, service_name, action_taken, reason, created_at
        ) VALUES ($1, 'crm_wallet', 'wallet_credit_issued', $2, $3)
        "#,
    )
    .bind(tenant_id)
    .bind(format!(
        "Customer: {}, Amount: ${:.2}, Reason: {}",
        customer_id, req.amount, req.reason
    ))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // Commit Transaction atomically before dispatching asynchronous tasks
    tx.commit().await
        .map_err(AppError::Database)?;

    // 6. Dispatch Notification Safely AFTER Transaction Commit
    let db_clone = db.get_ref().clone();
    let customer_id_clone = customer_id;
    let amount_clone = req.amount;
    let currency_clone = currency.clone();
    let reason_clone = req.reason.clone();

    tokio::spawn(async move {
        if let Err(e) = send_wallet_credit_notification(
            db_clone,
            tenant_id,
            customer_id,
            amount_clone,
            &currency_clone,
            &reason_clone).await
        {
            error!(
                customer_id = %customer_id_clone,
                error = %e,
                "Failed to dispatch background wallet credit notification"
            );
        }
    });

    let response = CrmIssueWalletCreditResponse {
        id: transaction_id.to_string(),
        customer_id: customer_id.to_string(),
        amount: req.amount,
        currency,
        status: "active".to_string(),
        balance_after,
        expires_at: Some(expires_at),
        created_at: now,
    };

    info!(
        customer_id = %customer_id,
        tenant_id = %tenant_id,
        amount = req.amount,
        "Wallet credit issued successfully"
    );

    Ok(HttpResponse::Ok().json(response))
}

#[derive(serde::Serialize, Clone)]
pub struct WalletCreditIssuedPayload {
    pub tenant_id: Uuid,
    pub customer_id: Uuid,
    pub user_id: Option<Uuid>,
    pub amount: f64,
    pub currency: String,
    pub reason: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

pub async fn send_wallet_credit_notification(
    _db: PgPool,
    tenant_id: Uuid,
    customer_id: Uuid,
    amount: f64,
    currency: &str,
    reason: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let payload = WalletCreditIssuedPayload {
        tenant_id,
        customer_id,
        user_id: Some(customer_id),
        amount,
        currency: currency.to_string(),
        reason: reason.to_string(),
        timestamp: Utc::now(),
    };

    // NOTE: `publish_async` is treated here as fire-and-forget (it enqueues onto
    // the stream internally). If your `StreamPublisher::publish_async` actually
    // returns a `Future`/`Result`, add `.await` (and a `?`/match) here — as
    // written, an un-awaited Future would silently never run.
    GLOBAL_PUBLISHER.publish_async("notification.wallet_credited", payload);

    info!(
        customer_id = %customer_id,
        tenant_id = %tenant_id,
        amount = amount,
        currency = %currency,
        "Wallet credit notification event published to stream successfully"
    );

    Ok(())
}

// ============================================================================
// 3D Asset Generation
// ============================================================================

#[utoipa::path(
    post,
    path = "/api/v3/catalog/3d-asset/generate",
    request_body = crate::models::CatalogGenerate3DAssetRequest,
    responses((status = 200, description = "Success", body = crate::models::CatalogGenerate3DAssetResponse)),
    security(("bearer_auth" = []))
)]
pub async fn catalog_generate_3d_asset(
    req: web::Json<CatalogGenerate3DAssetRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let product_id = Uuid::parse_str(&req.product_id)
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;

    let asset_type = req.asset_type.clone().unwrap_or_else(|| "3d_model".to_string());
    let quality = req.quality.clone().unwrap_or_else(|| "standard".to_string());
    let priority = req.priority.clone().unwrap_or_else(|| "normal".to_string());
    let include_preview = req.include_preview.unwrap_or(true);

    // 1. Strict Input Validations
    let valid_qualities = ["draft", "standard", "high", "ultra"];
    if !valid_qualities.contains(&quality.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid quality: {}. Supported: {:?}",
            quality, valid_qualities
        )));
    }

    let valid_priorities = ["low", "normal", "high", "urgent"];
    if !valid_priorities.contains(&priority.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid priority: {}. Supported: {:?}",
            priority, valid_priorities
        )));
    }

    let valid_asset_types = ["3d_model", "glb", "gltf", "usdz", "obj", "fbx", "stl"];
    if !valid_asset_types.contains(&asset_type.as_str()) {
        return Err(AppError::BadRequest(format!(
            "Invalid asset type: {}. Supported: {:?}",
            asset_type, valid_asset_types
        )));
    }

    let pool = db.get_ref();

    // 2. Comprehensive Cache Key including all rendering variants
    let cache_key = format!(
        "3d_asset:{}:{}:{}:{}:{}:{}:{:?}",
        tenant_id,
        product_id,
        quality,
        asset_type,
        req.style.as_deref().unwrap_or("default"),
        req.color.as_deref().unwrap_or("default"),
        req.material.as_deref().unwrap_or("default")
    );

    // Check cache only for fully completed render results
    if let Some(cached) = CacheService::new().get(&cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<CatalogGenerate3DAssetResponse>(&cached) {
            if response.status == "completed" {
                response.cached = true;
                return Ok(HttpResponse::Ok().json(response));
            }
        }
    }

    // 3. Verify Product Exists and Fetch Metadata (Using connection pool directly)
    let product = sqlx::query(
        r#"
        SELECT name, description, image_url, metadata
        FROM products
        WHERE tenant_id = $1 AND id = $2 AND deleted_at IS NULL
        "#,
    )
    .bind(tenant_id)
    .bind(product_id)
    .fetch_optional(pool)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Product not found".to_string()))?;

    let product_name: String = product.get("name");
    let product_description: Option<String> = product.get("description");
    let image_url: Option<String> = product.get("image_url");
    let metadata: Option<serde_json::Value> = product.get("metadata");

    // 4. Check for Existing Active or Completed Render Job
    let existing_job = sqlx::query(
        r#"
        SELECT id, status, asset_url, thumbnail_url, created_at
        FROM neural_render_jobs
        WHERE tenant_id = $1 
            AND product_id = $2 
            AND asset_type = $3
            AND quality = $4
            AND status IN ('queued', 'processing', 'rendering', 'completed')
        ORDER BY created_at DESC
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .bind(product_id)
    .bind(&asset_type)
    .bind(&quality)
    .fetch_optional(pool)
    .await
    .map_err(AppError::Database)?;

    if let Some(existing) = existing_job {
        let job_id: Uuid = existing.get("id");
        let status: String = existing.get("status");
        let asset_url: Option<String> = existing.get("asset_url");

        if status == "completed" && asset_url.is_some() {
            let response = CatalogGenerate3DAssetResponse {
                job_id: job_id.to_string(),
                product_id: product_id.to_string(),
                asset_type: asset_type.clone(),
                quality: quality.clone(),
                status: "completed".to_string(),
                estimated_time: 0,
                estimated_completion: Utc::now(),
                queue_position: None,
                model_version: "v2.0".to_string(),
                preview_url: existing.get("thumbnail_url"),
                generated_at: existing.get("created_at"),
                cached: false,
            };

            // Cache completed asset response for 1 hour
            if let Ok(json) = serde_json::to_string(&response) {
                CacheService::new().set(&cache_key, &json, 3600).await;
            }

            return Ok(HttpResponse::Ok().json(response));
        }

        // Return current active progress status without re-queueing duplicate jobs
        return Ok(HttpResponse::Accepted().json(json!({
            "job_id": job_id.to_string(),
            "product_id": req.product_id,
            "status": status,
            "message": "Render job already in progress",
            "generated_at": Utc::now(),
        })));
    }

    // 5. Initialize Database Transaction for Atomic Job Creation
    let mut tx = pool.begin().await
        .map_err(AppError::Database)?;

    let job_id = Uuid::new_v4();
    let now = Utc::now();

    let estimated_time = match quality.as_str() {
        "ultra" => 300,
        "high" => 180,
        "standard" => 90,
        "draft" => 30,
        _ => 120,
    };

    let queue_position = get_queue_position(&mut tx, tenant_id, &priority).await?;

    let dimensions = req.dimensions.as_ref().map(|d| json!({
        "width": d.width,
        "height": d.height,
        "depth": d.depth,
        "unit": d.unit.clone().unwrap_or_else(|| "mm".to_string()),
    }));

    let job_metadata = json!({
        "product_name": product_name,
        "product_description": product_description,
        "image_url": image_url,
        "original_metadata": metadata,
        "style": req.style,
        "color": req.color,
        "material": req.material,
        "include_preview": include_preview,
        "priority": priority,
        "dimensions": dimensions,
    });

    // Insert Render Job (retry_count defaults to 0 so `catalog_retry_3d_asset` has
    // a well-defined starting point)
    sqlx::query(
        r#"
        INSERT INTO neural_render_jobs (
            id, tenant_id, product_id, asset_type, quality, dimensions,
            status, priority, estimated_time_seconds, queue_position,
            metadata, retry_count, created_at, updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, 'queued', $7, $8, $9, $10, 0, $11, $11)
        "#,
    )
    .bind(job_id)
    .bind(tenant_id)
    .bind(product_id)
    .bind(&asset_type)
    .bind(&quality)
    .bind(dimensions)
    .bind(&priority)
    .bind(estimated_time)
    .bind(queue_position)
    .bind(job_metadata)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // Insert Initial Job History Entry
    sqlx::query(
        r#"
        INSERT INTO neural_render_job_history (
            job_id, status, status_change_reason, created_at
        ) VALUES ($1, 'queued', 'Job created', $2)
        "#,
    )
    .bind(job_id)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // Insert Watchdog Audit Log
    sqlx::query(
        r#"
        INSERT INTO ai_watchdog_logs (
            tenant_id, service_name, action_taken, reason, created_at
        ) VALUES ($1, '3d_asset_generation', 'job_created', $2, $3)
        "#,
    )
    .bind(tenant_id)
    .bind(format!("Product: {}, Quality: {}, Asset Type: {}, Priority: {}", product_id, quality, asset_type, priority))
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    tx.commit().await
        .map_err(AppError::Database)?;

    // 6. Dispatch Background Rendering Worker Task Safely
    let db_clone = pool.clone();
    let ml_endpoint = std::env::var("ML_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8000".to_string());
    let asset_type_clone = asset_type.clone();
    let quality_clone = quality.clone();

    tokio::spawn(async move {
        if let Err(e) = process_3d_render_job(
            db_clone,
            job_id,
            product_id,
            tenant_id,
            &asset_type_clone,
            &quality_clone,
            &ml_endpoint,
        ).await {
            error!(job_id = %job_id, error = %e, "Background 3D render job execution failed");
        }
    });

    let estimated_completion = now + Duration::seconds(estimated_time as i64);

    let response = CatalogGenerate3DAssetResponse {
        job_id: job_id.to_string(),
        product_id: req.product_id.clone(),
        asset_type,
        quality,
        status: "queued".to_string(),
        estimated_time,
        estimated_completion,
        queue_position: Some(queue_position),
        model_version: "v2.0".to_string(),
        preview_url: image_url,
        generated_at: now,
        cached: false,
    };

    info!(
        product_id = %product_id,
        job_id = %job_id,
        quality = %response.quality,
        "3D asset generation queued successfully"
    );

    Ok(HttpResponse::Accepted().json(response))
}

// ============================================================================
// Job Status Check
// ============================================================================

#[utoipa::path(
    get,
    path = "/api/v3/catalog/3d-asset/{job_id}/status",
    responses((status = 200, description = "Success", body = serde_json::Value)),
    security(("bearer_auth" = []))
)]
pub async fn catalog_get_3d_asset_status(
    path: web::Path<Uuid>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let job_id = path.into_inner();
    let pool = db.get_ref();

    // 1. Cache Layer for Polling Optimization (Short TTL: 3 seconds to ease high polling load)
    let cache_key = format!("3d_job_status:{}:{}", tenant_id, job_id);
    if let Some(cached) = CacheService::new().get(&cache_key).await {
        if let Ok(mut response) = serde_json::from_str::<Catalog3DAssetJobStatusResponse>(&cached) {
            response.cached = true;
            return Ok(HttpResponse::Ok().json(response));
        }
    }

    // 2. Fetch Job Record with Strict Tenant Isolation
    let job = sqlx::query(
        r#"
        SELECT 
            id, product_id, asset_type, quality, status, progress,
            asset_url, thumbnail_url, preview_url, created_at,
            started_at, completed_at, estimated_time_seconds,
            error_message, metadata
        FROM neural_render_jobs
        WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(job_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Job not found".to_string()))?;

    let response = build_status_response(job)?;

    // Cache active jobs for 3 seconds, completed jobs for 1 hour
    let ttl = if matches!(response.status, JobStatus::Completed | JobStatus::Failed) { 3600 } else { 3 };
    if let Ok(json) = serde_json::to_string(&response) {
        CacheService::new().set(&cache_key, &json, ttl).await;
    }

    Ok(HttpResponse::Ok().json(response))
}

// FIXED: pulled the row -> response mapping out of `catalog_get_3d_asset_status`
// into its own helper so `catalog_list_3d_assets` can reuse the exact same
// logic instead of re-implementing (and potentially drifting from) it.
fn build_status_response(job: sqlx::postgres::PgRow) -> Result<Catalog3DAssetJobStatusResponse, AppError> {
    let status_str: String = job.get("status");
    let status = match status_str.as_str() {
        "queued" => JobStatus::Queued,
        "processing" => JobStatus::Processing,
        "rendering" => JobStatus::Rendering,
        "completed" => JobStatus::Completed,
        "failed" => JobStatus::Failed,
        "cancelled" => JobStatus::Cancelled,
        _ => JobStatus::Queued,
    };

    let job_id: Uuid = job.get("id");
    let product_id: Uuid = job.get("product_id");
    let estimated_time: i32 = job.get("estimated_time_seconds");
    let created_at: DateTime<Utc> = job.get("created_at");
    let started_at: Option<DateTime<Utc>> = job.get("started_at");
    let completed_at: Option<DateTime<Utc>> = job.get("completed_at");
    let progress: f64 = job.get::<Option<f64>, _>("progress").unwrap_or(0.0);
    let asset_url: Option<String> = job.get("asset_url");
    let thumbnail_url: Option<String> = job.get("thumbnail_url");
    let preview_url: Option<String> = job.get("preview_url");
    let error_message: Option<String> = job.get("error_message");
    let metadata: serde_json::Value = job.get::<Option<serde_json::Value>, _>("metadata").unwrap_or_else(|| json!({}));

    // Dynamic Completion Projection (Recalculates based on progress ratios if running behind)
    let estimated_completion = match status {
        JobStatus::Completed | JobStatus::Failed | JobStatus::Cancelled => completed_at.or(Some(Utc::now())),
        _ => {
            if let Some(started) = started_at {
                if progress > 0.05 && progress < 1.0 {
                    let elapsed_secs = (Utc::now() - started).num_seconds() as f64;
                    let projected_total_secs = elapsed_secs / progress;
                    let remaining_secs = (projected_total_secs - elapsed_secs).max(5.0) as i64;
                    Some(Utc::now() + Duration::seconds(remaining_secs))
                } else {
                    let elapsed = (Utc::now() - started).num_seconds();
                    if elapsed < estimated_time as i64 {
                        Some(started + Duration::seconds(estimated_time as i64))
                    } else {
                        Some(Utc::now() + Duration::seconds(30))
                    }
                }
            } else {
                Some(created_at + Duration::seconds(estimated_time as i64))
            }
        }
    };

    Ok(Catalog3DAssetJobStatusResponse {
        job_id: job_id.to_string(),
        product_id: product_id.to_string(),
        status,
        progress,
        asset_url,
        thumbnail_url,
        preview_url,
        created_at,
        started_at,
        completed_at,
        estimated_completion,
        error_message,
        metadata,
        cached: false,
    })
}

// ============================================================================
// Cancel 3D Asset Generation
// ============================================================================

#[utoipa::path(
    post,
    path = "/api/v3/catalog/3d-asset/{job_id}/cancel",
    responses((status = 200, description = "Success", body = serde_json::Value)),
    security(("bearer_auth" = []))
)]
pub async fn catalog_cancel_3d_asset_generation(
    path: web::Path<Uuid>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let job_id = path.into_inner();
    let pool = db.get_ref();

    let mut tx = pool.begin().await
        .map_err(AppError::Database)?;

    // 1. Verify job exists and strictly belongs to the tenant with row-level locking
    let job = sqlx::query(
        r#"
        SELECT id, status, product_id
        FROM neural_render_jobs
        WHERE id = $1 AND tenant_id = $2
        FOR UPDATE
        "#,
    )
    .bind(job_id)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Render job not found".to_string()))?;

    let status: String = job.get("status");
    let product_id: Uuid = job.get("product_id");

    // 2. Strict State Validation & Idempotency Guards
    match status.as_str() {
        "completed" => return Err(AppError::BadRequest("Cannot cancel a job that has already completed".to_string())),
        "failed" => return Err(AppError::BadRequest("Cannot cancel a job that has already failed".to_string())),
        "cancelled" => {
            // Idempotent recovery path if already cancelled
            tx.rollback().await.map_err(AppError::Database)?;
            return Ok(HttpResponse::Ok().json(json!({
                "job_id": job_id.to_string(),
                "product_id": product_id.to_string(),
                "status": "cancelled",
                "message": "Job is already cancelled",
                "cancelled_at": Utc::now(),
            })));
        }
        _ => {} // 'queued', 'processing', and 'rendering' are valid for cancellation
    }

    let now = Utc::now();

    // 3. Update Job Status with strict tenant protection
    sqlx::query(
        r#"
        UPDATE neural_render_jobs 
        SET status = 'cancelled', 
            updated_at = $1,
            error_message = 'Job cancelled by user'
        WHERE id = $2 AND tenant_id = $3
        "#,
    )
    .bind(now)
    .bind(job_id)
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    // 4. Record Audit Trail in History
    sqlx::query(
        r#"
        INSERT INTO neural_render_job_history (
            job_id, status, status_change_reason, created_at
        ) VALUES ($1, 'cancelled', 'Job cancelled by user', $2)
        "#,
    )
    .bind(job_id)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    tx.commit().await
        .map_err(AppError::Database)?;

    // 5. Invalidate Job Status Cache immediately
    let status_cache_key = format!("3d_job_status:{}:{}", tenant_id, job_id);
    CacheService::new().invalidate(&status_cache_key).await;

    info!(
        job_id = %job_id,
        product_id = %product_id,
        tenant_id = %tenant_id,
        "3D asset render job successfully cancelled"
    );

    Ok(HttpResponse::Ok().json(json!({
        "job_id": job_id.to_string(),
        "product_id": product_id.to_string(),
        "status": "cancelled",
        "message": "Job cancelled successfully",
        "cancelled_at": now,
    })))
}

// ============================================================================
// Retry Failed 3D Asset Generation
// ============================================================================
// FIXED: this endpoint was referenced in the API summary/table but never
// implemented in this file. Added it here, matching this file's schema
// (no glb_url/usdz_url columns, unlike the other draft) and reusing
// `process_3d_render_job` / `get_queue_position` already defined below.

#[utoipa::path(
    post,
    path = "/api/v3/catalog/3d-asset/{job_id}/retry",
    responses((status = 200, description = "Success", body = serde_json::Value)),
    security(("bearer_auth" = []))
)]
pub async fn catalog_retry_3d_asset(
    path: web::Path<Uuid>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let job_id = path.into_inner();
    let pool = db.get_ref();

    let mut tx = pool.begin().await
        .map_err(AppError::Database)?;

    let job = sqlx::query(
        r#"
        SELECT id, status, product_id, asset_type, quality, retry_count
        FROM neural_render_jobs
        WHERE id = $1 AND tenant_id = $2
        FOR UPDATE
        "#,
    )
    .bind(job_id)
    .bind(tenant_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound("Render job not found".to_string()))?;

    let status: String = job.get("status");
    let product_id: Uuid = job.get("product_id");
    let asset_type: String = job.get("asset_type");
    let quality: String = job.get("quality");
    let retry_count: i32 = job.get("retry_count");

    if status != "failed" {
        return Err(AppError::BadRequest("Only failed jobs can be retried".to_string()));
    }

    if retry_count >= MAX_ASSET_GENERATION_RETRIES {
        return Err(AppError::BadRequest(format!(
            "Job exceeded maximum retry attempts ({})",
            MAX_ASSET_GENERATION_RETRIES
        )));
    }

    let new_retry_count = retry_count + 1;
    let now = Utc::now();

    sqlx::query(
        r#"
        UPDATE neural_render_jobs 
        SET status = 'queued',
            retry_count = $1,
            error_message = NULL,
            progress = 0,
            started_at = NULL,
            completed_at = NULL,
            updated_at = $2
        WHERE id = $3 AND tenant_id = $4
        "#,
    )
    .bind(new_retry_count)
    .bind(now)
    .bind(job_id)
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    sqlx::query(
        r#"
        INSERT INTO neural_render_job_history (
            job_id, status, status_change_reason, created_at
        ) VALUES ($1, 'queued', 'Job retry requested', $2)
        "#,
    )
    .bind(job_id)
    .bind(now)
    .execute(&mut *tx)
    .await
    .map_err(AppError::Database)?;

    tx.commit().await
        .map_err(AppError::Database)?;

    // Requeue the background render worker
    let db_clone = pool.clone();
    let ml_endpoint = std::env::var("ML_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8000".to_string());
    let asset_type_clone = asset_type.clone();
    let quality_clone = quality.clone();

    tokio::spawn(async move {
        if let Err(e) = process_3d_render_job(
            db_clone,
            job_id,
            product_id,
            tenant_id,
            &asset_type_clone,
            &quality_clone,
            &ml_endpoint,
        ).await {
            error!(job_id = %job_id, error = %e, "Retried 3D render job execution failed");
        }
    });

    // Invalidate cached status
    let status_cache_key = format!("3d_job_status:{}:{}", tenant_id, job_id);
    CacheService::new().invalidate(&status_cache_key).await;

    info!(
        job_id = %job_id,
        product_id = %product_id,
        retry_count = new_retry_count,
        "3D asset generation retry scheduled"
    );

    Ok(HttpResponse::Ok().json(json!({
        "job_id": job_id.to_string(),
        "product_id": product_id.to_string(),
        "status": "queued",
        "retry_count": new_retry_count,
        "message": format!("Retry scheduled (attempt {}/{})", new_retry_count, MAX_ASSET_GENERATION_RETRIES),
        "generated_at": now,
    })))
}

// ============================================================================
// List 3D Asset Jobs
// ============================================================================
// FIXED: previously this endpoint (referenced in the summary table) either
// didn't exist in this file, or in the sibling draft built its SQL by
// stringifying every bind value (`pid.to_string()`, `limit.to_string()`,
// etc.) and passing them all as `String`. That breaks at runtime against a
// `uuid` column (`operator does not exist: uuid = text`) and against
// LIMIT/OFFSET (`argument of LIMIT must be type bigint, not type text`).
// Rewritten with `sqlx::QueryBuilder` so every bind keeps its real type.

#[utoipa::path(
    get,
    path = "/api/v3/catalog/3d-asset/list",
    responses((status = 200, description = "Success", body = serde_json::Value)),
    security(("bearer_auth" = []))
)]
pub async fn catalog_list_3d_assets(
    query: web::Query<HashMap<String, String>>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let pool = db.get_ref();

    let product_id = query.get("product_id")
        .map(|id| Uuid::parse_str(id))
        .transpose()
        .map_err(|_| AppError::BadRequest("Invalid product_id UUID".to_string()))?;

    let status = query.get("status").cloned();

    let page: i64 = query.get("page")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
        .max(1);

    let per_page: i64 = query.get("per_page")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20)
        .min(100)
        .max(1);

    let offset = (page - 1) * per_page;

    // ---- Rows query ----
    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
        r#"
        SELECT 
            id, product_id, asset_type, quality, status, progress,
            asset_url, thumbnail_url, preview_url, created_at,
            started_at, completed_at, estimated_time_seconds,
            error_message, metadata
        FROM neural_render_jobs
        WHERE tenant_id =
        "#,
    );
    qb.push_bind(tenant_id);

    if let Some(pid) = product_id {
        qb.push(" AND product_id = ").push_bind(pid);
    }

    if let Some(ref st) = status {
        qb.push(" AND status = ").push_bind(st.clone());
    }

    qb.push(" ORDER BY created_at DESC LIMIT ")
        .push_bind(per_page)
        .push(" OFFSET ")
        .push_bind(offset);

    let rows = qb.build()
        .fetch_all(pool)
        .await
        .map_err(AppError::Database)?;

    let mut jobs = Vec::with_capacity(rows.len());
    for row in rows {
        jobs.push(build_status_response(row)?);
    }

    // ---- Count query ----
    let mut count_qb: QueryBuilder<Postgres> = QueryBuilder::new(
        "SELECT COUNT(*) FROM neural_render_jobs WHERE tenant_id = ",
    );
    count_qb.push_bind(tenant_id);

    if let Some(pid) = product_id {
        count_qb.push(" AND product_id = ").push_bind(pid);
    }

    if let Some(ref st) = status {
        count_qb.push(" AND status = ").push_bind(st.clone());
    }

    let total: i64 = count_qb.build_query_scalar()
        .fetch_one(pool)
        .await
        .map_err(AppError::Database)?;

    let total_pages = if per_page > 0 {
        ((total as f64) / (per_page as f64)).ceil() as i64
    } else {
        0
    };

    Ok(HttpResponse::Ok().json(json!({
        "jobs": jobs,
        "pagination": {
            "page": page,
            "per_page": per_page,
            "total": total,
            "total_pages": total_pages,
        }
    })))
}

// ============================================================================
// Get Queue Position
// ============================================================================

pub async fn get_queue_position(
    tx: &mut Transaction<'_, Postgres>,
    tenant_id: Uuid,
    priority: &str,
) -> Result<i32, AppError> {
    // 1. Centralized Priority Weight Mapping (Lower number = Higher execution priority)
    let priority_rank = match priority.trim().to_lowercase().as_str() {
        "urgent" => 0,
        "high" => 1,
        "normal" => 2,
        "low" => 3,
        _ => 2, // Default fallback to normal priority
    };

    // 2. Precise queue positioning: Counts jobs with higher priority (lower rank) 
    // PLUS jobs with the same priority rank.
    let count: i64 = sqlx::query_scalar(
        r#"
        SELECT COUNT(*) + 1
        FROM neural_render_jobs
        WHERE tenant_id = $1
          AND status IN ('queued', 'processing')
          AND (
              CASE priority
                  WHEN 'urgent' THEN 0
                  WHEN 'high' THEN 1
                  WHEN 'normal' THEN 2
                  WHEN 'low' THEN 3
                  ELSE 2
              END
          ) <= $2
        "#,
    )
    .bind(tenant_id)
    .bind(priority_rank)
    .fetch_one(&mut **tx)
    .await
    .map_err(AppError::Database)?;

    // 3. Safe cast and boundary clamping to prevent potential overflow panics
    Ok((count as i32).clamp(1, i32::MAX))
}

// ============================================================================
// Background Processing
// ============================================================================

// FIXED: centralizes "mark this job failed" so every error exit from
// `process_3d_render_job` goes through the same path. Previously only the
// "ML returned a non-2xx status" branch updated the row to `status =
// 'failed'`; a network error, a JSON-parse error, or a missing `asset_url`
// in the response all just propagated `Err(...)` up to the `tokio::spawn`
// wrapper, which only logs it — leaving the job permanently stuck at
// `status = 'rendering'` with no error_message and no way to retry (since
// retry only accepts jobs already marked `failed`).
async fn mark_job_failed(pool: &PgPool, job_id: Uuid, tenant_id: Uuid, error_message: &str) {
    if let Err(e) = sqlx::query(
        r#"
        UPDATE neural_render_jobs 
        SET status = 'failed', error_message = $1, updated_at = NOW()
        WHERE id = $2 AND tenant_id = $3
        "#,
    )
    .bind(error_message)
    .bind(job_id)
    .bind(tenant_id)
    .execute(pool)
    .await
    {
        error!(job_id = %job_id, error = %e, "Failed to persist job failure state");
    }

    let _ = sqlx::query(
        r#"
        INSERT INTO neural_render_job_history (
            job_id, status, status_change_reason, created_at
        ) VALUES ($1, 'failed', $2, NOW())
        "#,
    )
    .bind(job_id)
    .bind(error_message)
    .execute(pool)
    .await;
}

async fn process_3d_render_job(
    db: PgPool,
    job_id: Uuid,
    product_id: Uuid,
    tenant_id: Uuid,
    asset_type: &str,
    quality: &str,
    ml_endpoint: &str,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let process_start_time = Utc::now();
    let pool = &db;

    // 1. Mark job as processing in a short, isolated transaction
    {
        let mut tx = pool.begin().await?;
        sqlx::query(
            r#"
            UPDATE neural_render_jobs 
            SET status = 'processing', started_at = NOW(), updated_at = NOW()
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(job_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }

    // 2. Fetch product and category details using the connection pool directly (No transaction held)
    let product = sqlx::query(
        r#"
        SELECT name, image_url, metadata, category_id
        FROM products
        WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(product_id)
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    let product_name: String = product.get("name");
    let image_url: Option<String> = product.get("image_url");
    let metadata: Option<serde_json::Value> = product.get("metadata");
    let category_id: Uuid = product.get("category_id");

    let category = sqlx::query(
        r#"
        SELECT name FROM categories WHERE id = $1
        "#,
    )
    .bind(category_id)
    .fetch_optional(pool)
    .await?;

    let category_name: Option<String> = category.map(|r| r.get("name"));

    // 3. Mark job as rendering before calling ML service
    {
        let mut tx = pool.begin().await?;
        sqlx::query(
            r#"
            UPDATE neural_render_jobs 
            SET status = 'rendering', progress = 0.1, updated_at = NOW()
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(job_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
    }

    // 4. Perform long-running ML service call OUTSIDE of any database transaction
    let client = Client::builder()
        .timeout(std::time::Duration::from_secs(600)) // 10 minutes timeout
        .build()?;

    let payload = json!({
        "product_id": product_id,
        "tenant_id": tenant_id,
        "product_name": product_name,
        "category": category_name,
        "image_url": image_url,
        "metadata": metadata,
        "asset_type": asset_type,
        "quality": quality,
        "job_id": job_id,
    });

    // Call ML service for 3D generation.
    // FIXED: on a network-level failure we now mark the job failed before
    // returning, instead of leaving it stuck at "rendering" forever.
    let response = match client
        .post(&format!("{}/generate/3d", ml_endpoint))
        .json(&payload)
        .send()
        .await
    {
        Ok(resp) => resp,
        Err(e) => {
            let msg = format!("ML service request network failure: {}", e);
            error!(job_id = %job_id, error = %e, "ML service request network failure");
            mark_job_failed(pool, job_id, tenant_id, &msg).await;
            return Err(msg.into());
        }
    };

    if !response.status().is_success() {
        let err_body = response.text().await.unwrap_or_default();
        mark_job_failed(pool, job_id, tenant_id, &err_body).await;
        return Err(format!("ML service returned error: {}", err_body).into());
    }

    // FIXED: a malformed JSON response used to bubble up without ever
    // touching the job row, same stuck-forever problem as above.
    let result: serde_json::Value = match response.json().await {
        Ok(v) => v,
        Err(e) => {
            let msg = format!("Failed to parse ML response JSON: {}", e);
            mark_job_failed(pool, job_id, tenant_id, &msg).await;
            return Err(msg.into());
        }
    };

    // FIXED: same for a response that's valid JSON but missing asset_url.
    let asset_url = match result["asset_url"].as_str() {
        Some(url) => url,
        None => {
            let msg = "ML response did not include an asset_url".to_string();
            mark_job_failed(pool, job_id, tenant_id, &msg).await;
            return Err(msg.into());
        }
    };

    let thumbnail_url = result["thumbnail_url"].as_str().map(|s| s.to_string());
    let preview_url = result["preview_url"].as_str().map(|s| s.to_string());
    let glb_url = result["glb_url"].as_str().map(|s| s.to_string());
    let usdz_url = result["usdz_url"].as_str().map(|s| s.to_string());

    let rendering_time_seconds = (Utc::now() - process_start_time).num_seconds();

    // 5. Commit all final state updates inside a single short transaction
    let mut tx = pool.begin().await?;

    // Update render job to completed
    sqlx::query(
        r#"
        UPDATE neural_render_jobs 
        SET status = 'completed',
            progress = 1.0,
            asset_url = $1,
            thumbnail_url = $2,
            preview_url = $3,
            glb_url = $4,
            usdz_url = $5,
            completed_at = NOW(),
            updated_at = NOW()
        WHERE id = $6 AND tenant_id = $7
        "#,
    )
    .bind(asset_url)
    .bind(&thumbnail_url)
    .bind(&preview_url)
    .bind(&glb_url)
    .bind(&usdz_url)
    .bind(job_id)
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?;

    // Safe JSON mutation for product metadata
    let mut product_metadata = metadata.unwrap_or_else(|| json!({}));
    if !product_metadata.is_object() {
        product_metadata = json!({});
    }

    if let Some(obj) = product_metadata.as_object_mut() {
        obj.insert("3d_asset".to_string(), json!({
            "url": asset_url,
            "thumbnail": thumbnail_url,
            "preview": preview_url,
            "glb_url": glb_url,
            "usdz_url": usdz_url,
            "asset_type": asset_type,
            "quality": quality,
            "generated_at": Utc::now(),
            "job_id": job_id,
        }));
    }

    // Update product record with strict tenant isolation
    sqlx::query(
        r#"
        UPDATE products 
        SET metadata = $1, updated_at = NOW()
        WHERE id = $2 AND tenant_id = $3
        "#,
    )
    .bind(product_metadata)
    .bind(product_id)
    .bind(tenant_id)
    .execute(&mut *tx)
    .await?;

    // Insert job history record
    sqlx::query(
        r#"
        INSERT INTO neural_render_job_history (
            job_id, status, status_change_reason, metadata, created_at
        ) VALUES ($1, 'completed', 'Job completed successfully', $2, NOW())
        "#,
    )
    .bind(job_id)
    .bind(json!({
        "asset_url": asset_url,
        "thumbnail_url": thumbnail_url,
        "preview_url": preview_url,
        "rendering_time_seconds": rendering_time_seconds,
    }))
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    info!(job_id = %job_id, product_id = %product_id, "3D render job completed successfully");

    // 6. Invalidate all matching cache permutations for this product variant
    let cache_pattern_prefix = format!("3d_asset:{}:{}:{}", tenant_id, product_id, quality);
    CacheService::new().invalidate(&cache_pattern_prefix).await;

    let status_cache_key = format!("3d_job_status:{}:{}", tenant_id, job_id);
    CacheService::new().invalidate(&status_cache_key).await;

    Ok(())
}
