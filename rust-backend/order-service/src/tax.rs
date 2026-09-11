use actix_web::{web, HttpMessage, HttpRequest, HttpResponse, Responder};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

#[derive(Deserialize, ToSchema)]
pub struct CalculateTaxRequest {
    pub order_amount: f64,
    pub address_zip: String,
    pub address_country: String,
    pub is_b2b_exempt: bool,
}

#[derive(Serialize, ToSchema)]
pub struct TaxResponse {
    pub total_tax: f64,
    pub rates: Vec<TaxRate>,
    pub tax_exempt_applied: bool,
}

#[derive(Serialize, ToSchema, sqlx::FromRow)]
pub struct TaxRate {
    pub name: String,
    pub amount: f64,
    pub rate: f64,
}

#[utoipa::path(
    post,
    path = "/tax/calculate",
    request_body = CalculateTaxRequest,
    responses(
        (status = 200, description = "Tax calculated", body = TaxResponse)
    )
)]
pub async fn calculate_tax(
    pool: web::Data<PgPool>,
    req_body: web::Json<CalculateTaxRequest>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req
        .extensions()
        .get::<TenantContext>()
        .map(|c| c.tenant_id)
        .unwrap_or_else(Uuid::new_v4);

    // ADVANCED LOGIC 1: B2B Tax Exemption
    if req_body.is_b2b_exempt {
        tracing::info!("B2B Tax Exemption applied for tenant {}", tenant_id);
        return Ok(HttpResponse::Ok().json(TaxResponse {
            total_tax: 0.0,
            rates: vec![],
            tax_exempt_applied: true,
        }));
    }

    // ADVANCED LOGIC 2: Dynamic Local Rules Querying from DB
    // We query the `tax_jurisdiction_rates` table for all matching rates for this country/zip.
    let query = r#"
        SELECT jurisdiction_name as name, rate
        FROM tax_jurisdiction_rates
        WHERE country_code = $1 AND (zip_code_prefix = SUBSTRING($2 FROM 1 FOR LENGTH(zip_code_prefix)) OR zip_code_prefix = '*')
    "#;

    let mut applied_rates = Vec::new();
    let mut total_tax = 0.0;

    match sqlx::query_as::<_, (String, f64)>(query)
        .bind(req_body.address_country.to_uppercase())
        .bind(&req_body.address_zip)
        .fetch_all(pool.get_ref())
        .await
    {
        Ok(jurisdictions) => {
            if jurisdictions.is_empty() {
                // Apply a default fallback if no local jurisdictions exist in DB
                let rate = 0.05;
                let amount = req_body.order_amount * rate;
                total_tax += amount;
                applied_rates.push(TaxRate {
                    name: "Default Sales Tax".into(),
                    amount,
                    rate,
                });
            } else {
                for (name, rate) in jurisdictions {
                    let amount = req_body.order_amount * rate;
                    total_tax += amount;
                    applied_rates.push(TaxRate { name, amount, rate });
                }
            }
        }
        Err(e) => {
            tracing::error!("Failed to query tax jurisdiction rates: {}", e);
            return Ok(HttpResponse::InternalServerError().finish());
        }
    }

    let response = TaxResponse {
        total_tax: (total_tax * 100.0).round() / 100.0,
        rates: applied_rates,
        tax_exempt_applied: false,
    };

    Ok(HttpResponse::Ok().json(response))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::resource("/tax/calculate").route(web::post().to(calculate_tax)));
}
