use actix_web::{delete, get, post, put, web, HttpResponse};
use chrono::{Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::redis_pub::RedisPublisher;
use platform::middleware::RequirePermission;
use platform::tenant::TenantContext;

use crate::models::{
    AddCartItemRequest, Cart, CartItem, CreateCartRequest, CreateOrderRequest, Order, OrderEvent,
    OrderStatus, UpdateOrderStatus,
};

#[utoipa::path(
    post,
    path = "/api/v1/orders",
    request_body = CreateOrderRequest,
    responses(
        (status = 201, description = "Order created successfully", body = Order),
        (status = 500, description = "Internal server error")
    ),
    security(
        ("BearerAuth" = []),
        ("ApiKeyAuth" = [])
    )
)]
#[post("/orders")]
pub async fn create_order(
    tenant: web::ReqData<TenantContext>,
    pool: web::Data<PgPool>,
    redis_pub: web::Data<RedisPublisher>,
    req: web::Json<CreateOrderRequest>,
) -> HttpResponse {
    let order_id = Uuid::new_v4();
    let mut status = req.status.clone().unwrap_or(OrderStatus::Pending);

    // Fraud Evaluation
    let fraud_payload = serde_json::json!({
        "user_id": req.user_id,
        "supplier_id": req.supplier_id,
        "product_id": req.product_id,
        "qty": req.qty,
        "items": req.items,
        "tenant_id": tenant.tenant_id
    });

    let client = reqwest::Client::new();
    let fraud_res = client
        .post("http://localhost:8080/api/v1/ai/fraud/evaluate")
        .json(&fraud_payload)
        .send()
        .await;

    if let Ok(res) = fraud_res {
        if res.status().is_success() {
            if let Ok(json) = res.json::<serde_json::Value>().await {
                let risk_level = json
                    .get("risk_level")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let is_high_risk = json
                    .get("is_high_risk")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let high_risk = json
                    .get("high_risk")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);

                if risk_level == "high" || is_high_risk || high_risk {
                    status = OrderStatus::RequiresManualReview;
                } else {
                    status = OrderStatus::PendingInventory;
                }
            }
        }
    }

    let order_timestamp = Utc::now();
    let expires_at = Utc::now() + Duration::seconds(2 * 24 * 60 * 60);

    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(json!({"error": "Failed to start transaction"}))
        }
    };

    if let Err(_) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to apply RLS"}));
    }

    let result = sqlx::query_as::<_, Order>(
        r#"
            INSERT INTO orders (id, user_id, supplier_id, product_id, items, qty, status, expires_at, order_timestamp, version, tenant_id)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 1, $10)
            RETURNING *
        "#
    )
    .bind(&order_id)
    .bind(req.user_id)
    .bind(req.supplier_id)
    .bind(req.product_id)
    .bind(&req.items)
    .bind(req.qty)
    .bind(status.clone())
    .bind(expires_at)
    .bind(order_timestamp)
    .bind(tenant.tenant_id)
    .fetch_one(&mut *tx)
    .await;


    match result {
        Ok(order) => {
            let event = OrderEvent {
                tenant_id: Some(order.tenant_id),
                event_type: "order.created".to_string(),
                product_id: order.product_id,
                supplier_id: order.supplier_id,

                // Product-related fields (None since this event is order-based, their implementation is in product catalog)
                // name: None,
                // description: None,
                // price: None,
                // category: None,
                // low_stock_threshold: None,
                // unit: None,
                // quantity_change: None,
                // available: None,

                // Order-related fields
                order_id: Some(order.id),
                quantity: order.qty,
                reservation_id: None,
                user_id: Some(order.user_id),
                expires_at: order.expires_at,

                // Add order_timestamp for event ordering
                timestamp: order.order_timestamp,
                ..Default::default()
            };

            // Start the distributed saga
            if let Err(e) = crate::redis_sub::start_saga(&mut tx, order.id).await {
                eprintln!("Failed to start saga for order {}: {}", order.id, e);
            }

            redis_pub.publish_async("order.created", event.clone());

            if status == OrderStatus::PendingInventory {
                let reserve_event = OrderEvent {
                    event_type: "inventory.reserve_command".to_string(),
                    ..event.clone()
                };
                let reserve_event_val = serde_json::to_value(&reserve_event).unwrap();
                let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.reserve_command", reserve_event_val).await;
            }

            let _ = tx.commit().await;
            HttpResponse::Created().json(serde_json::json!({
                "message": "Order successfully created",
                "id": order,
            }))
        }
        Err(err) => {
            eprintln!("Error creating order: {}", err);
            HttpResponse::InternalServerError().json(json!({"error": "Failed to create order"}))
        }
    }
}

#[utoipa::path(
    get,
    path = "/api/v1/orders/{id}",
    params(
        ("id" = Uuid, Path, description = "Order UUID")
    ),
    responses(
        (status = 200, description = "Order details", body = Order),
        (status = 404, description = "Order not found")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
#[get("/orders/{id}")]
pub async fn get_order(
    tenant: web::ReqData<TenantContext>,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> HttpResponse {
    let order_id = path.into_inner();

    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(json!({"error": "Failed to start transaction"}))
        }
    };

    if let Err(_) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to apply RLS"}));
    }

    let result = sqlx::query_as::<_, Order>(
        r#"
            SELECT *
            FROM orders
            WHERE id = $1
        "#,
    )
    .bind(order_id)
    .fetch_one(&mut *tx)
    .await;

    let _ = tx.commit().await;

    match result {
        Ok(order) => HttpResponse::Ok().json(order),
        Err(_) => HttpResponse::NotFound().json(json!({"error": "Order not found"})),
    }
}

#[utoipa::path(
    put,
    path = "/api/v1/orders/{id}/status",
    params(
        ("id" = Uuid, Path, description = "Order UUID")
    ),
    request_body = UpdateOrderStatus,
    responses(
        (status = 200, description = "Order status updated", body = Order),
        (status = 404, description = "Order not found or version mismatch"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
#[put("/orders/{id}/status")]
pub async fn update_status(
    tenant: web::ReqData<TenantContext>,
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    redis_pub: web::Data<RedisPublisher>,
    req: web::Json<UpdateOrderStatus>,
) -> HttpResponse {
    let order_id = path.into_inner();
    let new_status = req.new_status.clone().unwrap_or(OrderStatus::Pending);
    let user_id = req.user_id;
    let order_timestamp = req.order_timestamp.unwrap_or(Utc::now());
    let expires_at = req
        .expires_at
        .unwrap_or(Utc::now() + Duration::seconds(2 * 24 * 60 * 60));
    let product_id = req.product_id.unwrap_or(Uuid::new_v4());

    // Update status and return the final updated status
    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(json!({"error": "Failed to start transaction"}))
        }
    };

    if let Err(_) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to apply RLS"}));
    }

    let result = sqlx::query_as::<_, Order>(
        r#"
            UPDATE orders
            SET
                status = COALESCE($1, status),
                order_timestamp = COALESCE($2, order_timestamp),
                expires_at = COALESCE($3, expires_at),
                updated_at = NOW(),
                version = version + 1
            WHERE id = $4 AND product_id = $5 AND user_id = $6
            AND ($7 IS NULL OR version = $7)
            AND (
                ($1 = 'pending') OR
                ($1 = 'confirmed' AND status = 'pending') OR
                ($1 = 'failed' AND status = 'pending') OR
                ($1 = 'cancelled' AND status != 'cancelled' AND status != 'delivered') OR
                ($1 = 'shipped' AND (status = 'confirmed' OR status = 'processing')) OR
                ($1 = 'delivered' AND status = 'shipped') OR
                ($1 = 'refunded' AND status != 'refunded') OR
                ($1 = 'processing' AND status = 'confirmed')
            )
            RETURNING *
        "#,
    )
    .bind(new_status)
    .bind(order_timestamp)
    .bind(expires_at)
    .bind(order_id)
    .bind(product_id)
    .bind(user_id)
    .bind(req.expected_version)
    .fetch_one(&mut *tx)
    .await;

    match result {
        Ok(order) => {
            // Log audit entry
            let audit_id = Uuid::new_v4();
            let new_status_str = serde_json::to_string(&order.status)
                .unwrap()
                .replace("\"", "");
            let _ = sqlx::query(
                "INSERT INTO order_audit_logs (id, tenant_id, order_id, previous_status, new_status, changed_at) VALUES ($1, $2, $3, $4, $5, NOW())"
            )
            .bind(audit_id)
            .bind(tenant.tenant_id)
            .bind(order.id)
            .bind::<Option<String>>(None)
            .bind(&new_status_str)
            .execute(&mut *tx)
            .await;


            match order.status {
                OrderStatus::Failed => {
                    let fail_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.failed".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        quantity: order.qty,
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    redis_pub.publish_async("order.failed", fail_event.clone());

                    let release_cmd = OrderEvent {
                        event_type: "inventory.release_command".to_string(),
                        ..fail_event.clone()
                    };
                    let release_cmd_val = serde_json::to_value(&release_cmd).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.release_command", release_cmd_val).await;

                    let refund_cmd = OrderEvent {
                        event_type: "payment.refund_command".to_string(),
                        ..fail_event.clone()
                    };
                    let refund_cmd_val = serde_json::to_value(&refund_cmd).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "payment.refund_command", refund_cmd_val).await;

                    println!("Order {} failed", order.id);
                }

                OrderStatus::Confirmed => {
                    let conf_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.confirmed".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        quantity: order.qty,
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    redis_pub.publish_async("order.confirmed", conf_event.clone());

                    let ship_cmd = OrderEvent {
                        event_type: "logistics.shipment_preparation_command".to_string(),
                        ..conf_event.clone()
                    };
                    let ship_cmd_val = serde_json::to_value(&ship_cmd).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "logistics.shipment_preparation_command", ship_cmd_val).await;

                    println!("Order {} confirmed", order.id);
                }

                OrderStatus::Cancelled => {
                    let cancel_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.cancelled".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        quantity: order.qty,
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    redis_pub.publish_async("order.cancelled", cancel_event.clone());

                    let release_cmd = OrderEvent {
                        event_type: "inventory.release_command".to_string(),
                        ..cancel_event.clone()
                    };
                    let release_cmd_val = serde_json::to_value(&release_cmd).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "inventory.release_command", release_cmd_val).await;

                    let refund_cmd = OrderEvent {
                        event_type: "payment.refund_command".to_string(),
                        ..cancel_event.clone()
                    };
                    let refund_cmd_val = serde_json::to_value(&refund_cmd).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "payment.refund_command", refund_cmd_val).await;

                    println!("Order {} cancelled", order.id);
                }

                OrderStatus::Delivered => {
                    let _ = sqlx::query("UPDATE orders SET deleted_at = NOW() WHERE id = $1")
                        .bind(order.id)
                        .execute(pool.get_ref())
                        .await;

                    let review_cmd = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.review_requested".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    redis_pub.publish_async("order.review_requested", review_cmd.clone());

                    let del_event = OrderEvent {
                        event_type: "order.delivered".to_string(),
                        ..review_cmd.clone()
                    };
                    let del_event_val = serde_json::to_value(&del_event).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "order.delivered", del_event_val).await;
                    println!("Order {} delivered (Soft deleted)", order.id);
                }

                OrderStatus::Pending => {
                    let pending_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.pending".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    let pending_event_val = serde_json::to_value(&pending_event).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "order.pending", pending_event_val).await;
                    println!("Order {} set to Pending", order.id);
                }

                OrderStatus::Shipped => {
                    let shipped_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.shipped".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        quantity: order.qty,
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    let shipped_event_val = serde_json::to_value(&shipped_event).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "order.shipped", shipped_event_val).await;
                    println!("Order {} shipped", order.id);
                }

                OrderStatus::Refunded => {
                    let refunded_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.refunded".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        quantity: order.qty,
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    let refunded_event_val = serde_json::to_value(&refunded_event).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "order.refunded", refunded_event_val).await;
                    println!("Order {} refunded", order.id);
                }

                OrderStatus::Processing => {
                    let proc_event = OrderEvent {
                        tenant_id: Some(order.tenant_id),
                        event_type: "order.processing".to_string(),
                        product_id: order.product_id,
                        supplier_id: order.supplier_id,
                        order_id: Some(order.id),
                        user_id: Some(order.user_id),
                        timestamp: Utc::now(),
                        ..Default::default()
                    };
                    let proc_event_val = serde_json::to_value(&proc_event).unwrap();
                    let _ = platform::streams::insert_outbox_event(&mut tx, "order.processing", proc_event_val).await;
                    println!("Order {} is processing", order.id);
                }

                _ => {
                    println!("Order {} updated to {:?}", order.id, order.status);
                }
            }

            // Response
            let _ = tx.commit().await;
            HttpResponse::Ok().json(serde_json::json!({
                "message": "Order status updated",
                "status": order
            }))
        }
        Err(sqlx::Error::RowNotFound) => {
            return HttpResponse::NotFound().json(serde_json::json!({"error": "Order not found"}));
        }
        Err(e) => {
            return HttpResponse::InternalServerError()
                .json(serde_json::json!({"error": format!("DB Error: {}", e)}));
        }
    }
}

#[utoipa::path(
    delete,
    path = "/api/v1/orders/{id}/{user_id}",
    params(
        ("id" = Uuid, Path, description = "Order UUID"),
        ("user_id" = Uuid, Path, description = "User UUID")
    ),
    responses(
        (status = 200, description = "Order deleted successfully"),
        (status = 400, description = "Order cannot be deleted"),
        (status = 404, description = "Order not found")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
#[delete("/orders/{id}/{user_id}")]
pub async fn delete_order(
    tenant: web::ReqData<TenantContext>,
    redis_pub: web::Data<RedisPublisher>,
    pool: web::Data<PgPool>,
    path: web::Path<(Uuid, Uuid)>,
) -> HttpResponse {
    let (order_id, user_id) = path.into_inner();

    let mut tx = match pool.begin().await {
        Ok(t) => t,
        Err(_) => {
            return HttpResponse::InternalServerError()
                .json(json!({"error": "Failed to start transaction"}))
        }
    };

    if let Err(_) = tenant.apply_rls(&mut *tx).await {
        return HttpResponse::InternalServerError().json(json!({"error": "Failed to apply RLS"}));
    }

    // Advanced Business Logic: verify status before deletion
    let order_result = sqlx::query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(order_id)
    .bind(user_id)
    .fetch_optional(&mut *tx)
    .await;

    let order = match order_result {
        Ok(Some(o)) => o,
        Ok(None) => return HttpResponse::NotFound().body("Order not found"),
        Err(e) => {
            eprintln!("DB error fetching order for delete: {:?}", e);
            return HttpResponse::InternalServerError().body("DB error");
        }
    };

    let can_delete = match order.status {
        OrderStatus::Cancelled => true,
        OrderStatus::Pending => {
            let now = Utc::now();
            let duration = now.signed_duration_since(order.order_timestamp);
            duration.num_days() > 30 // e.g. automatically delete if pending for > 30 days
        }
        _ => false,
    };

    if !can_delete {
        return HttpResponse::BadRequest().body("Order cannot be deleted. Only cancelled orders or stale pending orders can be deleted.");
    }

    // Soft delete logic
    let result = sqlx::query("UPDATE orders SET deleted_at = NOW() WHERE id = $1 AND user_id = $2")
        .bind(order_id)
        .bind(user_id)
        .execute(&mut *tx)
        .await;


    match result {
        Ok(row) if row.rows_affected() > 0 => {
            let event = OrderEvent {
                tenant_id: Some(order.tenant_id),
                event_type: "order.deleted".to_string(),
                product_id: order.product_id,
                supplier_id: order.supplier_id,
                order_id: Some(order.id),
                user_id: Some(order.user_id),
                timestamp: Utc::now(),
                ..Default::default()
            };
            let event_val = serde_json::to_value(&event).unwrap();
            let _ = platform::streams::insert_outbox_event(&mut tx, "order.deleted", event_val).await;
            HttpResponse::Ok().body("Order deleted successfully")
        }
        Ok(_) => HttpResponse::NotFound().body("Not found"),
        Err(e) => {
            eprintln!("DB error deleting order: {:?}", e);
            HttpResponse::InternalServerError().body("DB error")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::{test, App};
    use sqlx::PgPool;

    #[sqlx::test]
    #[ignore]
    async fn test_create_and_update_order_optimistic_concurrency(pool: PgPool) {
        let redis_pub = web::Data::new(RedisPublisher::new_noop());
        let pool_data = web::Data::new(pool);

        let mut app = test::init_service(
            App::new()
                .app_data(pool_data.clone())
                .app_data(redis_pub.clone())
                .service(create_order)
                .service(update_status),
        )
        .await;

        let user_id = Uuid::new_v4();
        let supplier_id = Uuid::new_v4();
        let product_id = Uuid::new_v4();

        // 1. Create order
        let create_req = CreateOrderRequest {
            user_id,
            supplier_id,
            product_id,
            qty: 5,
            status: Some(OrderStatus::Pending),
            items: json!([{"name": "test item"}]),
        };

        let req = test::TestRequest::post()
            .uri("/orders")
            .set_json(&create_req)
            .to_request();
        let resp = test::call_service(&mut app, req).await;
        assert_eq!(resp.status(), actix_web::http::StatusCode::CREATED);

        let body: serde_json::Value = test::read_body_json(resp).await;
        let order_id = Uuid::parse_str(body["id"]["id"].as_str().unwrap()).unwrap();
        let initial_version = body["id"]["version"].as_i64().unwrap() as i32;
        assert_eq!(initial_version, 1);

        // 2. Update order (matching version) - State transition Pending -> Confirmed
        let update_req_success = UpdateOrderStatus {
            id: order_id,
            product_id: Some(product_id),
            user_id: Some(user_id),
            new_status: Some(OrderStatus::Confirmed),
            expires_at: None,
            order_timestamp: None,
            expected_version: Some(initial_version),
        };

        let req2 = test::TestRequest::put()
            .uri(&format!("/orders/{}/status", order_id))
            .set_json(&update_req_success)
            .to_request();
        let resp2 = test::call_service(&mut app, req2).await;
        assert_eq!(resp2.status(), actix_web::http::StatusCode::OK);

        let body2: serde_json::Value = test::read_body_json(resp2).await;
        let new_version = body2["status"]["version"].as_i64().unwrap() as i32;
        assert_eq!(new_version, 2);

        // 3. Update order (mismatched version - Optimistic Concurrency Failure)
        let update_req_fail = UpdateOrderStatus {
            id: order_id,
            product_id: Some(product_id),
            user_id: Some(user_id),
            new_status: Some(OrderStatus::Shipped),
            expires_at: None,
            order_timestamp: None,
            expected_version: Some(1), // old version!
        };

        let req3 = test::TestRequest::put()
            .uri(&format!("/orders/{}/status", order_id))
            .set_json(&update_req_fail)
            .to_request();
        let resp3 = test::call_service(&mut app, req3).await;
        assert_eq!(resp3.status(), actix_web::http::StatusCode::NOT_FOUND); // Not found because of WHERE version = $7 mismatch
    }

    #[sqlx::test]
    #[ignore]
    async fn test_invalid_state_transition(pool: PgPool) {
        let redis_pub = web::Data::new(RedisPublisher::new_noop());
        let pool_data = web::Data::new(pool);

        let mut app = test::init_service(
            App::new()
                .app_data(pool_data.clone())
                .app_data(redis_pub.clone())
                .service(create_order)
                .service(update_status),
        )
        .await;

        let user_id = Uuid::new_v4();
        let supplier_id = Uuid::new_v4();
        let product_id = Uuid::new_v4();

        // 1. Create order (Pending)
        let create_req = CreateOrderRequest {
            user_id,
            supplier_id,
            product_id,
            qty: 1,
            status: Some(OrderStatus::Pending),
            items: json!([]),
        };

        let req = test::TestRequest::post()
            .uri("/orders")
            .set_json(&create_req)
            .to_request();
        let resp = test::call_service(&mut app, req).await;
        let body: serde_json::Value = test::read_body_json(resp).await;
        let order_id = Uuid::parse_str(body["id"]["id"].as_str().unwrap()).unwrap();

        // 2. Try invalid transition (Pending -> Delivered)
        let invalid_update = UpdateOrderStatus {
            id: order_id,
            product_id: Some(product_id),
            user_id: Some(user_id),
            new_status: Some(OrderStatus::Delivered),
            expires_at: None,
            order_timestamp: None,
            expected_version: None, // Ignore version for this test
        };

        let req2 = test::TestRequest::put()
            .uri(&format!("/orders/{}/status", order_id))
            .set_json(&invalid_update)
            .to_request();
        let resp2 = test::call_service(&mut app, req2).await;

        // Should return 404 because the state transition condition in the WHERE clause fails
        assert_eq!(resp2.status(), actix_web::http::StatusCode::NOT_FOUND);
    }
}

#[allow(dead_code)]
pub fn configure(cfg: &mut actix_web::web::ServiceConfig) {
    // ── Orders (write-scoped) ──────────────────────────────────────────────────
    cfg.service(
        web::scope("")
            .wrap(RequirePermission::new("orders:write"))
            .service(create_order)
            .service(update_status)
            .service(delete_order)
            .service(create_cart)
            .service(add_cart_item)
    );

    // ── Orders (read-scoped) ───────────────────────────────────────────────────
    cfg.service(
        web::scope("")
            .wrap(RequirePermission::new("orders:read"))
            .service(get_order)
    );
}


#[utoipa::path(
    post,
    path = "/api/v1/carts",
    request_body = CreateCartRequest,
    responses(
        (status = 201, description = "Cart created successfully", body = Cart)
    )
)]
#[post("/carts")]
pub async fn create_cart(
    tenant: web::ReqData<TenantContext>,
    pool: web::Data<PgPool>,
    req: web::Json<CreateCartRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    let tenant_id = tenant.tenant_id;
    let currency = req.currency.clone().unwrap_or_else(|| "USD".to_string());

    let cart = sqlx::query_as::<_, crate::models::Cart>(
        r#"
        INSERT INTO carts (tenant_id, customer_id, currency, status, total_amount, item_count, updated_at)
        VALUES ($1, $2, $3, 'active', 0.0, 0, NOW())
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(req.customer_id)
    .bind(currency)
    .fetch_one(pool.get_ref())
    .await
    .map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    Ok(HttpResponse::Created().json(cart))
}

#[utoipa::path(
    post,
    path = "/api/v1/carts/{cart_id}/items",
    request_body = AddCartItemRequest,
    responses(
        (status = 201, description = "Item added to cart", body = CartItem)
    )
)]
#[post("/carts/{cart_id}/items")]
pub async fn add_cart_item(
    tenant: web::ReqData<TenantContext>,
    pool: web::Data<PgPool>,
    cart_id: web::Path<Uuid>,
    req: web::Json<AddCartItemRequest>,
) -> Result<HttpResponse, actix_web::Error> {
    let tenant_id = tenant.tenant_id;
    let unit_price = req.unit_price;
    let cart_id_inner = cart_id.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    // In a real app we'd verify the cart belongs to the tenant here
    let item = sqlx::query_as::<_, crate::models::CartItem>(
        r#"
        INSERT INTO cart_items (cart_id, product_id, quantity, unit_price)
        VALUES ($1, $2, $3, $4)
        RETURNING *
        "#,
    )
    .bind(cart_id_inner)
    .bind(req.product_id)
    .bind(req.quantity)
    .bind(unit_price)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    let added_amount = unit_price * (req.quantity as f64);
    sqlx::query(
        r#"
        UPDATE carts 
        SET total_amount = total_amount + $1, 
            item_count = item_count + $2, 
            updated_at = NOW() 
        WHERE id = $3
        "#,
    )
    .bind(added_amount)
    .bind(req.quantity)
    .bind(cart_id_inner)
    .execute(&mut *tx)
    .await
    .map_err(|e| actix_web::error::ErrorInternalServerError(e))?;

    tx.commit()
        .await
        .map_err(actix_web::error::ErrorInternalServerError)?;

    Ok(HttpResponse::Created().json(item))
}
