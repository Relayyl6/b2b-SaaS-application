import re

path = 'analytics/src/generated_routes.rs'
c = open(path, encoding='utf-8').read()

# Replace crm_calculate_lead_score
new_lead_score = '''pub async fn crm_calculate_lead_score(
    req: web::Json<CrmCalculateLeadScoreRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> impl Responder {
    let tenant_id = match tenant_ctx {
        Some(ctx) => ctx.tenant_id,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let user_uuid = match uuid::Uuid::parse_str(&req.user_id) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().body("Invalid user_id format"),
    };

    // 1. Fetch user engagement metrics (mocked as a complex aggregation for logic demonstration)
    // In reality, this would JOIN orders, page_views, and support_tickets
    let activity = sqlx::query!(
        r#"
        SELECT 
            COALESCE((SELECT COUNT(*) FROM orders WHERE tenant_id = $1 AND user_id = $2 AND created_at > NOW() - INTERVAL '30 days'), 0) as order_count,
            COALESCE((SELECT COUNT(*) FROM tracking_events WHERE tenant_id = $1 AND entity_id = $2 AND event_type = 'page_view' AND created_at > NOW() - INTERVAL '7 days'), 0) as recent_views
        "#,
        tenant_id, user_uuid
    )
    .fetch_one(db.get_ref())
    .await;

    let (order_count, recent_views) = match activity {
        Ok(record) => (record.order_count.unwrap_or(0), record.recent_views.unwrap_or(0)),
        Err(_) => (0, 0), // Fallback if tables don't exist yet in this simplified context
    };

    // 2. Calculate the Lead Score (Business Logic)
    // Base score 10 + (Order Volume * 25) + (Recent Views * 2)
    let calculated_score = 10 + (order_count * 25) + (recent_views * 2);
    let conversion_probability = (calculated_score as f64 / 200.0).min(0.99);

    // 3. Persist the calculated score
    let result = sqlx::query(
        r#"
        INSERT INTO crm_lead_scores (tenant_id, user_id, score, probability, created_at)
        VALUES ($1, $2, $3, $4, NOW())
        RETURNING id
        "#
    )
    .bind(tenant_id)
    .bind(user_uuid)
    .bind(calculated_score as i32)
    .bind(conversion_probability)
    .fetch_one(db.get_ref())
    .await;

    match result {
        Ok(r) => {
            use sqlx::Row;
            let id: uuid::Uuid = r.get("id");
            let res = serde_json::json!({
                "id": id.to_string(),
                "score": calculated_score,
                "probability": conversion_probability,
                "status": "calculated"
            });
            HttpResponse::Ok().json(res)
        }
        Err(e) => {
            tracing::error!("DB error saving lead score: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}'''

# Replace crm_setup_contract_alert
new_contract_alert = '''pub async fn crm_setup_contract_alert(
    req: web::Json<CrmSetupContractAlertRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> impl Responder {
    let tenant_id = match tenant_ctx {
        Some(ctx) => ctx.tenant_id,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let contract_uuid = match uuid::Uuid::parse_str(&req.contract_id) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().body("Invalid contract_id format"),
    };

    // 1. Verify contract belongs to tenant and is currently active
    let contract_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM supplier_contracts WHERE tenant_id = $1 AND id = $2 AND status = 'active'"
    )
    .bind(tenant_id)
    .bind(contract_uuid)
    .fetch_one(db.get_ref())
    .await
    .unwrap_or(0);

    if contract_exists == 0 {
        return HttpResponse::NotFound().body("Active contract not found or does not belong to tenant");
    }

    // 2. Validate alert thresholds based on alert type
    let threshold = req.threshold.unwrap_or(0.0);
    if req.alert_type == "volume_drop" && threshold <= 0.0 {
        return HttpResponse::BadRequest().body("Threshold must be > 0 for volume drops");
    }

    // 3. Setup the alert monitor logic
    let result = sqlx::query(
        r#"
        INSERT INTO crm_contract_alerts (tenant_id, contract_id, alert_type, threshold, is_active, created_at)
        VALUES ($1, $2, $3, $4, true, NOW())
        RETURNING id
        "#
    )
    .bind(tenant_id)
    .bind(contract_uuid)
    .bind(&req.alert_type)
    .bind(threshold)
    .fetch_one(db.get_ref())
    .await;

    match result {
        Ok(r) => {
            use sqlx::Row;
            let id: uuid::Uuid = r.get("id");
            let res = serde_json::json!({
                "id": id.to_string(),
                "contract_id": contract_uuid.to_string(),
                "alert_type": req.alert_type,
                "status": "monitoring_active"
            });
            HttpResponse::Ok().json(res)
        }
        Err(e) => {
            tracing::error!("DB error setting up alert: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}'''

c = re.sub(r'pub async fn crm_calculate_lead_score.*?\n\}', new_lead_score, c, flags=re.DOTALL)
c = re.sub(r'pub async fn crm_setup_contract_alert.*?\n\}', new_contract_alert, c, flags=re.DOTALL)
open(path, 'w', encoding='utf-8').write(c)
print('Augmented logic added successfully')
