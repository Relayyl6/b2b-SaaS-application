// ============================================================================
// handlers/procurement_handlers.rs
//
// AI-Driven Automated Purchase Order (PO) Generation
// POST /api/v1/ai/procurement/generate-pos
// ============================================================================

use actix_web::{web, HttpResponse};
use chrono::Utc;
use platform::errors::AppError;
use platform::tenant::TenantContext;
use redis::AsyncCommands;
use sqlx::{PgPool, Row};
use tracing::{error, info};
use uuid::Uuid;

use crate::handlers::missing_models::{GeneratePosRequest, GeneratePosResponse};

#[utoipa::path(
    post,
    path = "/api/v1/ai/procurement/generate-pos",
    request_body = GeneratePosRequest,
    responses(
        (status = 201, description = "PO queued for transmission", body = GeneratePosResponse),
        (status = 200, description = "No items need reordering"),
        (status = 400, description = "Invalid urgency value")
    )
)]
pub async fn ai_generate_pos(
    req: web::Json<GeneratePosRequest>,
    db: web::Data<PgPool>,
    redis_client: web::Data<redis::Client>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let now = Utc::now();

    // Input validation
    let urgency = req.urgency.as_deref().unwrap_or("normal").to_lowercase();
    if !["low", "normal", "high", "critical"].contains(&urgency.as_str()) {
        return Err(AppError::BadRequest(
            "urgency must be one of: low, normal, high, critical".to_string(),
        ));
    }

    // Open transaction-local FORCE RLS transaction for all procurement reads & writes
    let mut tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;

    // Scan inventory: find all products from this supplier below reorder point
    let low_stock = sqlx::query(
        r#"
        SELECT
            p.id            AS product_id,
            p.sku,
            p.name,
            i.quantity_on_hand,
            i.reorder_point,
            i.reorder_quantity,
            p.unit_price_cents
        FROM inventory_items i
        JOIN products p ON p.id = i.product_id AND p.tenant_id = $1
        WHERE i.tenant_id = $1
          AND p.supplier_id = $2
          AND i.quantity_on_hand <= i.reorder_point
        ORDER BY (i.quantity_on_hand - i.reorder_point) ASC
        LIMIT 500
        "#,
    )
    .bind(tenant_id)
    .bind(req.supplier_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| AppError::Database(e))?;

    if low_stock.is_empty() {
        let _ = tx.commit().await;
        return Ok(HttpResponse::Ok().json(serde_json::json!({
            "message": "No items require reordering for this supplier",
            "supplier_id": req.supplier_id,
            "line_items": 0
        })));
    }

    let line_items_count = low_stock.len() as i32;

    // Calculate total estimated cost
    let total_cost: i64 = low_stock
        .iter()
        .map(|row| {
            let qty: i32 = row.try_get("reorder_quantity").unwrap_or(0);
            let price: i64 = row.try_get("unit_price_cents").unwrap_or(0);
            qty as i64 * price
        })
        .sum();

    let po_id = Uuid::new_v4();

    // Insert PO record
    sqlx::query(
        r#"
        INSERT INTO ai_generated_pos
            (id, tenant_id, supplier_id, total_estimated_cost, status, urgency, line_items, created_at, updated_at)
        VALUES ($1, $2, $3, $4, 'draft', $5, $6, NOW(), NOW())
        "#,
    )
    .bind(po_id)
    .bind(tenant_id)
    .bind(req.supplier_id)
    .bind(total_cost as f64 / 100.0)
    .bind(&urgency)
    .bind(line_items_count)
    .execute(&mut *tx)
    .await
    .map_err(|e| AppError::Database(e))?;

    // Publish to Redis Stream for background EDI worker to process
    let event_payload = serde_json::json!({
        "event_type": "procurement.po.needed",
        "id": Uuid::new_v4(),
        "tenant_id": tenant_id,
        "po_id": po_id,
        "supplier_id": req.supplier_id,
        "urgency": urgency,
        "line_items_count": line_items_count,
        "total_cost_cents": total_cost,
        "created_at": now,
    });

    // Atomically sync PO generation to Central Event Store + Outbox -> stream:central_events
    crate::db::sync_central_event(
        &mut tx,
        tenant_id,
        platform::contracts::events::event_types::AI_PO_GENERATED,
        event_payload.clone(),
    )
    .await;

    // For high/critical urgency, immediately update DB status to 'transmitting'
    let po_status = if urgency == "high" || urgency == "critical" {
        sqlx::query(
            "UPDATE ai_generated_pos SET status = 'transmitting', updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
        )
        .bind(po_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;
        "transmitting"
    } else {
        "queued"
    };

    tx.commit().await.map_err(AppError::Database)?;

    let mut conn = redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            error!("Redis connection failed for PO generation: {}", e);
            AppError::Internal
        })?;

    let stream_key = format!("tenant:{}:stream:procurement.po.needed", tenant_id);
    let stream_payload = serde_json::to_string(&event_payload).unwrap_or_default();
    conn.xadd::<_, _, _, _, redis::Value>(&stream_key, "*", &[("data", stream_payload)])
        .await
        .map_err(|e| {
            error!(tenant_id = %tenant_id, po_id = %po_id, error = %e, "Failed to publish PO stream event");
            AppError::Internal
        })?;

    info!(
        "PO {} generated for supplier {:?} (urgency: {}, items: {}, total: {} cents)",
        po_id, req.supplier_id, urgency, line_items_count, total_cost
    );

    Ok(HttpResponse::Created().json(GeneratePosResponse {
        generated: 1,
        skipped: 0,
        po_ids: vec![po_id],
        po_id: Some(po_id),
        status: Some(po_status.to_string()),
        line_items: Some(line_items_count as i64),
        total_estimated_cost_cents: Some(total_cost),
        supplier_id: req.supplier_id,
        urgency: Some(urgency),
        created_at: Some(now),
    }))
}
