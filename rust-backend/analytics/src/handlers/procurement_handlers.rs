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
    let urgency = req.urgency.to_lowercase();
    if !["low", "normal", "high", "critical"].contains(&urgency.as_str()) {
        return Err(AppError::BadRequest(
            "urgency must be one of: low, normal, high, critical".to_string(),
        ));
    }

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
        JOIN products p ON p.id = i.product_id
        WHERE i.tenant_id = $1
          AND p.supplier_id = $2
          AND i.quantity_on_hand <= i.reorder_point
        ORDER BY (i.quantity_on_hand - i.reorder_point) ASC
        "#,
    )
    .bind(tenant_id)
    .bind(req.supplier_id)
    .fetch_all(db.get_ref())
    .await
    .map_err(|e| AppError::Database(e))?;

    if low_stock.is_empty() {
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
    .execute(db.get_ref())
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

    let mut conn = redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            error!("Redis connection failed for PO generation: {}", e);
            AppError::Internal
        })?;

    let stream_payload = serde_json::to_string(&event_payload).unwrap_or_default();
    let _: redis::RedisResult<redis::Value> = conn
        .xadd("procurement.po.needed", "*", &[("data", stream_payload)])
        .await;

    // For high/critical urgency, immediately update DB status to 'transmitting'
    let po_status = if urgency == "high" || urgency == "critical" {
        sqlx::query(
            "UPDATE ai_generated_pos SET status = 'transmitting', updated_at = NOW() WHERE id = $1",
        )
        .bind(po_id)
        .execute(db.get_ref())
        .await
        .map_err(|e| AppError::Database(e))?;
        "transmitting"
    } else {
        "queued"
    };

    info!(
        "PO {} generated for supplier {} (urgency: {}, items: {}, total: {} cents)",
        po_id, req.supplier_id, urgency, line_items_count, total_cost
    );

    Ok(HttpResponse::Created().json(GeneratePosResponse {
        po_id,
        status: po_status.to_string(),
        line_items: line_items_count,
        total_estimated_cost_cents: total_cost,
        supplier_id: req.supplier_id,
        urgency,
        created_at: now,
    }))
}
