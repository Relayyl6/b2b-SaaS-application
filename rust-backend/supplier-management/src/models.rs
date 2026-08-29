use serde::{Deserialize, Serialize};
<<<<<<< HEAD
use utoipa::ToSchema;
=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde_json::Value;

// ============================================================================
// Core Domain Models (Enhanced by User)
// ============================================================================

#[derive(Debug, Serialize, Deserialize, FromRow, Clone)]
pub struct Supplier {
    pub id: Uuid,
    pub owner_user_id: Uuid,
    pub legal_name: String,
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tax_id: Option<String>,
    pub country: Option<String>,
    pub currency: Option<String>,
    pub kyc_status: KycStatus,
    pub platform_fee_percent: f64,
    pub metadata: Value,
    pub location: Option<Value>, // PostGIS point
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub deleted_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::Type)]
#[sqlx(type_name = "kyc_status")]
pub enum KycStatus {
    Pending,
    Initiated,
    DocumentsUnderReview,
    InReview,
    Verified,
    Rejected,
    Deleted,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct KycDocument {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub document_type: String,
    pub document_url: String,
    pub verified: bool,
    pub verified_at: Option<DateTime<Utc>>,
    pub rejection_reason: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WebhookConfig {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub target_url: String,
    pub hmac_secret: String,
    pub events: Vec<String>,
    pub retry_count: i32,
    pub timeout_seconds: i32,
    pub active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub webhook_id: Uuid,
    pub supplier_id: Uuid,
    pub event_type: String,
    pub payload: Value,
    pub status: WebhookDeliveryStatus,
    pub attempts: i32,
    pub response_code: Option<i32>,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_attempt_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::Type)]
#[sqlx(type_name = "webhook_delivery_status")]
pub enum WebhookDeliveryStatus {
    Pending,
    Delivered,
    Failed,
    Retrying,
    Expired,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct OutboxEvent {
    pub id: Uuid,
    pub event_type: String,
    pub payload: Value,
    pub status: OutboxStatus,
    pub retry_count: i32,
    pub max_retries: i32,
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub scheduled_at: Option<DateTime<Utc>>,
    pub processed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::Type)]
#[sqlx(type_name = "outbox_status")]
pub enum OutboxStatus {
    Pending,
    Processing,
    Published,
    Failed,
    Retrying,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct SupplierLedger {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub transaction_id: Option<Uuid>,
    pub amount: i64,
    pub currency: String,
    pub description: String,
    pub status: LedgerStatus,
    pub reference: Option<String>,
    pub metadata: Value,
    pub created_at: DateTime<Utc>,
    pub settled_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::Type)]
#[sqlx(type_name = "ledger_status")]
pub enum LedgerStatus {
    Pending,
    Cleared,
    Failed,
    Reversed,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct SupplierInventory {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub sku: String,
    pub product_name: String,
    pub stock: i32,
    pub reserved: i32,
    pub price: i64,
    pub currency: String,
    pub attributes: Value,
    pub last_synced_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RentalDispute {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub transaction_id: Uuid,
    pub amount: i64,
    pub currency: String,
    pub reason: String,
    pub description: String,
    pub evidence: Value,
    pub status: DisputeStatus,
    pub resolution: Option<sqlx::types::Json<DisputeResolution>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, sqlx::Type)]
#[sqlx(type_name = "dispute_status")]
pub enum DisputeStatus {
    Open,
    InReview,
    Resolved,
    Closed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum DisputeResolution {
    SupplierWins,
    CustomerWins,
    PartialRefund { percentage: f64 },
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct SupplierZone {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub zone_config: Value,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct RentalPolicy {
    pub id: Uuid,
    pub supplier_id: Uuid,
    pub rules: Value,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ============================================================================
// API DTOs (from Handlers)
// ============================================================================

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct CreateSupplierRequest {
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub address: Option<Value>,
    pub location: Option<GeoPoint>,
    pub metadata: Option<Value>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct UpdateSupplierRequest {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub address: Option<Value>,
    pub location: Option<GeoPoint>,
    pub metadata: Option<Value>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct KycDocumentRequest {
    pub url: String,
    pub document_type: KycDocumentType,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, Clone, Copy, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum KycDocumentType {
    Passport,
    DrivingLicense,
    NationalId,
    BusinessRegistration,
    TaxId,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct KycWebhookRequest {
    pub id: String,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub verified_at: Option<String>,
    #[serde(flatten)]
    pub metadata: Option<Value>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct FinancialAccountRequest {
    pub stripe_id: String,
    pub account_type: FinancialAccountType,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum FinancialAccountType {
    Individual,
    Business,
    NonProfit,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct PayoutRulesRequest {
    pub schedule: PayoutSchedule,
    pub minimum_threshold: i64, // in cents
    pub currency: String,
    pub method: PayoutMethod,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum PayoutSchedule {
    Daily,
    Weekly { day_of_week: u8 },
    Monthly { day_of_month: u8 },
    Manual,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum PayoutMethod {
    BankTransfer,
    StripeConnect,
    Manual,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct InventorySyncRequest {
    pub items: Vec<InventoryItem>,
    pub sync_type: InventorySyncType,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct InventoryItem {
    pub product_id: String,
    pub sku: String,
    pub quantity: i32,
    pub price: i64,
    pub currency: String,
    pub attributes: Option<Value>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum InventorySyncType {
    Full,
    Incremental,
    Delta,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct InventoryWebhookRequest {
    pub url: String,
    pub events: Vec<InventoryEventType>,
    pub secret: Option<String>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, Clone, Copy, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum InventoryEventType {
    StockUpdated,
    StockDepleted,
    StockReplenished,
    PriceChanged,
    ProductAdded,
    ProductRemoved,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct RegionRequest {
    pub region_code: String,
    pub currency: String,
    pub timezone: String,
    pub enabled: bool,
    pub shipping_zones: Option<Vec<ShippingZone>>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct ShippingZone {
    pub name: String,
    pub countries: Vec<String>,
    pub rates: Vec<ShippingRate>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct ShippingRate {
    pub name: String,
    pub price: i64,
    pub estimated_days: u8,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct GeospatialSearchRequest {
    pub latitude: f64,
    pub longitude: f64,
    pub radius_meters: Option<f64>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub category: Option<String>,
    pub min_rating: Option<f64>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct RentalPoliciesRequest {
    pub cancellation_policy: CancellationPolicy,
    pub deposit_required: bool,
    pub deposit_amount: Option<i64>,
    pub max_rental_duration_days: u16,
    pub min_rental_duration_days: u16,
    pub late_fee_per_day: Option<i64>,
    pub insurance_required: bool,
    pub terms: Option<String>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum CancellationPolicy {
    Flexible,
    Moderate,
    Strict,
    SuperStrict,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct DisputeRequest {
    pub reason: String,
    pub description: String,
    pub amount: i64,
    pub currency: String,
    pub transaction_id: String,
    pub evidence: Option<Vec<DisputeEvidence>>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct DisputeEvidence {
    pub document_url: String,
    pub description: String,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct WebhookRegistrationRequest {
    pub url: String,
    pub events: Vec<WebhookEventType>,
    pub retry_count: Option<u8>,
    pub timeout_seconds: Option<u8>,
}

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, Clone, Copy, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize, Clone, Copy)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum WebhookEventType {
    SupplierCreated,
    SupplierUpdated,
    SupplierDeleted,
    KycStatusChanged,
    InventoryUpdated,
    PayoutCompleted,
    DisputeOpened,
    DisputeResolved,
    All,
}

// ============================================================================
// Response DTOs
// ============================================================================

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct KycStatusResponse {
    pub supplier_id: Uuid,
    pub status: KycStatus,
    pub verified_at: Option<DateTime<Utc>>,
    pub documents: Vec<KycDocumentInfo>,
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct KycDocumentInfo {
    pub document_type: KycDocumentType,
    pub uploaded_at: DateTime<Utc>,
    pub status: KycDocumentStatus,
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub enum KycDocumentStatus {
    Pending,
    Verified,
    Rejected { reason: String },
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct WebhookRegistrationResponse {
    pub supplier_id: Uuid,
    pub url: String,
    pub secret: String,
    pub events: Vec<WebhookEventType>,
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct GeospatialSearchResult {
    pub supplier_id: Uuid,
    pub name: String,
    pub distance_meters: f64,
    pub category: String,
    pub rating: Option<f64>,
    pub location: GeoPoint,
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct InventoryWebhookResponse {
    pub supplier_id: Uuid,
    pub webhook_id: Uuid,
    pub url: String,
    pub events: Vec<InventoryEventType>,
    pub secret: String,
}

<<<<<<< HEAD
#[derive(Debug, Serialize, ToSchema)]
=======
#[derive(Debug, Serialize)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct DisputeResponse {
    pub dispute_id: Uuid,
    pub supplier_id: Uuid,
    pub status: DisputeStatus,
    pub created_at: DateTime<Utc>,
}

// ============================================================================
// GeoPoint Type
// ============================================================================

<<<<<<< HEAD
#[derive(Debug, Deserialize, Serialize, Clone, ToSchema)]
=======
#[derive(Debug, Deserialize, Serialize, Clone)]
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
pub struct GeoPoint {
    pub latitude: f64,
    pub longitude: f64,
}

impl GeoPoint {
    pub fn validate(&self) -> Result<(), actix_web::Error> {
        use actix_web::error::ErrorBadRequest;
        use serde_json::json;
        if !(-90.0..=90.0).contains(&self.latitude) {
            return Err(ErrorBadRequest(json!({
                "error": "validation_error",
                "field": "latitude",
                "message": "Latitude must be between -90 and 90"
            })));
        }
        if !(-180.0..=180.0).contains(&self.longitude) {
            return Err(ErrorBadRequest(json!({
                "error": "validation_error",
                "field": "longitude",
                "message": "Longitude must be between -180 and 180"
            })));
        }
        Ok(())
    }

    // Haversine formula for distance calculation
    pub fn distance_to(&self, other: &GeoPoint) -> f64 {
        const EARTH_RADIUS_METERS: f64 = 6_371_000.0;
        
        let lat1 = self.latitude.to_radians();
        let lat2 = other.latitude.to_radians();
        let dlat = (other.latitude - self.latitude).to_radians();
        let dlon = (other.longitude - self.longitude).to_radians();
        
        let a = (dlat / 2.0).sin().powi(2) 
            + lat1.cos() * lat2.cos() * (dlon / 2.0).sin().powi(2);
        let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
        
        EARTH_RADIUS_METERS * c
    }
}





<<<<<<< HEAD

=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
