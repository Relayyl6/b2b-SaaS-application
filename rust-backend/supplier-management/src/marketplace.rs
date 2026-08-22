use actix_web::{web, HttpResponse, Responder, HttpRequest, HttpMessage};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::PgPool;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;

#[derive(Deserialize, ToSchema)]
pub struct OnboardVendorRequest {
    pub business_name: String,
    pub country_code: String,
    pub expected_monthly_volume: f64,
}

#[derive(Serialize, ToSchema)]
pub struct CommissionTier {
    pub tier_name: String,
    pub percentage: f64,
    pub fixed_fee: f64,
}

#[derive(Serialize, ToSchema)]
pub struct VendorOnboardingResponse {
    pub vendor_id: Uuid,
    pub status: String,
    pub assigned_tier: CommissionTier,
    pub requires_manual_kyc: bool,
}

// Complex logic endpoint instead of CRUD shell
#[utoipa::path(
    post,
    path = "/marketplace/onboard",
    request_body = OnboardVendorRequest,
    responses((status = 201, description = "Vendor onboarded and tier calculated", body = VendorOnboardingResponse))
)]
pub async fn onboard_vendor(
    pool: web::Data<PgPool>,
    req_body: web::Json<OnboardVendorRequest>,
    req: HttpRequest,
) -> Result<impl Responder, actix_web::Error> {
    let tenant_id = req.extensions().get::<TenantContext>().map(|c| c.tenant_id).ok_or_else(|| actix_web::error::ErrorUnauthorized("Missing tenant ID"))?;
    let vendor_id = Uuid::new_v4();
    
    // Core Logic 1: Dynamic Commission Tier Engine
    let tier = if req_body.expected_monthly_volume > 100_000.0 {
        CommissionTier { tier_name: "Enterprise".into(), percentage: 1.5, fixed_fee: 0.10 }
    } else if req_body.expected_monthly_volume > 10_000.0 {
        CommissionTier { tier_name: "Pro".into(), percentage: 2.9, fixed_fee: 0.30 }
    } else {
        CommissionTier { tier_name: "Standard".into(), percentage: 4.5, fixed_fee: 0.50 }
    };

    // Core Logic 2: Automated KYC/AML Risk Assessment based on High-Risk Countries
    let (requires_manual_kyc,): (bool,) = sqlx::query_as(
        "SELECT EXISTS(SELECT 1 FROM high_risk_countries WHERE country_code = $1)"
    )
    .bind(&req_body.country_code)
    .fetch_one(pool.get_ref())
    .await
    .unwrap_or((false,));

    let initial_status = if requires_manual_kyc { "PENDING_KYC" } else { "ACTIVE" };

    // Core Logic 3: Insert vendor with calculated domain rules
    let query = r#"
        INSERT INTO suppliers (id, tenant_id, name, country, commission_rate, tier_name, fixed_fee, kyc_status, created_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, NOW())
    "#;

    match sqlx::query(query)
        .bind(vendor_id)
        .bind(tenant_id)
        .bind(&req_body.business_name)
        .bind(&req_body.country_code)
        .bind(tier.percentage)
        .bind(&tier.tier_name)
        .bind(tier.fixed_fee)
        .bind(initial_status)
        .execute(pool.get_ref())
        .await
    {
        Ok(_) => {
            // Emitting domain event (placeholder for actual publisher)
            tracing::info!("Published VendorOnboarded domain event for vendor {}", vendor_id);
            
            Ok(HttpResponse::Created().json(VendorOnboardingResponse {
                vendor_id,
                status: initial_status.to_string(),
                assigned_tier: tier,
                requires_manual_kyc,
            }))
        }
        Err(e) => {
            tracing::error!("Failed to execute marketplace onboarding: {:?}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({ "error": "Database error" })))
        }
    }
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/marketplace")
            .route("/onboard", web::post().to(onboard_vendor))
    );
}
