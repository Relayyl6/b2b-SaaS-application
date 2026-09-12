use actix_web::web;
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use sqlx::PgPool;
use std::time::Duration;
use tracing::{error, info, warn};
use uuid::Uuid;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WebhookRegistration {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub endpoint_url: String,
    pub secret: String,
    pub events: Vec<String>,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub registration_id: Uuid,
    pub event_type: String,
    pub payload: Value,
    pub status: String,
    pub attempts: i32,
    pub last_http_status: Option<i32>,
    pub last_error: Option<String>,
    pub next_retry_at: Option<DateTime<Utc>>,
    pub delivered_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterWebhookRequest {
    pub endpoint_url: String,
    pub secret: String,
    pub events: Vec<String>,
}

#[derive(sqlx::FromRow)]
struct DeliveryRow {
    delivery_id: Uuid,
    tenant_id: Uuid,
    registration_id: Uuid,
    event_type: String,
    payload: Value,
    attempts: i32,
    endpoint_url: String,
    secret: String,
}

/// Signs the payload with HMAC-SHA256 using the registration's secret.
pub fn sign_payload(secret: &str, body: &str) -> String {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .expect("HMAC can take key of any size");
    mac.update(body.as_bytes());
    let result = mac.finalize().into_bytes();
    format!("sha256={}", hex::encode(result))
}

/// Fans out webhook deliveries for an event to all registered endpoints for the tenant.
pub async fn fanout_webhook_deliveries(
    pool: &PgPool,
    tenant_id: Uuid,
    event_type: &str,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    let registrations = sqlx::query_as::<_, WebhookRegistration>(
        r#"
        SELECT id, tenant_id, endpoint_url, secret, events, enabled, created_at, updated_at
        FROM webhook_registrations
        WHERE tenant_id = $1
          AND $2 = ANY(events)
          AND enabled = true
        "#,
    )
    .bind(tenant_id)
    .bind(event_type)
    .fetch_all(pool)
    .await?;

    for reg in registrations {
        sqlx::query(
            r#"
            INSERT INTO webhook_deliveries (tenant_id, registration_id, event_type, payload, status, created_at)
            VALUES ($1, $2, $3, $4, 'pending', NOW())
            "#,
        )
        .bind(tenant_id)
        .bind(reg.id)
        .bind(event_type)
        .bind(payload)
        .execute(pool)
        .await
        .ok();
    }
    Ok(())
}

/// Background worker: polls webhook_deliveries and delivers them with exponential back-off.
pub async fn start_webhook_worker(pool: PgPool) {
    tokio::spawn(async move {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap();
        let mut interval = tokio::time::interval(Duration::from_secs(15));
        loop {
            interval.tick().await;
            if let Err(e) = deliver_pending(&pool, &client).await {
                error!(error = %e, "Webhook delivery worker tick failed");
            }
        }
    });
}

async fn deliver_pending(pool: &PgPool, client: &Client) -> Result<(), sqlx::Error> {
    let rows = sqlx::query_as::<_, DeliveryRow>(
        r#"
        SELECT
            wd.id AS delivery_id,
            wd.tenant_id,
            wd.registration_id,
            wd.event_type,
            wd.payload,
            wd.attempts,
            wr.endpoint_url,
            wr.secret
        FROM webhook_deliveries wd
        JOIN webhook_registrations wr ON wr.id = wd.registration_id
        WHERE wd.status = 'pending'
          AND wd.attempts < 10
          AND (wd.next_retry_at IS NULL OR wd.next_retry_at <= NOW())
        ORDER BY wd.created_at ASC
        LIMIT 25
        "#,
    )
    .fetch_all(pool)
    .await?;

    for row in rows {
        let body = serde_json::to_string(&row.payload).unwrap_or_default();
        let signature = sign_payload(&row.secret, &body);

        let result = client
            .post(&row.endpoint_url)
            .header("Content-Type", "application/json")
            .header("X-Notification-Signature", &signature)
            .header("X-Event-Type", &row.event_type)
            .body(body)
            .send()
            .await;

        match result {
            Ok(resp) if resp.status().is_success() => {
                sqlx::query(
                    "UPDATE webhook_deliveries SET status='delivered', delivered_at=NOW(), attempts=attempts+1, last_http_status=$2 WHERE id=$1",
                )
                .bind(row.delivery_id)
                .bind(resp.status().as_u16() as i32)
                .execute(pool).await.ok();
                info!(delivery_id = %row.delivery_id, url = %row.endpoint_url, "Webhook delivered");
            }
            Ok(resp) => {
                let status = resp.status().as_u16() as i32;
                let next_retry = next_retry_at(row.attempts);
                sqlx::query(
                    "UPDATE webhook_deliveries SET attempts=attempts+1, last_http_status=$2, last_error=$3, next_retry_at=$4 WHERE id=$1",
                )
                .bind(row.delivery_id)
                .bind(status)
                .bind(format!("HTTP {}", status))
                .bind(next_retry)
                .execute(pool).await.ok();
                warn!(delivery_id = %row.delivery_id, http_status = status, "Webhook delivery failed");
            }
            Err(e) => {
                let next_retry = next_retry_at(row.attempts);
                sqlx::query(
                    "UPDATE webhook_deliveries SET attempts=attempts+1, last_error=$2, next_retry_at=$3 WHERE id=$1",
                )
                .bind(row.delivery_id)
                .bind(e.to_string())
                .bind(next_retry)
                .execute(pool).await.ok();
                error!(delivery_id = %row.delivery_id, error = %e, "Webhook HTTP request failed");
            }
        }
    }
    Ok(())
}

fn next_retry_at(attempts: i32) -> DateTime<Utc> {
    let delay_secs = match attempts {
        0 => 30,
        1 => 60,
        2 => 300,
        3 => 900,
        4 => 3600,
        _ => 7200,
    };
    Utc::now() + chrono::Duration::seconds(delay_secs)
}

// ── HTTP handlers for webhook registration management ─────────────────────────

pub async fn register_webhook(
    pool: web::Data<PgPool>,
    tenant: actix_web::web::ReqData<platform::tenant::TenantContext>,
    req: web::Json<RegisterWebhookRequest>,
) -> actix_web::HttpResponse {
    let result = sqlx::query_as::<_, WebhookRegistration>(
        r#"
        INSERT INTO webhook_registrations (tenant_id, endpoint_url, secret, events, enabled, created_at, updated_at)
        VALUES ($1, $2, $3, $4, true, NOW(), NOW())
        RETURNING *
        "#,
    )
    .bind(tenant.tenant_id)
    .bind(&req.endpoint_url)
    .bind(&req.secret)
    .bind(&req.events)
    .fetch_one(pool.get_ref())
    .await;

    match result {
        Ok(reg) => actix_web::HttpResponse::Created().json(reg),
        Err(e) => actix_web::HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn list_webhooks(
    pool: web::Data<PgPool>,
    tenant: actix_web::web::ReqData<platform::tenant::TenantContext>,
) -> actix_web::HttpResponse {
    let result = sqlx::query_as::<_, WebhookRegistration>(
        "SELECT id, tenant_id, endpoint_url, secret, events, enabled, created_at, updated_at FROM webhook_registrations WHERE tenant_id = $1 ORDER BY created_at DESC",
    )
    .bind(tenant.tenant_id)
    .fetch_all(pool.get_ref())
    .await;

    match result {
        Ok(regs) => actix_web::HttpResponse::Ok().json(regs),
        Err(e) => actix_web::HttpResponse::InternalServerError().body(e.to_string()),
    }
}

pub async fn delete_webhook(
    pool: web::Data<PgPool>,
    tenant: actix_web::web::ReqData<platform::tenant::TenantContext>,
    path: web::Path<Uuid>,
) -> actix_web::HttpResponse {
    let id = path.into_inner();
    let result = sqlx::query(
        "UPDATE webhook_registrations SET enabled = false, updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
    )
    .bind(id)
    .bind(tenant.tenant_id)
    .execute(pool.get_ref())
    .await;

    match result {
        Ok(_) => actix_web::HttpResponse::Ok().json(serde_json::json!({ "deleted": true })),
        Err(e) => actix_web::HttpResponse::InternalServerError().body(e.to_string()),
    }
}
