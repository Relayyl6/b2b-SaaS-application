<<<<<<< HEAD
use actix_web::{HttpRequest, 
=======
use actix_web::{
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    error::{ErrorBadRequest, ErrorConflict, ErrorInternalServerError, ErrorNotFound},
    web, HttpResponse, Responder,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use chrono::{DateTime, Utc};

use platform::metrics::inc_event;
<<<<<<< HEAD
use platform::tenant::TenantContext;
use actix_web::HttpMessage;
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use tracing::{error, info, warn};

use crate::db::SupplierRepo;
use crate::events::EventPublisher;
use crate::geo::GeospatialSearch;
use crate::webhooks::WebhookRegistry;

use crate::models::*;

// ============================================================================
// Constants
// ============================================================================

const MAX_DOCUMENT_URL_LENGTH: usize = 2048;
const MAX_WEBHOOK_URL_LENGTH: usize = 2048;
const MAX_STRIPE_ID_LENGTH: usize = 255;
const MAX_SEARCH_RADIUS_METERS: f64 = 100_000.0; // 100km
const DEFAULT_SEARCH_RADIUS_METERS: f64 = 10_000.0; // 10km
const DEFAULT_SEARCH_LIMIT: i64 = 100;
const MAX_SEARCH_LIMIT: i64 = 1000;

// ============================================================================
// Telemetry Helpers
// ============================================================================

fn record_success(operation: &'static str) {
    inc_event("supplier-management", "api", operation, "success");
}

fn record_failure(operation: &'static str) {
    inc_event("supplier-management", "api", operation, "failure");
}

fn record_error(operation: &'static str, error: &str) {
    error!(
        operation = operation,
        error = error,
        "Operation failed"
    );
    inc_event("supplier-management", "api", operation, "error");
}

// ============================================================================
// Validation Helpers
// ============================================================================

fn validate_non_empty(value: &str, field: &'static str) -> Result<String, actix_web::Error> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": field,
            "message": format!("{} cannot be empty", field)
        })));
    }
    Ok(trimmed.to_string())
}

fn validate_email(email: &str) -> Result<String, actix_web::Error> {
    let trimmed = validate_non_empty(email, "email")?;
    if !trimmed.contains('@') || !trimmed.contains('.') {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "email",
            "message": "Email must be a valid email address"
        })));
    }
    Ok(trimmed)
}

fn validate_url(
    value: &str,
    field: &'static str,
    max_length: usize,
) -> Result<String, actix_web::Error> {
    let trimmed = validate_non_empty(value, field)?;
    
    if trimmed.len() > max_length {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": field,
            "message": format!("{} exceeds maximum length", field)
        })));
    }

    let parsed = url::Url::parse(&trimmed).map_err(|_| {
        ErrorBadRequest(json!({
            "error": "validation_error",
            "field": field,
            "message": format!("{} must be a valid URL", field)
        }))
    })?;

    match parsed.scheme() {
        "http" | "https" => Ok(trimmed),
        _ => Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": field,
            "message": format!("{} must use HTTP or HTTPS", field)
        }))),
    }
}

fn validate_uuid_string(value: &str) -> Result<Uuid, actix_web::Error> {
    Uuid::parse_str(value).map_err(|_| {
        ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "id",
            "message": "ID must be a valid UUID"
        }))
    })
}

fn validate_payout_amount(amount: i64) -> Result<(), actix_web::Error> {
    if amount < 0 {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "minimum_threshold",
            "message": "Minimum threshold must be non-negative"
        })));
    }
    Ok(())
}

fn validate_search_radius(radius: f64) -> Result<(), actix_web::Error> {
    if radius <= 0.0 {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "radius_meters",
            "message": "Radius must be positive"
        })));
    }
    if radius > MAX_SEARCH_RADIUS_METERS {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "radius_meters",
            "message": format!("Radius cannot exceed {} meters", MAX_SEARCH_RADIUS_METERS)
        })));
    }
    Ok(())
}

fn validate_dispute_amount(amount: i64) -> Result<(), actix_web::Error> {
    if amount <= 0 {
        return Err(ErrorBadRequest(json!({
            "error": "validation_error",
            "field": "amount",
            "message": "Dispute amount must be positive"
        })));
    }
    Ok(())
}

async fn commit_transaction(
    tx: Transaction<'_, Postgres>,
) -> Result<(), actix_web::Error> {
    tx.commit()
<<<<<<< HEAD
        .await
        .map_err(|e| {
            record_error("commit_transaction", &e.to_string());
            ErrorInternalServerError(json!({
                "error": "database_error",
                "message": "Failed to commit transaction"
            }))
        })
}

fn internal_error(operation: &'static str, message: &str) -> actix_web::Error {
    record_failure(operation);
    record_error(operation, message);
    
    ErrorInternalServerError(json!({
        "error": "internal_server_error",
        "message": "Supplier operation could not be completed"
    }))
}

// ============================================================================
// Supplier Lifecycle Handlers
// ============================================================================

/// Create a new supplier with full validation
#[utoipa::path(post, path = "/create_supplier")]
pub async fn create_supplier(
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<CreateSupplierRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let name = validate_non_empty(&payload.name, "name")?;
    let email = validate_email(&payload.email)?;
    
    if let Some(ref phone) = payload.phone {
        validate_non_empty(phone, "phone")?;
    }
    
    if let Some(ref location) = payload.location {
        location.validate()?;
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("create_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    // Build the supplier data
    let mut supplier_data = json!({
        "name": name,
        "email": email,
    });

    if let Some(phone) = &payload.phone {
        supplier_data["phone"] = json!(phone);
    }
    if let Some(address) = &payload.address {
        supplier_data["address"] = address.clone();
    }
    if let Some(location) = &payload.location {
        supplier_data["location"] = json!({
            "latitude": location.latitude,
            "longitude": location.longitude,
        });
    }
    if let Some(metadata) = &payload.metadata {
        supplier_data["metadata"] = metadata.clone();
    }

    let supplier = match repo.create_raw(&mut tx, &supplier_data).await {
        Ok(supplier) => supplier,
        Err(e) => {
            record_failure("create_supplier");
            record_error("create_supplier", &e.to_string());
            return Err(internal_error("create_supplier", "Failed to create supplier"));
        }
    };

    commit_transaction(tx).await?;

    record_success("create_supplier");

    // Publish domain event
    let _ = event_publisher.publish(
        "supplier.created",
        json!({ "tenant_id": tenant_id, "supplier_id": supplier.id,
            "name": name,
            "email": email,
        }),
    ).await;

    Ok(HttpResponse::Created().json(supplier))
}

/// Retrieve a supplier by ID with caching headers
#[utoipa::path(get, path = "/get_supplier")]
pub async fn get_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("get_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    let supplier = match repo.get(&mut tx, supplier_id).await {
        Ok(supplier) => supplier,
        Err(_) => {
            return Err(ErrorNotFound(json!({
                "error": "supplier_not_found",
                "supplier_id": supplier_id
            })));
        }
    };

    let _ = tx.rollback().await;
    record_success("get_supplier");

    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "max-age=60"))
        .json(supplier))
}

/// Update an existing supplier with partial update support
#[utoipa::path(put, path = "/update_supplier")]
pub async fn update_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<UpdateSupplierRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("update_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    let _existing = match repo.get(&mut tx, supplier_id).await {
        Ok(supplier) => supplier,
        Err(_) => {
            return Err(ErrorNotFound(json!({
                "error": "supplier_not_found",
                "supplier_id": supplier_id
            })));
        }
    };

    let mut update_data = json!({});
    if let Some(name) = &payload.name { update_data["name"] = json!(validate_non_empty(name, "name")?); }
    if let Some(email) = &payload.email { update_data["email"] = json!(validate_email(email)?); }
    if let Some(phone) = &payload.phone { update_data["phone"] = json!(validate_non_empty(phone, "phone")?); }
    if let Some(address) = &payload.address { update_data["address"] = address.clone(); }
    if let Some(location) = &payload.location {
        location.validate()?;
        update_data["location"] = json!({ "latitude": location.latitude, "longitude": location.longitude });
    }
    if let Some(metadata) = &payload.metadata { update_data["metadata"] = metadata.clone(); }

    if update_data.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return Err(ErrorBadRequest(json!({ "error": "validation_error", "message": "No fields to update provided" })));
    }

    match repo.update(&mut tx, supplier_id, &update_data).await {
        Ok(_) => {}
        Err(e) => {
            record_failure("update_supplier");
            record_error("update_supplier", &e.to_string());
            return Err(internal_error("update_supplier", "Failed to update supplier"));
        }
    }

    commit_transaction(tx).await?;
    record_success("update_supplier");

    let _ = event_publisher.publish(
        "supplier.updated",
        json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "updated_fields": update_data }),
    ).await;

    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "message": "Supplier updated successfully" })))
}

/// Soft-delete a supplier with cascade checks
#[utoipa::path(delete, path = "/delete_supplier")]
pub async fn delete_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("delete_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" }))),
    }

    match repo.soft_delete(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(e) => return Err(internal_error("delete_supplier", &e.to_string())),
    }

    commit_transaction(tx).await?;
    record_success("delete_supplier");

    let _ = event_publisher.publish("supplier.deleted", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "deleted_at": Utc::now() })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "message": "Supplier deleted successfully" })))
}

// ============================================================================
// KYC Handlers
// ============================================================================

#[utoipa::path(post, path = "/initiate_kyc")]
pub async fn initiate_kyc(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("initiate_kyc", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" }))),
    }

    match repo.initiate_kyc(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(e) => return Err(internal_error("initiate_kyc", &e.to_string())),
    }

    commit_transaction(tx).await?;
    record_success("initiate_kyc");

    let _ = event_publisher.publish("supplier.kyc.initiated", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "initiated_at": Utc::now() })).await;
    Ok(HttpResponse::Accepted().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "status": "initiated", "message": "KYC process initiated" })))
}

#[utoipa::path(post, path = "/upload_kyc_documents")]
pub async fn upload_kyc_documents(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<KycDocumentRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let url = validate_url(&payload.url, "url", MAX_DOCUMENT_URL_LENGTH)?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("upload_kyc_documents", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }
    match repo.upload_kyc_documents(&mut tx, supplier_id, &url, "unknown").await { Ok(_) => {}, Err(e) => return Err(internal_error("upload_kyc_documents", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("upload_kyc_documents");

    let _ = event_publisher.publish("supplier.kyc.document_uploaded", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "document_type": payload.document_type })).await;
    Ok(HttpResponse::Created().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "document_type": payload.document_type, "message": "KYC document uploaded successfully" })))
}

#[utoipa::path(get, path = "/get_kyc_status")]
pub async fn get_kyc_status(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("get_kyc_status", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let supplier = match repo.get(&mut tx, supplier_id).await {
        Ok(s) => s,
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" })))
    };

    let kyc_status = supplier.kyc_status;
    let _ = tx.rollback().await;
    record_success("get_kyc_status");

    // Real query against kyc_documents table for this supplier
    #[derive(sqlx::FromRow)]
    struct KycDoc { id: uuid::Uuid, document_type: String, url: String, uploaded_at: chrono::DateTime<chrono::Utc>, status: String }
    let docs = match sqlx::query_as::<_, KycDoc>(
        "SELECT id, document_type, url, uploaded_at, status FROM kyc_documents WHERE supplier_id = $1 ORDER BY uploaded_at DESC"
    )
        .bind(supplier_id)
        .fetch_all(pool.get_ref())
        .await
    {
        Ok(d) => d.into_iter().map(|row| json!({
            "id": row.id,
            "document_type": row.document_type,
            "url": row.url,
            "uploaded_at": row.uploaded_at,
            "status": row.status
        })).collect::<Vec<_>>(),
        Err(_) => vec![],
    };

    let response = json!({ 
        "supplier_id": supplier_id, 
        "status": kyc_status, 
        "documents": docs 
    });
    
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(post, path = "/kyc_webhooks")]
pub async fn kyc_webhooks(
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<KycWebhookRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = validate_uuid_string(&payload.id)?;
    let status = validate_non_empty(&payload.status, "status")?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("kyc_webhooks", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let resolved_status = match repo.process_kyc_webhook(&mut tx, supplier_id, &status, payload.rejection_reason.as_deref()).await {
        Ok(status) => status,
        Err(e) => return Err(ErrorConflict(json!({ "error": "kyc_webhook_processing_failed", "message": e.to_string() })))
    };

    commit_transaction(tx).await?;
    record_success("kyc_webhooks");

    let _ = event_publisher.publish("supplier.kyc.resolved", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "status": resolved_status })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "status": resolved_status, "processed": true })))
}

// ============================================================================
// Financial Account Handlers
// ============================================================================

#[utoipa::path(post, path = "/link_financial_account")]
pub async fn link_financial_account(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<FinancialAccountRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let stripe_id = validate_non_empty(&payload.stripe_id, "stripe_id")?;
    if stripe_id.len() > MAX_STRIPE_ID_LENGTH { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }
    
    let mut tx = pool.begin().await.map_err(|e| internal_error("link_financial_account", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }
    match repo.link_finance(&mut tx, supplier_id, &stripe_id).await { Ok(_) => {}, Err(e) => return Err(internal_error("link_finance", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("link_financial_account");

    let _ = event_publisher.publish("supplier.finance.linked", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "account_type": payload.account_type })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "provider": "stripe", "linked": true })))
}

#[utoipa::path(post, path = "/define_payout_rules")]
pub async fn define_payout_rules(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<PayoutRulesRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    validate_payout_amount(payload.minimum_threshold)?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("define_payout_rules", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let rules_data = json!({ "schedule": payload.schedule, "minimum_threshold": payload.minimum_threshold, "currency": payload.currency, "method": payload.method });
    match repo.define_payout_rules(&mut tx, supplier_id, &rules_data).await { Ok(_) => {}, Err(e) => return Err(internal_error("define_rules", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("define_payout_rules");

    let _ = event_publisher.publish("supplier.payout_rules.updated", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "message": "Payout rules updated successfully" })))
}

#[utoipa::path(get, path = "/get_balances")]
pub async fn get_balances(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("get_balances", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let balances = match repo.get_ledger_balances(&mut tx, supplier_id).await { Ok(b) => b, Err(e) => return Err(internal_error("get_balances", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("get_balances");
    Ok(HttpResponse::Ok().insert_header(("Cache-Control", "max-age=30")).json(balances))
}

#[utoipa::path(post, path = "/simulate_payouts")]
pub async fn simulate_payouts(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("simulate_payouts", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let simulation = match repo.simulate_payout(&mut tx, supplier_id).await { Ok(s) => s, Err(e) => return Err(internal_error("simulate", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("simulate_payouts");
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "simulation": simulation })))
}

// ============================================================================
// Inventory Handlers
// ============================================================================

#[utoipa::path(post, path = "/sync_inventory")]
pub async fn sync_inventory(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<InventorySyncRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
    let supplier_id = path.into_inner();
    for item in &payload.items {
        if item.quantity < 0 || item.price < 0 { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }
    }
    
=======
        .await
        .map_err(|e| {
            record_error("commit_transaction", &e.to_string());
            ErrorInternalServerError(json!({
                "error": "database_error",
                "message": "Failed to commit transaction"
            }))
        })
}

fn internal_error(operation: &'static str, message: &str) -> actix_web::Error {
    record_failure(operation);
    record_error(operation, message);
    
    ErrorInternalServerError(json!({
        "error": "internal_server_error",
        "message": "Supplier operation could not be completed"
    }))
}

// ============================================================================
// Supplier Lifecycle Handlers
// ============================================================================

/// Create a new supplier with full validation
pub async fn create_supplier(
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<CreateSupplierRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let name = validate_non_empty(&payload.name, "name")?;
    let email = validate_email(&payload.email)?;
    
    if let Some(ref phone) = payload.phone {
        validate_non_empty(phone, "phone")?;
    }
    
    if let Some(ref location) = payload.location {
        location.validate()?;
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("create_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    // Build the supplier data
    let mut supplier_data = json!({
        "name": name,
        "email": email,
    });

    if let Some(phone) = &payload.phone {
        supplier_data["phone"] = json!(phone);
    }
    if let Some(address) = &payload.address {
        supplier_data["address"] = address.clone();
    }
    if let Some(location) = &payload.location {
        supplier_data["location"] = json!({
            "latitude": location.latitude,
            "longitude": location.longitude,
        });
    }
    if let Some(metadata) = &payload.metadata {
        supplier_data["metadata"] = metadata.clone();
    }

    let supplier = match repo.create_raw(&mut tx, &supplier_data).await {
        Ok(supplier) => supplier,
        Err(e) => {
            record_failure("create_supplier");
            record_error("create_supplier", &e.to_string());
            return Err(internal_error("create_supplier", "Failed to create supplier"));
        }
    };

    commit_transaction(tx).await?;

    record_success("create_supplier");

    // Publish domain event
    let _ = event_publisher.publish(
        "supplier.created",
        json!({
            "supplier_id": supplier.id,
            "name": name,
            "email": email,
        }),
    ).await;

    Ok(HttpResponse::Created().json(supplier))
}

/// Retrieve a supplier by ID with caching headers
pub async fn get_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("get_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    let supplier = match repo.get(&mut tx, supplier_id).await {
        Ok(supplier) => supplier,
        Err(_) => {
            return Err(ErrorNotFound(json!({
                "error": "supplier_not_found",
                "supplier_id": supplier_id
            })));
        }
    };

    let _ = tx.rollback().await;
    record_success("get_supplier");

    Ok(HttpResponse::Ok()
        .insert_header(("Cache-Control", "max-age=60"))
        .json(supplier))
}

/// Update an existing supplier with partial update support
pub async fn update_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<UpdateSupplierRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("update_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());

    let _existing = match repo.get(&mut tx, supplier_id).await {
        Ok(supplier) => supplier,
        Err(_) => {
            return Err(ErrorNotFound(json!({
                "error": "supplier_not_found",
                "supplier_id": supplier_id
            })));
        }
    };

    let mut update_data = json!({});
    if let Some(name) = &payload.name { update_data["name"] = json!(validate_non_empty(name, "name")?); }
    if let Some(email) = &payload.email { update_data["email"] = json!(validate_email(email)?); }
    if let Some(phone) = &payload.phone { update_data["phone"] = json!(validate_non_empty(phone, "phone")?); }
    if let Some(address) = &payload.address { update_data["address"] = address.clone(); }
    if let Some(location) = &payload.location {
        location.validate()?;
        update_data["location"] = json!({ "latitude": location.latitude, "longitude": location.longitude });
    }
    if let Some(metadata) = &payload.metadata { update_data["metadata"] = metadata.clone(); }

    if update_data.as_object().map(|o| o.is_empty()).unwrap_or(true) {
        return Err(ErrorBadRequest(json!({ "error": "validation_error", "message": "No fields to update provided" })));
    }

    match repo.update(&mut tx, supplier_id, &update_data).await {
        Ok(_) => {}
        Err(e) => {
            record_failure("update_supplier");
            record_error("update_supplier", &e.to_string());
            return Err(internal_error("update_supplier", "Failed to update supplier"));
        }
    }

    commit_transaction(tx).await?;
    record_success("update_supplier");

    let _ = event_publisher.publish(
        "supplier.updated",
        json!({ "supplier_id": supplier_id, "updated_fields": update_data }),
    ).await;

    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "message": "Supplier updated successfully" })))
}

/// Soft-delete a supplier with cascade checks
pub async fn delete_supplier(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| internal_error("delete_supplier", &e.to_string()))?;

    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" }))),
    }

    match repo.soft_delete(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(e) => return Err(internal_error("delete_supplier", &e.to_string())),
    }

    commit_transaction(tx).await?;
    record_success("delete_supplier");

    let _ = event_publisher.publish("supplier.deleted", json!({ "supplier_id": supplier_id, "deleted_at": Utc::now() })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "message": "Supplier deleted successfully" })))
}

// ============================================================================
// KYC Handlers
// ============================================================================

pub async fn initiate_kyc(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("initiate_kyc", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" }))),
    }

    match repo.initiate_kyc(&mut tx, supplier_id).await {
        Ok(_) => {}
        Err(e) => return Err(internal_error("initiate_kyc", &e.to_string())),
    }

    commit_transaction(tx).await?;
    record_success("initiate_kyc");

    let _ = event_publisher.publish("supplier.kyc.initiated", json!({ "supplier_id": supplier_id, "initiated_at": Utc::now() })).await;
    Ok(HttpResponse::Accepted().json(json!({ "supplier_id": supplier_id, "status": "initiated", "message": "KYC process initiated" })))
}

pub async fn upload_kyc_documents(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<KycDocumentRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let url = validate_url(&payload.url, "url", MAX_DOCUMENT_URL_LENGTH)?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("upload_kyc_documents", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }
    match repo.upload_kyc_documents(&mut tx, supplier_id, &url, "unknown").await { Ok(_) => {}, Err(e) => return Err(internal_error("upload_kyc_documents", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("upload_kyc_documents");

    let _ = event_publisher.publish("supplier.kyc.document_uploaded", json!({ "supplier_id": supplier_id, "document_type": payload.document_type })).await;
    Ok(HttpResponse::Created().json(json!({ "supplier_id": supplier_id, "document_type": payload.document_type, "message": "KYC document uploaded successfully" })))
}

pub async fn get_kyc_status(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("get_kyc_status", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await {
        Ok(_) => {},
        Err(_) => return Err(ErrorNotFound(json!({ "error": "supplier_not_found" })))
    };

    let _ = tx.rollback().await;
    record_success("get_kyc_status");
    let response = KycStatusResponse { supplier_id, status: KycStatus::Pending, verified_at: None, documents: vec![] };
    Ok(HttpResponse::Ok().json(response))
}

pub async fn kyc_webhooks(
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<KycWebhookRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = validate_uuid_string(&payload.id)?;
    let status = validate_non_empty(&payload.status, "status")?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("kyc_webhooks", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let resolved_status = match repo.process_kyc_webhook(&mut tx, supplier_id, &status, payload.rejection_reason.as_deref()).await {
        Ok(status) => status,
        Err(e) => return Err(ErrorConflict(json!({ "error": "kyc_webhook_processing_failed", "message": e.to_string() })))
    };

    commit_transaction(tx).await?;
    record_success("kyc_webhooks");

    let _ = event_publisher.publish("supplier.kyc.resolved", json!({ "supplier_id": supplier_id, "status": resolved_status })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "status": resolved_status, "processed": true })))
}

// ============================================================================
// Financial Account Handlers
// ============================================================================

pub async fn link_financial_account(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<FinancialAccountRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let stripe_id = validate_non_empty(&payload.stripe_id, "stripe_id")?;
    if stripe_id.len() > MAX_STRIPE_ID_LENGTH { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }
    
    let mut tx = pool.begin().await.map_err(|e| internal_error("link_financial_account", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }
    match repo.link_finance(&mut tx, supplier_id, &stripe_id).await { Ok(_) => {}, Err(e) => return Err(internal_error("link_finance", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("link_financial_account");

    let _ = event_publisher.publish("supplier.finance.linked", json!({ "supplier_id": supplier_id, "account_type": payload.account_type })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "provider": "stripe", "linked": true })))
}

pub async fn define_payout_rules(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<PayoutRulesRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    validate_payout_amount(payload.minimum_threshold)?;
    let mut tx = pool.begin().await.map_err(|e| internal_error("define_payout_rules", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let rules_data = json!({ "schedule": payload.schedule, "minimum_threshold": payload.minimum_threshold, "currency": payload.currency, "method": payload.method });
    match repo.define_payout_rules(&mut tx, supplier_id, &rules_data).await { Ok(_) => {}, Err(e) => return Err(internal_error("define_rules", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("define_payout_rules");

    let _ = event_publisher.publish("supplier.payout_rules.updated", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "message": "Payout rules updated successfully" })))
}

pub async fn get_balances(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("get_balances", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let balances = match repo.get_ledger_balances(&mut tx, supplier_id).await { Ok(b) => b, Err(e) => return Err(internal_error("get_balances", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("get_balances");
    Ok(HttpResponse::Ok().insert_header(("Cache-Control", "max-age=30")).json(balances))
}

pub async fn simulate_payouts(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("simulate_payouts", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let simulation = match repo.simulate_payout(&mut tx, supplier_id).await { Ok(s) => s, Err(e) => return Err(internal_error("simulate", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("simulate_payouts");
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "simulation": simulation })))
}

// ============================================================================
// Inventory Handlers
// ============================================================================

pub async fn sync_inventory(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<InventorySyncRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let supplier_id = path.into_inner();
    for item in &payload.items {
        if item.quantity < 0 || item.price < 0 { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }
    }
    
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let mut tx = pool.begin().await.map_err(|e| internal_error("sync_inventory", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let sync_data = json!({ "items": payload.items, "sync_type": payload.sync_type });
    match repo.sync_inventory(&mut tx, supplier_id, &sync_data).await { Ok(_) => {}, Err(e) => return Err(internal_error("sync", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("sync_inventory");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.inventory.synced", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "synchronized": true })))
}

#[utoipa::path(put, path = "/register_inventory_webhooks")]
=======
    let _ = event_publisher.publish("supplier.inventory.synced", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "synchronized": true })))
}

>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn register_inventory_webhooks(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<InventoryWebhookRequest>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    let url = validate_url(&payload.url, "url", MAX_WEBHOOK_URL_LENGTH)?;
    if payload.events.is_empty() { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }

    let mut tx = pool.begin().await.map_err(|e| internal_error("register", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let secret = payload.secret.clone().unwrap_or_else(|| Uuid::new_v4().to_string());
    match repo.register_webhook(&mut tx, supplier_id, &url, payload.events.iter().map(|e| format!("{:?}", e)).collect(), Some(&secret)).await { Ok(_) => {}, Err(e) => return Err(internal_error("register", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("register_inventory_webhooks");

    let webhook_id = Uuid::new_v4();
<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.inventory.webhook_registered", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Created().json(InventoryWebhookResponse { supplier_id, webhook_id, url, events: payload.events.clone(), secret }))
}

#[utoipa::path(get, path = "/get_inventory_health")]
pub async fn get_inventory_health(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
    let _ = event_publisher.publish("supplier.inventory.webhook_registered", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Created().json(InventoryWebhookResponse { supplier_id, webhook_id, url, events: payload.events.clone(), secret }))
}

pub async fn get_inventory_health(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("get_health", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    
    let health = match repo.get_inventory_health(&mut tx, supplier_id).await { Ok(h) => h, Err(e) => return Err(internal_error("get_health", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("get_inventory_health");
    Ok(HttpResponse::Ok().json(health))
}

// ============================================================================
// Geospatial Search Handlers
// ============================================================================

<<<<<<< HEAD
#[utoipa::path(get, path = "/search_suppliers_geospatial")]
pub async fn search_suppliers_geospatial(
    pool: web::Data<PgPool>,
    query: web::Query<GeospatialSearchRequest>,
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
pub async fn search_suppliers_geospatial(
    pool: web::Data<PgPool>,
    query: web::Query<GeospatialSearchRequest>,
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let params = query.into_inner();
    let point = GeoPoint { latitude: params.latitude, longitude: params.longitude };
    point.validate()?;
    let radius = params.radius_meters.unwrap_or(DEFAULT_SEARCH_RADIUS_METERS);
    validate_search_radius(radius)?;

    let limit = params.limit.unwrap_or(DEFAULT_SEARCH_LIMIT).min(MAX_SEARCH_LIMIT);
    let offset = params.offset.unwrap_or(0);

    let geo = GeospatialSearch::new(pool.get_ref().clone());
    let results: Vec<crate::models::GeospatialSearchResult> = match geo.search(params.latitude, params.longitude, radius, limit, offset, params.category.as_deref(), params.min_rating).await {
        Ok(r) => r,
        Err(e) => return Err(internal_error("search", &e.to_string()))
    };

    record_success("search_suppliers_geospatial");
    Ok(HttpResponse::Ok().json(json!({ "results": results, "pagination": { "limit": limit, "offset": offset, "total": results.len() } })))
}

// ============================================================================
// Region Management Handlers
// ============================================================================

<<<<<<< HEAD
#[utoipa::path(post, path = "/enable_region")]
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn enable_region(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<RegionRequest>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    let region_code = validate_non_empty(&payload.region_code, "region_code")?;
    let currency = validate_non_empty(&payload.currency, "currency")?;
    if currency.len() != 3 { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }

    let mut tx = pool.begin().await.map_err(|e| internal_error("enable", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let region_data = json!({ "region_code": region_code, "currency": currency, "enabled": payload.enabled });
    match repo.enable_region(&mut tx, supplier_id, &region_data).await { Ok(_) => {}, Err(e) => return Err(internal_error("enable", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("enable_region");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.region.enabled", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "region_code": region_code, "enabled": payload.enabled })))
=======
    let _ = event_publisher.publish("supplier.region.enabled", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "region_code": region_code, "enabled": payload.enabled })))
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}

// ============================================================================
// Rental Policies Handlers
// ============================================================================

<<<<<<< HEAD
#[utoipa::path(post, path = "/configure_rental_policies")]
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn configure_rental_policies(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<RentalPoliciesRequest>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    if payload.min_rental_duration_days > payload.max_rental_duration_days { return Err(ErrorBadRequest(json!({ "error": "validation_error" }))); }
    
    let mut tx = pool.begin().await.map_err(|e| internal_error("configure_rental", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let policies_data = json!({ "cancellation": payload.cancellation_policy });
    match repo.configure_rental_policies(&mut tx, supplier_id, &policies_data).await { Ok(_) => {}, Err(e) => return Err(internal_error("config", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("configure_rental_policies");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.rental_policies.updated", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "message": "Rental policies updated successfully" })))
=======
    let _ = event_publisher.publish("supplier.rental_policies.updated", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "message": "Rental policies updated successfully" })))
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}

// ============================================================================
// Dispute Handlers
// ============================================================================

<<<<<<< HEAD
#[utoipa::path(post, path = "/open_dispute")]
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn open_dispute(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<DisputeRequest>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    validate_dispute_amount(payload.amount)?;

    let mut tx = pool.begin().await.map_err(|e| internal_error("open", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    let dispute_data = json!({ "reason": payload.reason, "amount": payload.amount });
    let dispute_id = match repo.open_dispute(&mut tx, supplier_id, &dispute_data).await { Ok(id) => id, Err(e) => return Err(internal_error("open", &e.to_string())) };

    commit_transaction(tx).await?;
    record_success("open_dispute");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.dispute.opened", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "dispute_id": dispute_id })).await;
    Ok(HttpResponse::Created().json(DisputeResponse { dispute_id, supplier_id, status: DisputeStatus::Open, created_at: Utc::now() }))
}

#[utoipa::path(patch, path = "/resolve_dispute")]
=======
    let _ = event_publisher.publish("supplier.dispute.opened", json!({ "supplier_id": supplier_id, "dispute_id": dispute_id })).await;
    Ok(HttpResponse::Created().json(DisputeResponse { dispute_id, supplier_id, status: DisputeStatus::Open, created_at: Utc::now() }))
}

>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn resolve_dispute(
    path: web::Path<(Uuid, Uuid)>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let (supplier_id, dispute_id) = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("resolve", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.resolve_dispute(&mut tx, supplier_id, dispute_id, None).await { Ok(_) => {}, Err(e) => return Err(internal_error("resolve", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("resolve_dispute");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.dispute.resolved", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "dispute_id": dispute_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "dispute_id": dispute_id, "status": "resolved" })))
=======
    let _ = event_publisher.publish("supplier.dispute.resolved", json!({ "supplier_id": supplier_id, "dispute_id": dispute_id })).await;
    Ok(HttpResponse::Ok().json(json!({ "supplier_id": supplier_id, "dispute_id": dispute_id, "status": "resolved" })))
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}

// ============================================================================
// Webhook Handlers
// ============================================================================

<<<<<<< HEAD
#[utoipa::path(post, path = "/register_webhook_endpoint")]
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn register_webhook_endpoint(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
    payload: web::Json<WebhookRegistrationRequest>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    let url = validate_url(&payload.url, "url", MAX_WEBHOOK_URL_LENGTH)?;
    let secret = Uuid::new_v4().to_string();

    let mut tx = pool.begin().await.map_err(|e| internal_error("register", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());
    match repo.get(&mut tx, supplier_id).await { Ok(_) => {}, Err(_) => return Err(ErrorNotFound(json!({ "error": "not_found" }))) }

    match repo.register_webhook(&mut tx, supplier_id, &url, payload.events.iter().map(|e| format!("{:?}", e)).collect(), Some(&secret)).await { Ok(_) => {}, Err(e) => return Err(internal_error("register", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("register_webhook_endpoint");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.webhook.registered", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Created().json(WebhookRegistrationResponse { supplier_id, url, secret, events: payload.events.clone() }))
}

#[utoipa::path(get, path = "/get_webhook_logs")]
=======
    let _ = event_publisher.publish("supplier.webhook.registered", json!({ "supplier_id": supplier_id })).await;
    Ok(HttpResponse::Created().json(WebhookRegistrationResponse { supplier_id, url, secret, events: payload.events.clone() }))
}

>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn get_webhook_logs(
    path: web::Path<Uuid>,
    pool: web::Data<PgPool>,
    query: web::Query<std::collections::HashMap<String, String>>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let supplier_id = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("logs", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    let logs = match repo.get_webhook_logs(&mut tx, supplier_id, 100, 0).await { Ok(logs) => logs, Err(e) => return Err(internal_error("logs", &e.to_string())) };
    let _ = tx.rollback().await;
    record_success("get_webhook_logs");

    Ok(HttpResponse::Ok().json(json!({ "logs": logs })))
}

<<<<<<< HEAD
#[utoipa::path(post, path = "/retry_webhook")]
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub async fn retry_webhook(
    path: web::Path<(Uuid, Uuid)>,
    pool: web::Data<PgPool>,
    event_publisher: web::Data<EventPublisher>,
<<<<<<< HEAD
req: actix_web::HttpRequest)  -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<platform::tenant::TenantContext>().map(|c| c.tenant_id).unwrap_or_else(uuid::Uuid::new_v4);
=======
) -> Result<impl Responder, actix_web::Error> {
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
    let (supplier_id, log_id) = path.into_inner();
    let mut tx = pool.begin().await.map_err(|e| internal_error("retry", &e.to_string()))?;
    let repo = SupplierRepo::new(pool.get_ref().clone());

    match repo.retry_webhook(&mut tx, supplier_id, log_id).await { Ok(_) => {}, Err(e) => return Err(internal_error("retry", &e.to_string())) }

    commit_transaction(tx).await?;
    record_success("retry_webhook");

<<<<<<< HEAD
    let _ = event_publisher.publish("supplier.webhook.retried", json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "log_id": log_id })).await;
    Ok(HttpResponse::Accepted().json(json!({ "tenant_id": tenant_id, "supplier_id": supplier_id, "log_id": log_id })))
=======
    let _ = event_publisher.publish("supplier.webhook.retried", json!({ "supplier_id": supplier_id, "log_id": log_id })).await;
    Ok(HttpResponse::Accepted().json(json!({ "supplier_id": supplier_id, "log_id": log_id })))
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}




