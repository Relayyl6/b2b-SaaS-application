import os, re
path = 'analytics/src/generated_routes.rs'
c = open(path, encoding='utf-8').read()

new_fn = '''pub async fn orders_get_history(
    req: web::Json<OrdersGetHistoryRequest>,
    db: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> impl Responder {
    let tenant_id = match tenant_ctx {
        Some(ctx) => ctx.tenant_id,
        None => return HttpResponse::Unauthorized().finish(),
    };

    let order_uuid = match uuid::Uuid::parse_str(&req.order_id) {
        Ok(id) => id,
        Err(_) => return HttpResponse::BadRequest().body("Invalid order_id format"),
    };

    let result = sqlx::query(
        r#"
        SELECT event_type, created_at, metadata 
        FROM tracking_events 
        WHERE tenant_id = $1 AND entity_id = $2 
        ORDER BY created_at DESC
        "#
    )
    .bind(tenant_id)
    .bind(order_uuid)
    .fetch_all(db.get_ref())
    .await;

    match result {
        Ok(rows) => {
            use sqlx::Row;
            let mut history = vec![];
            for row in rows {
                history.push(serde_json::json!({
                    "event": row.get::<String, _>("event_type"),
                    "timestamp": row.get::<chrono::DateTime<chrono::Utc>, _>("created_at").to_rfc3339(),
                    "metadata": row.get::<Option<serde_json::Value>, _>("metadata")
                }));
            }
            let res = serde_json::json!({
                "order_id": req.order_id,
                "history": history
            });
            HttpResponse::Ok().json(res)
        }
        Err(e) => {
            tracing::error!("DB error fetching order history: {:?}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}'''

c = re.sub(r'pub async fn orders_get_history.*?\n\}', new_fn, c, flags=re.DOTALL)
open(path, 'w', encoding='utf-8').write(c)
print('Updated orders_get_history in generated_routes.rs')
