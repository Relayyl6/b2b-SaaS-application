use sqlx::{Transaction, Postgres};
use actix_web::{web, HttpResponse, Responder};
use chrono::Utc;
use platform::{streams::StreamPublisher, tenant::TenantContext, db_router::DynamicPoolRouter};
use uuid::Uuid;

use crate::db::PaymentRepo;
use crate::errors::PaymentsError;
use crate::models::{
    CreatePaymentIntentRequest, PaymentEvent, PaymentIntent, PaymentStatus, PaymentWebhook,
};
use crate::stripe::StripeClient;

#[utoipa::path(
    post,
    path = "/payments/intents",
    request_body = CreatePaymentIntentRequest,
    responses(
        (status = 201, description = "Payment intent created", body = PaymentIntent),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn create_payment_intent(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    __publisher: web::Data<StreamPublisher>,
    mut req: web::Json<CreatePaymentIntentRequest>,
) -> Result<HttpResponse, PaymentsError> {
    let stripe_client = StripeClient::new();
    if !stripe_client.is_configured() {
        return Err(PaymentsError::InternalError);
    }
    let amount_cents = req.amount;
    let currency = req.currency.clone().unwrap_or_else(|| "usd".to_string());

    req.provider = Some("stripe".to_string());

let pool = db_router.get_pool(&tenant).await.map_err(|_e| PaymentsError::InternalError)?;
    let mut tx = pool.begin().await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;
    tenant.apply_rls(&mut *tx).await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;

    let intent = match PaymentRepo::create_intent(&mut *tx, &tenant.tenant_id, &req).await {
        Ok(i) => i,
        Err(_) => return Err(PaymentsError::InternalError),
    };

    // 2. Call Stripe
    let stripe_res = match stripe_client.create_payment_intent(amount_cents, &currency, req.metadata.clone(), &req.idempotency_key).await {
        Ok(res) => res,
        Err(_) => return Err(PaymentsError::InternalError),
    };

    // 3. Update local DB with Stripe ID
    let mut meta = req.metadata.clone().unwrap_or_else(|| serde_json::json!({}));
    if let Some(obj) = meta.as_object_mut() {
        obj.insert("client_secret".to_string(), serde_json::Value::String(stripe_res.client_secret));
        obj.insert("stripe_id".to_string(), serde_json::Value::String(stripe_res.id.clone()));
    }

    match PaymentRepo::update_provider_reference(&mut *tx, intent.id, &stripe_res.id, &meta).await {
        Ok(updated_intent) => {
            insert_payment_event(&mut tx, tenant.tenant_id, "payment.initiated", &updated_intent).await;
            let _ = tx.commit().await;
            Ok(HttpResponse::Created().json(updated_intent))
        }
        Err(_) => Err(PaymentsError::InternalError),
    }
}

#[utoipa::path(
    get,
    path = "/payments/intents/{id}",
    params(
        ("id" = Uuid, Path, description = "Payment intent id")
    ),
    responses(
        (status = 200, description = "Payment intent found", body = PaymentIntent),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn get_payment_intent(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    path: web::Path<Uuid>,
) -> impl Responder {
    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match PaymentRepo::get(&mut *tx, path.into_inner()).await {
        Ok(intent) => { tx.commit().await.unwrap(); HttpResponse::Ok().json(intent) },
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("payment intent not found"),
        Err(e) => HttpResponse::InternalServerError().body(format!("db error: {e}")),
    }
}

#[utoipa::path(
    post,
    path = "/payments/intents/{id}/succeed",
    params(
        ("id" = Uuid, Path, description = "Payment intent id")
    ),
    responses(
        (status = 200, description = "Payment intent updated", body = PaymentIntent),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn mark_payment_succeeded(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    _publisher: web::Data<StreamPublisher>,
    path: web::Path<Uuid>,
) -> impl Responder {
    update_status(tenant, db_router, _publisher, path.into_inner(), PaymentStatus::Succeeded).await
}

#[utoipa::path(
    post,
    path = "/payments/intents/{id}/fail",
    params(
        ("id" = Uuid, Path, description = "Payment intent id")
    ),
    responses(
        (status = 200, description = "Payment intent updated", body = PaymentIntent),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn mark_payment_failed(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    _publisher: web::Data<StreamPublisher>,
    path: web::Path<Uuid>,
) -> impl Responder {
    update_status(tenant, db_router, _publisher, path.into_inner(), PaymentStatus::Failed).await
}

#[utoipa::path(
    post,
    path = "/payments/webhooks",
    request_body = PaymentWebhook,
    responses(
        (status = 200, description = "Webhook processed", body = PaymentIntent),
        (status = 400, description = "Invalid payload or signature"),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn payment_webhook(
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    _publisher: web::Data<StreamPublisher>,
    req: actix_web::HttpRequest,
    body: web::Bytes,
) -> impl Responder {
    let stripe_client = StripeClient::new();
    let signature = req.headers().get("Stripe-Signature").and_then(|v| v.to_str().ok()).unwrap_or("");
    let payload_str = String::from_utf8_lossy(&body);

    let pool = db_router.shared_pool();
    sqlx::query("INSERT INTO payment_webhook_log (raw_payload) VALUES ($1)")
        .bind(body.to_vec() as Vec<u8>)
        .execute(pool)
        .await
        .ok(); // best-effort log, don't fail the request

    if let Err(e) = stripe_client.verify_webhook_signature(&payload_str, signature) {
        return HttpResponse::BadRequest().body(format!("Invalid signature: {e}"));
    }

    let Ok(webhook) = serde_json::from_str::<PaymentWebhook>(&payload_str) else {
        return HttpResponse::BadRequest().body("Invalid webhook payload");
    };

    let pool = db_router.shared_pool();

    let mut tx = pool.begin().await.unwrap();
    match PaymentRepo::apply_webhook(&mut *tx, &webhook).await {
        Ok(intent) => {
            let event_type = event_type_for_status(&intent.status);
            insert_payment_event(&mut tx, intent.tenant_id, event_type, &intent).await;
            let _ = tx.commit().await;
            HttpResponse::Ok().json(intent)
        }
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("payment intent not found"),
        Err(e) => HttpResponse::InternalServerError().body(format!("db error: {e}")),
    }
}

async fn update_status(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    _publisher: web::Data<StreamPublisher>,
    id: Uuid,
    status: PaymentStatus,
) -> HttpResponse {
    let pool = db_router.get_pool(&tenant).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    tenant.apply_rls(&mut *tx).await.unwrap();

    match PaymentRepo::update_status(&mut *tx, id, status).await {
        Ok(intent) => {
            let event_type = event_type_for_status(&intent.status);
            insert_payment_event(&mut tx, tenant.tenant_id, event_type, &intent).await;
            tx.commit().await.unwrap();
            HttpResponse::Ok().json(intent)
        }
        Err(sqlx::Error::RowNotFound) => HttpResponse::NotFound().body("payment intent not found"),
        Err(e) => HttpResponse::InternalServerError().body(format!("db error: {e}")),
    }
}

fn event_type_for_status(status: &PaymentStatus) -> &'static str {
    match status {
        PaymentStatus::Succeeded => "payment.success",
        PaymentStatus::Failed => "payment.failed",
        PaymentStatus::Cancelled => "payment.cancelled",
        PaymentStatus::Refunded => "payment.refunded",
        PaymentStatus::Processing => "payment.processing",
        PaymentStatus::RequiresPaymentMethod => "payment.initiated",
    }
}

async fn insert_payment_event(tx: &mut Transaction<'_, Postgres>, tenant_id: Uuid, event_type: &str, intent: &PaymentIntent) {
    let outbox_val = serde_json::to_value(&PaymentEvent {
            tenant_id,
            event_type: event_type.to_string(),
            payment_id: intent.id,
            order_id: intent.order_id,
            user_id: intent.user_id,
            supplier_id: intent.supplier_id,
            product_id: intent.product_id,
            quantity: intent.quantity,
            amount: intent.amount,
            currency: intent.currency.clone(),
            provider: intent.provider.clone(),
            provider_reference: intent.provider_reference.clone(),
            timestamp: Utc::now(),
        }).unwrap();
    let _ = platform::streams::insert_outbox_event(&mut *tx, event_type, outbox_val).await;
}

#[utoipa::path(
    post,
    path = "/payments/intents/{id}/refund",
    params(
        ("id" = Uuid, Path, description = "Payment intent id")
    ),
    responses(
        (status = 200, description = "Payment refunded", body = PaymentIntent),
        (status = 400, description = "Bad Request"),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn refund_payment_endpoint(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    _publisher: web::Data<StreamPublisher>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, PaymentsError> {
    let stripe_client = StripeClient::new();
    let id = path.into_inner();
    let pool = db_router.get_pool(&tenant).await.map_err(|_e| PaymentsError::InternalError)?;
    let mut tx = pool.begin().await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;
    tenant.apply_rls(&mut *tx).await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;

    let intent = match PaymentRepo::get(&mut *tx, id).await {
        Ok(i) => i,
        Err(_) => return Err(PaymentsError::NotFound),
    };

    if let Some(stripe_id) = &intent.provider_reference {
        match stripe_client.refund_payment(stripe_id, None, Some(&id.to_string())).await {
            Ok(_) => { 
                tx.commit().await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;
            },
            Err(_) => return Err(PaymentsError::InternalError),
        }
        Ok(update_status(tenant, db_router, _publisher, id, PaymentStatus::Refunded).await)
    } else {
        Err(PaymentsError::BadRequest("No provider reference found".to_string()))
    }
}

#[utoipa::path(
    post,
    path = "/payments/intents/{id}/transfer",
    params(
        ("id" = Uuid, Path, description = "Payment intent id")
    ),
    responses(
        (status = 200, description = "Payment transferred"),
        (status = 404, description = "Payment intent not found"),
        (status = 500, description = "Internal server error")
    ),
    security(("BearerAuth" = []), ("ApiKeyAuth" = []))
)]
pub async fn transfer_payment_endpoint(
    tenant: actix_web::web::ReqData<TenantContext>,
    db_router: actix_web::web::Data<DynamicPoolRouter>,
    __publisher: web::Data<StreamPublisher>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse, PaymentsError> {
    let stripe_client = StripeClient::new();
    let id = path.into_inner();
    let pool = db_router.get_pool(&tenant).await.map_err(|_e| PaymentsError::InternalError)?;
    let mut tx = pool.begin().await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;
    tenant.apply_rls(&mut *tx).await.map_err(|_e: sqlx::Error| PaymentsError::InternalError)?;

    let intent = match PaymentRepo::get(&mut *tx, id).await {
        Ok(i) => i,
        Err(_) => return Err(PaymentsError::NotFound),
    };

    // Assume 5% fee
    let amount_cents = intent.amount;
    let platform_fee = (amount_cents as f64 * 0.05) as i64;
    let payout_amount = amount_cents - platform_fee;

    let supplier_service_url = std::env::var("SUPPLIER_SERVICE_URL").unwrap_or_else(|_| "http://supplier-management:8080".to_string());
    let reqwest_client = reqwest::Client::new();
    let supplier_resp = reqwest_client
        .get(&format!("{}/suppliers/{}", supplier_service_url, intent.supplier_id))
        .send()
        .await;
    
    let stripe_connect_id = match supplier_resp {
        Ok(resp) if resp.status().is_success() => {
            let json: serde_json::Value = resp.json().await.unwrap_or_default();
            json["stripe_connect_id"].as_str().unwrap_or("").to_string()
        }
        _ => {
            return Err(PaymentsError::InternalError);
        }
    };
    if stripe_connect_id.is_empty() {
        return Err(PaymentsError::BadRequest("Supplier has no configured Stripe account".to_string()));
    }

    match stripe_client.transfer_to_supplier(payout_amount, &intent.currency, &stripe_connect_id, Some(&id.to_string())).await {
        Ok(tr_id) => {
            let res = crate::ledger::record_transfer(
                &mut *tx,
                tenant.tenant_id,
                intent.id,
                "platform_revenue",
                &format!("supplier:{}", intent.supplier_id),
                platform_fee,
                &intent.currency,
                &format!("Transfer to supplier {} for payment {}", intent.supplier_id, intent.id),
            ).await;

            if let Err(_) = res {
                return Err(PaymentsError::InternalError);
            }

            if let Err(_) = tx.commit().await {
                return Err(PaymentsError::InternalError);
            }

            Ok(HttpResponse::Ok().json(serde_json::json!({
                "transfer_id": tr_id,
                "payout_amount_cents": payout_amount
            })))
        },
        Err(_) => Err(PaymentsError::InternalError),
    }
}

#[utoipa::path(
    post,
    path = "/webhooks/billing",
    request_body = serde_json::Value,
    responses((status = 200, description = "Webhook received"))
)]
pub async fn tenant_billing_webhook(
    _publisher: web::Data<StreamPublisher>,
    body: web::Json<serde_json::Value>,
) -> impl Responder {
    let payload = body.into_inner();
    // Simulate parsing a Stripe customer.subscription.updated webhook
    if let Some(tenant_id_str) = payload.get("tenant_id").and_then(|v| v.as_str()) {
        if let Some(new_tier_str) = payload.get("new_tier").and_then(|v| v.as_str()) {
            if let Ok(tenant_id) = uuid::Uuid::parse_str(tenant_id_str) {
                let event_payload = serde_json::json!({
                    "tenant_id": tenant_id,
                    "new_tier": new_tier_str
                });
                
                // Enterprise-grade delivery: Publish to RabbitMQ Instead of Redis Streams
                let rabbit_url = std::env::var("RABBITMQ_URL").unwrap_or_else(|_| "amqp://guest:guest@localhost:5672".to_string());
                if let Ok(rabbit) = platform::rabbitmq::RabbitMQPublisher::new(&rabbit_url, "billing-exchange", "tenant.subscription.updated").await {
                    let _ = rabbit.publish("tenant.subscription.updated", &event_payload).await;
                } else {
                    tracing::error!("Failed to connect to RabbitMQ for billing webhook!");
                }
                return actix_web::HttpResponse::Ok().json(serde_json::json!({ "status": "event_published" }));
            }
        }
    }
    actix_web::HttpResponse::BadRequest().body("Missing tenant_id or new_tier in mock payload")
}

#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Health check OK")
    )
)]


pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({"status":"ok","service":"payments"}))
}



