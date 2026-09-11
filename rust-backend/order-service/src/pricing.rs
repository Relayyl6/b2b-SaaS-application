use actix_web::HttpMessage;
use actix_web::{web, HttpRequest, HttpResponse, Responder};
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema, Debug)]
pub struct CartItem {
    pub sku: String,
    pub qty: i32,
    pub unit_price_cents: i64,
}

#[derive(Deserialize, ToSchema, Debug)]
pub struct PricingRequest {
    pub account_id: Option<Uuid>,
    pub items: Vec<CartItem>,
    pub promo_codes: Vec<String>,
}

#[derive(Serialize, ToSchema, Debug)]
pub struct PricingResponse {
    pub subtotal_cents: i64,
    pub volume_discount_cents: i64,
    pub b2b_discount_cents: i64,
    pub promo_discount_cents: i64,
    pub total_cents: i64,
    pub applied_promos: Vec<String>,
    pub applied_b2b_tier: Option<String>,
    pub localized_total_cents: i64,
    pub currency: String,
}

#[utoipa::path(
    post,
    path = "/pricing/calculate",
    request_body = PricingRequest,
    responses(
        (status = 200, description = "Pricing calculated", body = PricingResponse)
    )
)]
pub async fn calculate_pricing(
    pool: web::Data<PgPool>,
    redis_client: web::Data<redis::Client>,
    req_body: web::Json<PricingRequest>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let tenant_ctx = req.extensions().get::<TenantContext>().cloned();
    let tenant_id = tenant_ctx
        .as_ref()
        .map(|c| c.tenant_id)
        .unwrap_or_else(Uuid::new_v4);
    let currency = tenant_ctx
        .and_then(|c| c.currency)
        .unwrap_or_else(|| "USD".to_string());

    let mut subtotal = 0_i64;
    let mut volume_discount = 0_i64;
    let mut b2b_discount = 0_i64;
    let mut promo_discount = 0_i64;

    let mut applied_promos = Vec::new();
    let mut applied_b2b_tier = None;

    // 1. Calculate Base Subtotal & Volume Discounts
    for item in &req_body.items {
        let line_total = (item.qty as i64) * item.unit_price_cents;
        subtotal += line_total;

        // Volume Discount Logic: e.g., 5% off if qty >= 100, 10% off if qty >= 500
        if item.qty >= 500 {
            volume_discount += (line_total as f64 * 0.10) as i64;
        } else if item.qty >= 100 {
            volume_discount += (line_total as f64 * 0.05) as i64;
        }
    }

    // 2. B2B Tier Logic
    if let Some(account_id) = req_body.account_id {
        // Query b2b tiers or account info (assuming a generic tier query)
        // Here we query account_hierarchies or some tier table.
        // For demonstration, let's say we check blanket_pos or just apply a standard 5% B2B discount for valid accounts.
        // In a real DB with `account_tiers`, we'd query it.
        let tier_query = r#"
            SELECT 'Gold' as tier, 0.05 as discount_rate
            FROM tenants WHERE id = $1 LIMIT 1
        "#;

        if let Ok(Some((tier, rate))) = sqlx::query_as::<_, (String, f64)>(tier_query)
            .bind(tenant_id)
            .fetch_optional(pool.get_ref())
            .await
        {
            applied_b2b_tier = Some(tier);
            b2b_discount = ((subtotal - volume_discount) as f64 * rate) as i64;
        }
    }

    // 3. Promotion Engine with Date Bounding Box
    if !req_body.promo_codes.is_empty() {
        let codes = &req_body.promo_codes;
        let now = Utc::now();

        let promos_query = r#"
            SELECT code, discount_percent, valid_from, valid_until
            FROM promotions
            WHERE tenant_id = $1 AND code = ANY($2)
              AND valid_from <= $3 AND valid_until >= $3
        "#;

        #[derive(sqlx::FromRow)]
        struct PromoRecord {
            code: String,
            discount_percent: f64,
            valid_from: DateTime<Utc>,
            valid_until: DateTime<Utc>,
        }

        if let Ok(promos) = sqlx::query_as::<_, PromoRecord>(promos_query)
            .bind(tenant_id)
            .bind(codes)
            .bind(now)
            .fetch_all(pool.get_ref())
            .await
        {
            let current_total = subtotal - volume_discount - b2b_discount;
            for promo in promos {
                applied_promos.push(promo.code);
                promo_discount += (current_total as f64 * (promo.discount_percent / 100.0)) as i64;
            }
        }
    }

    let total = subtotal - volume_discount - b2b_discount - promo_discount;
    let final_total = std::cmp::max(0, total);

    let mut rate = 1.0;
    if currency != "USD" {
        let cache_key = format!("exchange_rate:{}", currency);
        if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
            if let Ok(rate_str) =
                redis::AsyncCommands::get::<_, String>(&mut conn, &cache_key).await
            {
                if let Ok(r) = rate_str.parse::<f64>() {
                    rate = r;
                }
            }
        }
    }

    let rate_scaled = (rate * 10_000.0).round() as i64;
    let localized_total_cents = (final_total * rate_scaled) / 10_000;

    let response = PricingResponse {
        subtotal_cents: subtotal,
        volume_discount_cents: volume_discount,
        b2b_discount_cents: b2b_discount,
        promo_discount_cents: promo_discount,
        total_cents: final_total,
        applied_promos,
        applied_b2b_tier,
        localized_total_cents,
        currency,
    };

    Ok(HttpResponse::Ok().json(response))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/pricing/calculate").route(web::post().to(calculate_pricing)));
}
