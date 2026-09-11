// ============================================================================
// handlers/rfq_handlers.rs
//
// Complete RFQ (Request for Quotation) Lifecycle Engine
// All 11 compile and runtime bugs from the original draft are fixed here.
// ============================================================================

use actix_web::{web, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use platform::errors::AppError;
use platform::tenant::TenantContext;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};
use tracing::{error, info, warn};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::cache::CacheService;
use crate::handlers::missing_models::{
    CreateQuoteItemRequest, CreateQuoteRequest, CreateRfqLineItemRequest, CreateRfqRequest,
    RfqAuditLog, RfqLineItem, RfqListQuery, RfqQuote, RfqQuoteItem, RfqRequest,
    SubmitReasonRequest, UpdateRfqRequest,
};

// ============================================================================
// RFQ Status State Machine
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum RfqStatus {
    Draft,
    Submitted,
    Approved,
    Rejected,
    Cancelled,
    Quoted,
    Accepted,
    Expired,
}

impl RfqStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            RfqStatus::Draft => "draft",
            RfqStatus::Submitted => "submitted",
            RfqStatus::Approved => "approved",
            RfqStatus::Rejected => "rejected",
            RfqStatus::Cancelled => "cancelled",
            RfqStatus::Quoted => "quoted",
            RfqStatus::Accepted => "accepted",
            RfqStatus::Expired => "expired",
        }
    }

    pub fn can_transition_to(&self, to: &RfqStatus) -> bool {
        matches!(
            (self, to),
            (RfqStatus::Draft, RfqStatus::Submitted)
                | (RfqStatus::Draft, RfqStatus::Cancelled)
                | (RfqStatus::Submitted, RfqStatus::Approved)
                | (RfqStatus::Submitted, RfqStatus::Rejected)
                | (RfqStatus::Submitted, RfqStatus::Cancelled)
                | (RfqStatus::Approved, RfqStatus::Quoted)
                | (RfqStatus::Approved, RfqStatus::Cancelled)
                | (RfqStatus::Quoted, RfqStatus::Accepted)
                | (RfqStatus::Quoted, RfqStatus::Rejected)
                | (RfqStatus::Approved, RfqStatus::Expired)
                | (RfqStatus::Quoted, RfqStatus::Expired)
        )
    }
}

impl std::str::FromStr for RfqStatus {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "draft"     => Ok(RfqStatus::Draft),
            "submitted" => Ok(RfqStatus::Submitted),
            "approved"  => Ok(RfqStatus::Approved),
            "rejected"  => Ok(RfqStatus::Rejected),
            "cancelled" => Ok(RfqStatus::Cancelled),
            "quoted"    => Ok(RfqStatus::Quoted),
            "accepted"  => Ok(RfqStatus::Accepted),
            "expired"   => Ok(RfqStatus::Expired),
            other => Err(format!("unknown RFQ status: {}", other)),
        }
    }
}

impl std::fmt::Display for RfqStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

// ============================================================================
// RFQ Service (singleton — injected via web::Data)
// ============================================================================

pub struct RfqService {
    pool: PgPool,
    cache: CacheService,
}

impl RfqService {
    pub fn new(pool: PgPool, _redis_client: redis::Client) -> Self {
        Self {
            pool,
            cache: CacheService::new(),
        }
    }

    // ============================================================================
    // Sequence Generation (Bug 8 fix: no more COUNT(*) race condition)
    // Uses INSERT ... ON CONFLICT DO UPDATE ... RETURNING — atomic per Postgres spec
    // ============================================================================

    async fn next_rfq_number(
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
    ) -> Result<String, AppError> {
        let seq: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO tenant_sequences (tenant_id, sequence_name, current_value, updated_at)
            VALUES ($1, 'rfq', 1, NOW())
            ON CONFLICT (tenant_id, sequence_name)
            DO UPDATE SET
                current_value = tenant_sequences.current_value + 1,
                updated_at    = NOW()
            RETURNING current_value
            "#,
        )
        .bind(tenant_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        Ok(format!("RFQ-{}-{:06}", Utc::now().format("%Y%m"), seq))
    }

    async fn next_quote_number(
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
    ) -> Result<String, AppError> {
        let seq: i64 = sqlx::query_scalar(
            r#"
            INSERT INTO tenant_sequences (tenant_id, sequence_name, current_value, updated_at)
            VALUES ($1, 'quote', 1, NOW())
            ON CONFLICT (tenant_id, sequence_name)
            DO UPDATE SET
                current_value = tenant_sequences.current_value + 1,
                updated_at    = NOW()
            RETURNING current_value
            "#,
        )
        .bind(tenant_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        Ok(format!("QT-{}-{:06}", Utc::now().format("%Y%m"), seq))
    }

    // ============================================================================
    // Audit Log Writer
    // ============================================================================

    async fn write_audit_log(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        rfq_id: Uuid,
        user_id: Option<Uuid>,
        action: &str,
        from_status: Option<&str>,
        to_status: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), AppError> {
        sqlx::query(
            r#"
            INSERT INTO rfq_audit_logs (id, rfq_id, action, from_status, to_status, user_id, reason, created_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7, NOW())
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(rfq_id)
        .bind(action)
        .bind(from_status)
        .bind(to_status)
        .bind(user_id)
        .bind(reason)
        .execute(&mut **tx)
        .await
        .map_err(|e| AppError::Database(e))?;
        Ok(())
    }

    // ============================================================================
    // Tenant-scoped get (always used for single-row fetches)
    // ============================================================================

    async fn get_rfq_by_id_scoped(
        pool: &PgPool,
        rfq_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<RfqRequest, AppError> {
        sqlx::query_as::<_, RfqRequest>(
            "SELECT * FROM rfq_requests WHERE id = $1 AND tenant_id = $2",
        )
        .bind(rfq_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => AppError::NotFound("RFQ not found".to_string()),
            other => AppError::Database(other),
        })
    }

    // Bug 11 fix: tenant scope enforced via JOIN so cross-tenant IDs are blocked
    // at the query level, not application level.
    async fn get_quote_by_id_scoped(
        pool: &PgPool,
        quote_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<RfqQuote, AppError> {
        sqlx::query_as::<_, RfqQuote>(
            r#"
            SELECT q.*
            FROM rfq_quotes q
            JOIN rfq_requests r ON r.id = q.rfq_id
            WHERE q.id = $1
              AND r.tenant_id = $2
            "#,
        )
        .bind(quote_id)
        .bind(tenant_id)
        .fetch_one(pool)
        .await
        .map_err(|e| match e {
            sqlx::Error::RowNotFound => {
                AppError::NotFound("Quote not found or access denied".to_string())
            }
            other => AppError::Database(other),
        })
    }

    // ============================================================================
    // CREATE RFQ
    // ============================================================================

    pub async fn create_rfq(
        &self,
        tenant_id: Uuid,
        user_id: Uuid,
        req: &CreateRfqRequest,
    ) -> Result<RfqRequest, AppError> {
        // Input validation
        if req.line_items.is_empty() {
            return Err(AppError::BadRequest(
                "At least one line item is required".to_string(),
            ));
        }
        if req.currency.len() != 3 {
            return Err(AppError::BadRequest(
                "currency must be a 3-letter ISO code".to_string(),
            ));
        }
        for item in &req.line_items {
            if item.name.trim().is_empty() {
                return Err(AppError::BadRequest(
                    "Line item name cannot be empty".to_string(),
                ));
            }
            if item.quantity <= 0 {
                return Err(AppError::BadRequest(
                    "Line item quantity must be positive".to_string(),
                ));
            }
            if item.unit_price_cents < 0 {
                return Err(AppError::BadRequest(
                    "unit_price_cents cannot be negative".to_string(),
                ));
            }
            // Bug 10 fix: validate discount and tax bounds
            let discount = item.discount_percentage.unwrap_or(0.0);
            if !(0.0..=100.0).contains(&discount) {
                return Err(AppError::BadRequest(format!(
                    "discount_percentage must be 0–100, got {}",
                    discount
                )));
            }
            let tax = item.tax_rate.unwrap_or(0.0);
            if !(0.0..=100.0).contains(&tax) {
                return Err(AppError::BadRequest(format!(
                    "tax_rate must be 0–100, got {}",
                    tax
                )));
            }
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e))?;

        // Bug 8 fix: sequence-based, collision-free RFQ number
        let rfq_number = Self::next_rfq_number(&mut tx, tenant_id).await?;

        let rfq = sqlx::query_as::<_, RfqRequest>(
            r#"
            INSERT INTO rfq_requests (
                id, tenant_id, account_id, user_id, rfq_number, status,
                total_value, currency, target_date, required_delivery_date,
                shipping_address, billing_address, payment_terms, delivery_terms,
                notes, metadata, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, 'draft',
                0, $6, $7, $8,
                $9, $10, $11, $12,
                $13, $14, NOW(), NOW()
            ) RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(req.account_id)
        .bind(user_id)
        .bind(&rfq_number)
        .bind(&req.currency)
        .bind(req.target_date)
        .bind(req.required_delivery_date)
        .bind(&req.shipping_address)
        .bind(&req.billing_address)
        .bind(&req.payment_terms)
        .bind(&req.delivery_terms)
        .bind(&req.notes)
        .bind(&req.metadata)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        // Insert line items with Bug 10 fix: .round() not `as i64`
        let mut total_value: i64 = 0;
        for item in &req.line_items {
            let tax_rate = item.tax_rate.unwrap_or(0.0);
            let discount_pct = item.discount_percentage.unwrap_or(0.0);
            let subtotal = item.unit_price_cents * item.quantity as i64;
            let tax_cents = (subtotal as f64 * tax_rate / 100.0).round() as i64;
            let discount_cents = (subtotal as f64 * discount_pct / 100.0).round() as i64;
            let line_total = (subtotal + tax_cents - discount_cents).max(0);
            total_value += line_total;

            sqlx::query(
                r#"
                INSERT INTO rfq_line_items (
                    id, rfq_id, tenant_id, product_id, sku, name, description,
                    quantity, unit_price_cents, tax_rate, tax_amount_cents,
                    discount_percentage, discount_amount_cents, total_cents,
                    metadata, created_at
                ) VALUES (
                    $1, $2, $3, $4, $5, $6, $7,
                    $8, $9, $10, $11,
                    $12, $13, $14,
                    $15, NOW()
                )
                "#,
            )
            .bind(Uuid::new_v4())
            .bind(rfq.id)
            .bind(tenant_id)
            .bind(item.product_id)
            .bind(&item.sku)
            .bind(&item.name)
            .bind(&item.description)
            .bind(item.quantity)
            .bind(item.unit_price_cents)
            .bind(tax_rate)
            .bind(tax_cents)
            .bind(discount_pct)
            .bind(discount_cents)
            .bind(line_total)
            .bind(&item.metadata)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(e))?;
        }

        // Update total_value on the RFQ row
        sqlx::query("UPDATE rfq_requests SET total_value = $1 WHERE id = $2")
            .bind(total_value)
            .bind(rfq.id)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(e))?;

        self.write_audit_log(&mut tx, rfq.id, Some(user_id), "created", None, Some("draft"), None)
            .await?;

        // Bug 1 fix: commit BEFORE any further use of tx
        tx.commit()
            .await
            .map_err(|e| AppError::Database(e))?;

        // Re-fetch with updated total (tx is consumed — use pool directly)
        Self::get_rfq_by_id_scoped(&self.pool, rfq.id, tenant_id).await
    }

    // ============================================================================
    // GET RFQ
    // ============================================================================

    pub async fn get_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<RfqRequest, AppError> {
        let cache_key = format!("rfq:{}:{}", tenant_id, rfq_id);
        if let Some(cached) = self.cache.get(&cache_key).await {
            if let Ok(rfq) = serde_json::from_str::<RfqRequest>(&cached) {
                return Ok(rfq);
            }
        }
        let rfq = Self::get_rfq_by_id_scoped(&self.pool, rfq_id, tenant_id).await?;
        if let Ok(serialized) = serde_json::to_string(&rfq) {
            self.cache.set(&cache_key, &serialized, 300).await;
        }
        Ok(rfq)
    }

    // ============================================================================
    // LIST RFQs (Bug 6 fix: typed QueryBuilder, no Vec<String> cast)
    // ============================================================================

    pub async fn list_rfqs(
        &self,
        tenant_id: Uuid,
        filters: &RfqListQuery,
    ) -> Result<(Vec<RfqRequest>, i64), AppError> {
        let limit = filters.limit.unwrap_or(20).min(100).max(1);
        let offset = filters.offset.unwrap_or(0).max(0);

        let mut qb: QueryBuilder<Postgres> =
            QueryBuilder::new("SELECT * FROM rfq_requests WHERE tenant_id = ");
        qb.push_bind(tenant_id);

        if let Some(account_id) = filters.account_id {
            qb.push(" AND account_id = ").push_bind(account_id);
        }
        if let Some(ref status) = filters.status {
            qb.push(" AND status = ").push_bind(status.clone());
        }
        if let Some(from) = filters.from_date {
            qb.push(" AND created_at >= ").push_bind(from);
        }
        if let Some(to) = filters.to_date {
            qb.push(" AND created_at <= ").push_bind(to);
        }

        qb.push(" ORDER BY created_at DESC LIMIT ").push_bind(limit);
        qb.push(" OFFSET ").push_bind(offset);

        let rfqs = qb
            .build_query_as::<RfqRequest>()
            .fetch_all(&self.pool)
            .await
            .map_err(|e| AppError::Database(e))?;

        // Count query
        let mut cqb: QueryBuilder<Postgres> =
            QueryBuilder::new("SELECT COUNT(*) FROM rfq_requests WHERE tenant_id = ");
        cqb.push_bind(tenant_id);

        if let Some(account_id) = filters.account_id {
            cqb.push(" AND account_id = ").push_bind(account_id);
        }
        if let Some(ref status) = filters.status {
            cqb.push(" AND status = ").push_bind(status.clone());
        }
        if let Some(from) = filters.from_date {
            cqb.push(" AND created_at >= ").push_bind(from);
        }
        if let Some(to) = filters.to_date {
            cqb.push(" AND created_at <= ").push_bind(to);
        }

        let total: i64 = cqb
            .build_query_scalar()
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::Database(e))?;

        Ok((rfqs, total))
    }

    // ============================================================================
    // UPDATE RFQ (Bug 4 fix: QueryBuilder, not Vec<Box<dyn Encode>>)
    // ============================================================================

    pub async fn update_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: &UpdateRfqRequest,
    ) -> Result<RfqRequest, AppError> {
        let rfq = Self::get_rfq_by_id_scoped(&self.pool, rfq_id, tenant_id).await?;
        if rfq.status != "draft" {
            return Err(AppError::BadRequest(
                "Only draft RFQs can be updated".to_string(),
            ));
        }

        let mut qb: QueryBuilder<Postgres> = QueryBuilder::new("UPDATE rfq_requests SET ");
        let mut sep = qb.separated(", ");

        if let Some(account_id) = req.account_id {
            sep.push("account_id = ").push_bind_unseparated(account_id);
        }
        if let Some(ref target_date) = req.target_date {
            sep.push("target_date = ").push_bind_unseparated(*target_date);
        }
        if let Some(ref notes) = req.notes {
            sep.push("notes = ").push_bind_unseparated(notes.clone());
        }
        if let Some(ref payment_terms) = req.payment_terms {
            sep.push("payment_terms = ").push_bind_unseparated(payment_terms.clone());
        }
        if let Some(ref delivery_terms) = req.delivery_terms {
            sep.push("delivery_terms = ").push_bind_unseparated(delivery_terms.clone());
        }
        if let Some(ref metadata) = req.metadata {
            sep.push("metadata = ").push_bind_unseparated(metadata.clone());
        }
        sep.push("updated_at = NOW()");
        drop(sep);

        qb.push(" WHERE id = ")
            .push_bind(rfq_id)
            .push(" AND tenant_id = ")
            .push_bind(tenant_id)
            .push(" RETURNING *");

        let updated = qb
            .build_query_as::<RfqRequest>()
            .fetch_one(&self.pool)
            .await
            .map_err(|e| AppError::Database(e))?;

        let cache_key = format!("rfq:{}:{}", tenant_id, rfq_id);
        self.cache.invalidate(&cache_key).await;

        info!("RFQ {} updated by user {}", rfq_id, user_id);
        Ok(updated)
    }

    // ============================================================================
    // STATUS TRANSITIONS (Bug 1 fix: RETURNING * captured before tx.commit())
    // ============================================================================

    async fn transition_rfq_status(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        to_status: RfqStatus,
        reason: Option<&str>,
    ) -> Result<RfqRequest, AppError> {
        let rfq = Self::get_rfq_by_id_scoped(&self.pool, rfq_id, tenant_id).await?;

        let from_status: RfqStatus = rfq.status.parse().map_err(|_| {
            AppError::BadRequest(format!("Invalid current status: {}", rfq.status))
        })?;

        if !from_status.can_transition_to(&to_status) {
            return Err(AppError::BadRequest(format!(
                "Cannot transition from '{}' to '{}'",
                from_status.as_str(),
                to_status.as_str()
            )));
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e))?;

        // Bug 1 fix: fetch the updated row directly from RETURNING * — no second query after commit
        let updated = sqlx::query_as::<_, RfqRequest>(
            "UPDATE rfq_requests SET status = $1, updated_at = NOW() WHERE id = $2 AND tenant_id = $3 RETURNING *",
        )
        .bind(to_status.as_str())
        .bind(rfq_id)
        .bind(tenant_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        self.write_audit_log(
            &mut tx,
            rfq_id,
            Some(user_id),
            &format!("status_changed_to_{}", to_status.as_str()),
            Some(from_status.as_str()),
            Some(to_status.as_str()),
            reason,
        )
        .await?;

        // tx consumed here — `updated` is already captured
        tx.commit()
            .await
            .map_err(|e| AppError::Database(e))?;

        let cache_key = format!("rfq:{}:{}", tenant_id, rfq_id);
        self.cache.invalidate(&cache_key).await;

        Ok(updated)
    }

    pub async fn submit_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqRequest, AppError> {
        self.transition_rfq_status(rfq_id, tenant_id, user_id, RfqStatus::Submitted, reason)
            .await
    }

    pub async fn approve_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqRequest, AppError> {
        self.transition_rfq_status(rfq_id, tenant_id, user_id, RfqStatus::Approved, reason)
            .await
    }

    pub async fn reject_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqRequest, AppError> {
        self.transition_rfq_status(rfq_id, tenant_id, user_id, RfqStatus::Rejected, reason)
            .await
    }

    pub async fn cancel_rfq(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqRequest, AppError> {
        self.transition_rfq_status(rfq_id, tenant_id, user_id, RfqStatus::Cancelled, reason)
            .await
    }

    // ============================================================================
    // CREATE QUOTE (Bug 1 fix + Bug 11 fix)
    // ============================================================================

    pub async fn create_quote(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        req: &CreateQuoteRequest,
    ) -> Result<RfqQuote, AppError> {
        // Verify RFQ exists and is in approved state
        let rfq = Self::get_rfq_by_id_scoped(&self.pool, rfq_id, tenant_id).await?;
        if rfq.status != "approved" {
            return Err(AppError::BadRequest(
                "Quotes can only be created for approved RFQs".to_string(),
            ));
        }

        if req.items.is_empty() {
            return Err(AppError::BadRequest(
                "At least one quote item is required".to_string(),
            ));
        }

        for item in &req.items {
            if item.unit_price_cents < 0 {
                return Err(AppError::BadRequest(
                    "unit_price_cents cannot be negative".to_string(),
                ));
            }
            let discount = item.discount_percentage.unwrap_or(0.0);
            if !(0.0..=100.0).contains(&discount) {
                return Err(AppError::BadRequest(format!(
                    "discount_percentage must be 0–100, got {}",
                    discount
                )));
            }
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e))?;

        let quote_number = Self::next_quote_number(&mut tx, tenant_id).await?;

        // Calculate total
        let mut total: i64 = 0;
        for item in &req.items {
            let tax_rate = item.tax_rate.unwrap_or(0.0);
            let discount_pct = item.discount_percentage.unwrap_or(0.0);
            let subtotal = item.unit_price_cents * item.quantity as i64;
            let tax_cents = (subtotal as f64 * tax_rate / 100.0).round() as i64;
            let discount_cents = (subtotal as f64 * discount_pct / 100.0).round() as i64;
            total += (subtotal + tax_cents - discount_cents).max(0);
        }

        let quote = sqlx::query_as::<_, RfqQuote>(
            r#"
            INSERT INTO rfq_quotes (
                id, rfq_id, tenant_id, vendor_id, quote_number, status,
                total_amount_cents, currency, valid_until, payment_terms,
                delivery_date, notes, metadata, created_at, updated_at
            ) VALUES (
                $1, $2, $3, $4, $5, 'draft',
                $6, $7, $8, $9,
                $10, $11, $12, NOW(), NOW()
            ) RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(rfq_id)
        .bind(tenant_id)
        .bind(req.vendor_id)
        .bind(&quote_number)
        .bind(total)
        .bind(&rfq.currency)
        .bind(req.valid_until)
        .bind(&req.payment_terms)
        .bind(req.delivery_date)
        .bind(&req.notes)
        .bind(&req.metadata)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        // Insert quote items
        for item in &req.items {
            let tax_rate = item.tax_rate.unwrap_or(0.0);
            let discount_pct = item.discount_percentage.unwrap_or(0.0);
            let subtotal = item.unit_price_cents * item.quantity as i64;
            let tax_cents = (subtotal as f64 * tax_rate / 100.0).round() as i64;
            let discount_cents = (subtotal as f64 * discount_pct / 100.0).round() as i64;
            let line_total = (subtotal + tax_cents - discount_cents).max(0);

            sqlx::query(
                r#"
                INSERT INTO rfq_quote_items (
                    id, quote_id, rfq_line_item_id, product_id, sku, name,
                    quantity, unit_price_cents, tax_rate, tax_amount_cents,
                    discount_percentage, discount_amount_cents, total_cents, created_at
                ) VALUES (
                    $1, $2, $3, $4, $5, $6,
                    $7, $8, $9, $10,
                    $11, $12, $13, NOW()
                )
                "#,
            )
            .bind(Uuid::new_v4())
            .bind(quote.id)
            .bind(item.rfq_line_item_id)
            .bind(item.product_id)
            .bind(&item.sku)
            .bind(&item.name)
            .bind(item.quantity)
            .bind(item.unit_price_cents)
            .bind(tax_rate)
            .bind(tax_cents)
            .bind(discount_pct)
            .bind(discount_cents)
            .bind(line_total)
            .execute(&mut *tx)
            .await
            .map_err(|e| AppError::Database(e))?;
        }

        // Transition RFQ to Quoted status
        sqlx::query(
            "UPDATE rfq_requests SET status = 'quoted', updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
        )
        .bind(rfq_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        self.write_audit_log(
            &mut tx,
            rfq_id,
            Some(user_id),
            "quote_created",
            Some("approved"),
            Some("quoted"),
            None,
        )
        .await?;

        // Bug 1 fix: quote already captured — commit safely
        tx.commit()
            .await
            .map_err(|e| AppError::Database(e))?;

        Ok(quote)
    }

    // ============================================================================
    // SUBMIT QUOTE
    // ============================================================================

    pub async fn submit_quote(
        &self,
        quote_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqQuote, AppError> {
        // Bug 11 fix: tenant-scoped quote lookup via JOIN
        let quote = Self::get_quote_by_id_scoped(&self.pool, quote_id, tenant_id).await?;

        if quote.status != "draft" {
            return Err(AppError::BadRequest(
                "Only draft quotes can be submitted".to_string(),
            ));
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e))?;

        // Bug 1 fix: capture from RETURNING * before commit
        let updated_quote = sqlx::query_as::<_, RfqQuote>(
            "UPDATE rfq_quotes SET status = 'submitted', updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(quote_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        self.write_audit_log(
            &mut tx,
            quote.rfq_id,
            Some(user_id),
            "quote_submitted",
            Some("draft"),
            Some("submitted"),
            reason,
        )
        .await?;

        tx.commit()
            .await
            .map_err(|e| AppError::Database(e))?;

        Ok(updated_quote)
    }

    // ============================================================================
    // ACCEPT QUOTE
    // ============================================================================

    pub async fn accept_quote(
        &self,
        quote_id: Uuid,
        tenant_id: Uuid,
        user_id: Uuid,
        reason: Option<&str>,
    ) -> Result<RfqQuote, AppError> {
        // Bug 11 fix: tenant-scoped
        let quote = Self::get_quote_by_id_scoped(&self.pool, quote_id, tenant_id).await?;

        if quote.status != "submitted" {
            return Err(AppError::BadRequest(
                "Only submitted quotes can be accepted".to_string(),
            ));
        }

        let mut tx = self
            .pool
            .begin()
            .await
            .map_err(|e| AppError::Database(e))?;

        // Bug 1 fix: capture from RETURNING *
        let accepted_quote = sqlx::query_as::<_, RfqQuote>(
            "UPDATE rfq_quotes SET status = 'accepted', updated_at = NOW() WHERE id = $1 RETURNING *",
        )
        .bind(quote_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        // Transition parent RFQ to accepted
        sqlx::query(
            "UPDATE rfq_requests SET status = 'accepted', updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
        )
        .bind(quote.rfq_id)
        .bind(tenant_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| AppError::Database(e))?;

        self.write_audit_log(
            &mut tx,
            quote.rfq_id,
            Some(user_id),
            "quote_accepted",
            Some("submitted"),
            Some("accepted"),
            reason,
        )
        .await?;

        tx.commit()
            .await
            .map_err(|e| AppError::Database(e))?;

        let cache_key = format!("rfq:{}:{}", tenant_id, quote.rfq_id);
        self.cache.invalidate(&cache_key).await;

        Ok(accepted_quote)
    }

    // ============================================================================
    // GET AUDIT LOG (Bug 3 fix: RfqAuditLog derives sqlx::FromRow)
    // ============================================================================

    pub async fn get_audit_log(
        &self,
        rfq_id: Uuid,
        tenant_id: Uuid,
    ) -> Result<Vec<RfqAuditLog>, AppError> {
        // Verify RFQ belongs to tenant
        Self::get_rfq_by_id_scoped(&self.pool, rfq_id, tenant_id).await?;

        sqlx::query_as::<_, RfqAuditLog>(
            "SELECT * FROM rfq_audit_logs WHERE rfq_id = $1 ORDER BY created_at ASC",
        )
        .bind(rfq_id)
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Database(e))
    }
}

// ============================================================================
// HTTP Handlers
// ============================================================================

fn extract_user_id(req: &HttpRequest) -> Uuid {
    req.headers()
        .get("x-user-id")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| Uuid::parse_str(s).ok())
        .unwrap_or_else(Uuid::nil)
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs",
    request_body = CreateRfqRequest,
    responses(
        (status = 201, description = "RFQ created", body = RfqRequest),
        (status = 400, description = "Validation error")
    )
)]
pub async fn create_rfq(
    rfq_service: web::Data<RfqService>,
    req: web::Json<CreateRfqRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service.create_rfq(tenant_id, user_id, &req).await?;
    Ok(HttpResponse::Created().json(rfq))
}

#[utoipa::path(
    get,
    path = "/api/v1/commerce/rfqs",
    params(
        ("account_id" = Option<Uuid>, Query, description = "Filter by account"),
        ("status" = Option<String>, Query, description = "Filter by status"),
        ("from_date" = Option<String>, Query, description = "From date (ISO 8601)"),
        ("to_date" = Option<String>, Query, description = "To date (ISO 8601)"),
        ("limit" = Option<i64>, Query, description = "Page size (max 100)"),
        ("offset" = Option<i64>, Query, description = "Page offset")
    ),
    responses(
        (status = 200, description = "List of RFQs", body = Vec<RfqRequest>)
    )
)]
pub async fn list_rfqs(
    rfq_service: web::Data<RfqService>,
    filters: web::Query<RfqListQuery>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let (rfqs, total) = rfq_service.list_rfqs(tenant_id, &filters).await?;
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "data": rfqs,
        "total": total,
        "limit": filters.limit.unwrap_or(20),
        "offset": filters.offset.unwrap_or(0),
    })))
}

#[utoipa::path(
    get,
    path = "/api/v1/commerce/rfqs/{rfq_id}",
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ details", body = RfqRequest),
        (status = 404, description = "Not found")
    )
)]
pub async fn get_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let rfq = rfq_service.get_rfq(*rfq_id, tenant_ctx.tenant_id).await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    patch,
    path = "/api/v1/commerce/rfqs/{rfq_id}",
    request_body = UpdateRfqRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ updated", body = RfqRequest),
        (status = 400, description = "Only draft RFQs can be updated")
    )
)]
pub async fn update_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<UpdateRfqRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service
        .update_rfq(*rfq_id, tenant_ctx.tenant_id, user_id, &req)
        .await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/{rfq_id}/submit",
    request_body = SubmitReasonRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ submitted", body = RfqRequest)
    )
)]
pub async fn submit_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service
        .submit_rfq(*rfq_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/{rfq_id}/approve",
    request_body = SubmitReasonRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ approved", body = RfqRequest)
    )
)]
pub async fn approve_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service
        .approve_rfq(*rfq_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/{rfq_id}/reject",
    request_body = SubmitReasonRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ rejected", body = RfqRequest)
    )
)]
pub async fn reject_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service
        .reject_rfq(*rfq_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/{rfq_id}/cancel",
    request_body = SubmitReasonRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "RFQ cancelled", body = RfqRequest)
    )
)]
pub async fn cancel_rfq(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let rfq = rfq_service
        .cancel_rfq(*rfq_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(rfq))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/{rfq_id}/quotes",
    request_body = CreateQuoteRequest,
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 201, description = "Quote created", body = RfqQuote)
    )
)]
pub async fn create_quote(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    req: web::Json<CreateQuoteRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let quote = rfq_service
        .create_quote(*rfq_id, tenant_ctx.tenant_id, user_id, &req)
        .await?;
    Ok(HttpResponse::Created().json(quote))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/quotes/{quote_id}/submit",
    request_body = SubmitReasonRequest,
    params(
        ("quote_id" = Uuid, Path, description = "Quote ID")
    ),
    responses(
        (status = 200, description = "Quote submitted", body = RfqQuote)
    )
)]
pub async fn submit_quote(
    rfq_service: web::Data<RfqService>,
    quote_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let quote = rfq_service
        .submit_quote(*quote_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(quote))
}

#[utoipa::path(
    post,
    path = "/api/v1/commerce/rfqs/quotes/{quote_id}/accept",
    request_body = SubmitReasonRequest,
    params(
        ("quote_id" = Uuid, Path, description = "Quote ID")
    ),
    responses(
        (status = 200, description = "Quote accepted", body = RfqQuote)
    )
)]
pub async fn accept_quote(
    rfq_service: web::Data<RfqService>,
    quote_id: web::Path<Uuid>,
    req: web::Json<SubmitReasonRequest>,
    http_req: HttpRequest,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let user_id = extract_user_id(&http_req);
    let quote = rfq_service
        .accept_quote(*quote_id, tenant_ctx.tenant_id, user_id, req.reason.as_deref())
        .await?;
    Ok(HttpResponse::Ok().json(quote))
}

#[utoipa::path(
    get,
    path = "/api/v1/commerce/rfqs/{rfq_id}/audit-log",
    params(
        ("rfq_id" = Uuid, Path, description = "RFQ ID")
    ),
    responses(
        (status = 200, description = "Audit log entries", body = Vec<RfqAuditLog>)
    )
)]
pub async fn get_audit_log(
    rfq_service: web::Data<RfqService>,
    rfq_id: web::Path<Uuid>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let logs = rfq_service
        .get_audit_log(*rfq_id, tenant_ctx.tenant_id)
        .await?;
    Ok(HttpResponse::Ok().json(logs))
}

// ============================================================================
// Route Configuration
// ============================================================================

pub fn configure_rfq_routes(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api/v1/commerce")
            .route("/rfqs", web::post().to(create_rfq))
            .route("/rfqs", web::get().to(list_rfqs))
            .route("/rfqs/{rfq_id}", web::get().to(get_rfq))
            .route("/rfqs/{rfq_id}", web::patch().to(update_rfq))
            .route("/rfqs/{rfq_id}/submit", web::post().to(submit_rfq))
            .route("/rfqs/{rfq_id}/approve", web::post().to(approve_rfq))
            .route("/rfqs/{rfq_id}/reject", web::post().to(reject_rfq))
            .route("/rfqs/{rfq_id}/cancel", web::post().to(cancel_rfq))
            .route("/rfqs/{rfq_id}/quotes", web::post().to(create_quote))
            .route("/rfqs/quotes/{quote_id}/submit", web::post().to(submit_quote))
            .route("/rfqs/quotes/{quote_id}/accept", web::post().to(accept_quote))
            .route("/rfqs/{rfq_id}/audit-log", web::get().to(get_audit_log)),
    );
}
