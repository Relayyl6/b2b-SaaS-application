use sqlx::{PgPool, Postgres, Transaction, Row};
use uuid::Uuid;
use chrono::Utc;
use serde_json::Value;
use tracing::{info, error, warn};

use crate::models::*;
use crate::error::SupplierError;

#[derive(Clone)]
pub struct SupplierRepo {
<<<<<<< HEAD
    #[allow(dead_code)] pool: PgPool,
=======
    pool: PgPool,
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
}

impl SupplierRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    // ========================================================================
    // Supplier CRUD Operations
    // ========================================================================

    pub async fn create_raw(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        payload: &Value,
    ) -> Result<Supplier, SupplierError> {
        let legal_name = payload
            .get("legal_name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| SupplierError::Validation("legal_name is required".to_string()))?;

        let owner_user_id = payload
            .get("owner_user_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
            .unwrap_or_else(Uuid::new_v4);

        let display_name = payload
            .get("display_name")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let email = payload
            .get("email")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let phone = payload
            .get("phone")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let tax_id = payload
            .get("tax_id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let country = payload
            .get("country")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let currency = payload
            .get("currency")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        let location = payload
            .get("location")
            .cloned();

        let metadata = payload
            .get("metadata")
            .cloned()
            .unwrap_or_else(|| Value::Object(serde_json::Map::new()));

        let now = Utc::now();

        let supplier = sqlx::query_as::<_, Supplier>(
            r#"
            INSERT INTO suppliers (
                owner_user_id, legal_name, display_name, email, phone,
                tax_id, country, currency, kyc_status, platform_fee_percent,
                metadata, location, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'Pending', 5.0, $9, 
              ST_SetSRID(ST_MakePoint($10, $11), 4326), $12, $12)
            RETURNING 
                id, owner_user_id, legal_name, display_name, email, phone,
                tax_id, country, currency, kyc_status, platform_fee_percent,
                metadata, location, created_at, updated_at, deleted_at
            "#
        )
        .bind(owner_user_id)
        .bind(legal_name)
        .bind(display_name)
        .bind(email)
        .bind(phone)
        .bind(tax_id)
        .bind(country)
        .bind(currency)
        .bind(metadata)
        .bind(location.as_ref().and_then(|l| l.get("longitude").and_then(|v| v.as_f64())).unwrap_or(0.0))
        .bind(location.as_ref().and_then(|l| l.get("latitude").and_then(|v| v.as_f64())).unwrap_or(0.0))
        .bind(now)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to create supplier: {}", e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Supplier created: {} ({})", supplier.legal_name, supplier.id);
        Ok(supplier)
    }

    pub async fn get(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<Supplier, SupplierError> {
        let supplier = sqlx::query_as::<_, Supplier>(
            r#"
            SELECT 
                id, owner_user_id, legal_name, display_name, email, phone,
                tax_id, country, currency, kyc_status, platform_fee_percent,
                metadata, location, created_at, updated_at, deleted_at
            FROM suppliers 
            WHERE id = $1 AND deleted_at IS NULL
            "#
        )
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?
        .ok_or(SupplierError::NotFound(id))?;

        Ok(supplier)
    }

    pub async fn update(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        payload: &Value,
    ) -> Result<Supplier, SupplierError> {
        // Build dynamic update query
        let mut updates = Vec::new();
        let mut params: Vec<sqlx::types::Json<Value>> = Vec::new();
        let mut idx = 1;

        if let Some(name) = payload.get("legal_name").and_then(|v| v.as_str()) {
            updates.push(format!("legal_name = ${}", idx));
            params.push(sqlx::types::Json(Value::String(name.to_string())));
            idx += 1;
        }

        if let Some(display_name) = payload.get("display_name").and_then(|v| v.as_str()) {
            updates.push(format!("display_name = ${}", idx));
            params.push(sqlx::types::Json(Value::String(display_name.to_string())));
            idx += 1;
        }

        if let Some(email) = payload.get("email").and_then(|v| v.as_str()) {
            updates.push(format!("email = ${}", idx));
            params.push(sqlx::types::Json(Value::String(email.to_string())));
            idx += 1;
        }

        if let Some(phone) = payload.get("phone").and_then(|v| v.as_str()) {
            updates.push(format!("phone = ${}", idx));
            params.push(sqlx::types::Json(Value::String(phone.to_string())));
            idx += 1;
        }

        if let Some(metadata) = payload.get("metadata") {
            updates.push(format!("metadata = metadata || ${}", idx));
            params.push(sqlx::types::Json(metadata.clone()));
            idx += 1;
        }

        if let Some(location) = payload.get("location") {
            let lat = location.get("latitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let lon = location.get("longitude").and_then(|v| v.as_f64()).unwrap_or(0.0);
            updates.push(format!("location = ST_SetSRID(ST_MakePoint(${}, ${}), 4326)", idx, idx + 1));
            params.push(sqlx::types::Json(Value::Number(serde_json::Number::from_f64(lon).unwrap())));
            params.push(sqlx::types::Json(Value::Number(serde_json::Number::from_f64(lat).unwrap())));
            idx += 2;
        }

        if updates.is_empty() {
            return Err(SupplierError::Validation("No fields to update".to_string()));
        }

        updates.push(format!("updated_at = ${}", idx));
        params.push(sqlx::types::Json(Value::String(Utc::now().to_rfc3339())));
        idx += 1;

        let query = format!(
            "UPDATE suppliers SET {} WHERE id = ${} RETURNING *",
            updates.join(", "),
            idx
        );

        // Bind parameters dynamically
        let mut query_builder = sqlx::query_as::<_, Supplier>(&query);
        for param in params {
            query_builder = query_builder.bind(param);
        }
        query_builder = query_builder.bind(id);

        let supplier = query_builder
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| {
                error!("Failed to update supplier {}: {}", id, e);
                if e.to_string().contains("no rows returned") {
                    SupplierError::NotFound(id)
                } else {
                    SupplierError::Database(e.to_string())
                }
            })?;

        info!("Supplier updated: {}", id);
        Ok(supplier)
    }

    pub async fn soft_delete(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<(), SupplierError> {
        // Check for active dependencies
        let has_active = sqlx::query(
            r#"
            SELECT EXISTS (
                SELECT 1 FROM rental_disputes 
                WHERE supplier_id = $1 AND status NOT IN ('Resolved', 'Closed')
            ) OR EXISTS (
                SELECT 1 FROM supplier_ledger 
                WHERE supplier_id = $1 AND status = 'Pending'
            )
            "#
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?
        .get(0);

        if has_active {
            return Err(SupplierError::Conflict(
                "Cannot delete supplier with active disputes or pending transactions".to_string()
            ));
        }

        let now = Utc::now();
        sqlx::query(
            r#"
            UPDATE suppliers 
            SET deleted_at = $1, kyc_status = 'Deleted' 
            WHERE id = $2
            "#
        )
        .bind(now)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to delete supplier {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Supplier soft-deleted: {}", id);
        Ok(())
    }

    // ========================================================================
    // KYC Operations
    // ========================================================================

    pub async fn initiate_kyc(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<(), SupplierError> {
        let result = sqlx::query(
            r#"
            UPDATE suppliers 
            SET kyc_status = 'Initiated', updated_at = NOW()
            WHERE id = $1 AND kyc_status IN ('Pending', 'Rejected')
            "#
        )
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        if result.rows_affected() == 0 {
            return Err(SupplierError::NotFound(id));
        }

        info!("KYC initiated for supplier: {}", id);
        Ok(())
    }

    pub async fn upload_kyc_documents(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        doc_url: &str,
        doc_type: &str,
    ) -> Result<(), SupplierError> {
        sqlx::query(
            r#"
            INSERT INTO kyc_documents (supplier_id, document_url, document_type, verified)
            VALUES ($1, $2, $3, false)
            "#
        )
        .bind(id)
        .bind(doc_url)
        .bind(doc_type)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to upload KYC document for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        sqlx::query(
            r#"
            UPDATE suppliers 
            SET kyc_status = 'DocumentsUnderReview', updated_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        info!("KYC document uploaded for supplier: {}", id);
        Ok(())
    }

    pub async fn get_kyc_status(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<(KycStatus, Vec<KycDocument>), SupplierError> {
        let supplier = self.get(tx, id).await?;
        let status = supplier.kyc_status;

        let documents = sqlx::query_as::<_, KycDocument>(
            r#"
            SELECT 
                id, supplier_id, document_type, document_url, verified,
                verified_at, rejection_reason, created_at
            FROM kyc_documents 
            WHERE supplier_id = $1
            ORDER BY created_at DESC
            "#
        )
        .bind(id)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        Ok((status, documents))
    }

    pub async fn process_kyc_webhook(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        status: &str,
        rejection_reason: Option<&str>,
    ) -> Result<KycStatus, SupplierError> {
        let new_status = match status.to_lowercase().as_str() {
            "approved" | "verified" => KycStatus::Verified,
            "declined" | "rejected" => KycStatus::Rejected,
            "in_review" | "review" => KycStatus::InReview,
            _ => {
                warn!("Unknown KYC status received: {}", status);
                return Err(SupplierError::Validation(format!("Unknown status: {}", status)));
            }
        };

        sqlx::query(
            r#"
            UPDATE suppliers 
            SET kyc_status = $1, updated_at = NOW()
            WHERE id = $2
            "#
        )
        .bind(&new_status)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        if let KycStatus::Rejected = new_status {
            if let Some(reason) = rejection_reason {
                // Store rejection reason
                sqlx::query(
                    r#"
                    UPDATE suppliers 
                    SET metadata = jsonb_set(COALESCE(metadata, '{}'::jsonb), '{kyc_rejection_reason}', $1)
                    WHERE id = $2
                    "#
                )
                .bind(Value::String(reason.to_string()))
                .bind(id)
                .execute(&mut **tx)
                .await
                .map_err(|e| SupplierError::Database(e.to_string()))?;
            }
        }

        info!("KYC webhook processed for supplier {}: {:?}", id, new_status);
        Ok(new_status)
    }

    // ========================================================================
    // Financial Operations
    // ========================================================================

    pub async fn link_finance(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        stripe_id: &str,
    ) -> Result<(), SupplierError> {
        sqlx::query(
            r#"
            UPDATE suppliers 
            SET metadata = jsonb_set(COALESCE(metadata, '{}'::jsonb), '{stripe_account_id}', $1),
                updated_at = NOW()
            WHERE id = $2
            "#
        )
        .bind(Value::String(stripe_id.to_string()))
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to link finance for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Financial account linked for supplier: {}", id);
        Ok(())
    }

    pub async fn define_payout_rules(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        rules: &Value,
    ) -> Result<(), SupplierError> {
        sqlx::query(
            r#"
            UPDATE suppliers 
            SET metadata = jsonb_set(COALESCE(metadata, '{}'::jsonb), '{payout_rules}', $1),
                updated_at = NOW()
            WHERE id = $2
            "#
        )
        .bind(rules)
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to define payout rules for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Payout rules defined for supplier: {}", id);
        Ok(())
    }

    pub async fn get_ledger_balances(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<Value, SupplierError> {
        let rows = sqlx::query(
            r#"
            SELECT 
                COALESCE(SUM(amount) FILTER (WHERE status = 'Cleared'), 0) as available_balance,
                COALESCE(SUM(amount) FILTER (WHERE status = 'Pending'), 0) as pending_balance,
                COALESCE(SUM(amount) FILTER (WHERE status = 'Cleared'), 0) + 
                COALESCE(SUM(amount) FILTER (WHERE status = 'Pending'), 0) as total_balance,
                COALESCE(SUM(amount) FILTER (WHERE status = 'Failed'), 0) as failed_balance
            FROM supplier_ledger 
            WHERE supplier_id = $1
            "#
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to get ledger balances for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        let available: i64 = rows.get("available_balance");
        let pending: i64 = rows.get("pending_balance");
        let total: i64 = rows.get("total_balance");
        let failed: i64 = rows.get("failed_balance");

        Ok(serde_json::json!({
            "available": available,
            "pending": pending,
            "total": total,
            "failed": failed,
            "currency": "USD", // Should be configurable
        }))
    }

    pub async fn simulate_payout(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<Value, SupplierError> {
        let supplier = self.get(tx, id).await?;
        let balances = self.get_ledger_balances(tx, id).await?;
        
        let available = balances
            .get("available")
            .and_then(|v| v.as_i64())
            .unwrap_or(0) as f64;

        let fee_percent = supplier.platform_fee_percent;
        let fee = available * (fee_percent / 100.0);
        let net = available - fee;

        // Get payout rules if configured
        let payout_rules = supplier.metadata.get("payout_rules").cloned();

        Ok(serde_json::json!({
            "gross": available,
            "fee": fee,
            "fee_percent": fee_percent,
            "net": net,
            "currency": "USD",
            "payout_rules": payout_rules,
        }))
    }

    // ========================================================================
    // Inventory Operations
    // ========================================================================

    pub async fn sync_inventory(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        items: &Value,
    ) -> Result<Vec<SupplierInventory>, SupplierError> {
        let items_array = items.as_array()
            .ok_or_else(|| SupplierError::Validation("Items must be an array".to_string()))?;

        let mut updated_items = Vec::new();

        for item in items_array {
            let sku = item.get("sku")
                .and_then(|v| v.as_str())
                .ok_or_else(|| SupplierError::Validation("SKU is required".to_string()))?;

            let quantity = item.get("quantity")
                .and_then(|v| v.as_i64())
                .ok_or_else(|| SupplierError::Validation("Quantity is required".to_string()))?
                as i32;

            let product_name = item.get("product_name")
                .and_then(|v| v.as_str())
                .unwrap_or("Unknown Product");

            let price = item.get("price")
                .and_then(|v| v.as_i64())
                .unwrap_or(0);

            let currency = item.get("currency")
                .and_then(|v| v.as_str())
                .unwrap_or("USD");

            let attributes = item.get("attributes").cloned().unwrap_or_else(|| Value::Null);

            let inventory = sqlx::query_as::<_, SupplierInventory>(
                r#"
                INSERT INTO supplier_inventory (
                    supplier_id, sku, product_name, stock, reserved, price, currency, attributes, last_synced_at, created_at, updated_at
                ) VALUES ($1, $2, $3, $4, 0, $5, $6, $7, NOW(), NOW(), NOW())
                ON CONFLICT (supplier_id, sku) 
                DO UPDATE SET 
                    product_name = EXCLUDED.product_name,
                    stock = EXCLUDED.stock,
                    price = EXCLUDED.price,
                    currency = EXCLUDED.currency,
                    attributes = EXCLUDED.attributes,
                    last_synced_at = NOW(),
                    updated_at = NOW()
                RETURNING 
                    id, supplier_id, sku, product_name, stock, reserved, price, currency, attributes,
                    last_synced_at, created_at, updated_at
                "#
            )
            .bind(id)
            .bind(sku)
            .bind(product_name)
            .bind(quantity)
            .bind(price)
            .bind(currency)
            .bind(attributes)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e| {
                error!("Failed to sync inventory for {}: {}", id, e);
                SupplierError::Database(e.to_string())
            })?;

            updated_items.push(inventory);
        }

        info!("Inventory synced for supplier {}: {} items", id, updated_items.len());
        Ok(updated_items)
    }

    pub async fn get_inventory_health(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<Value, SupplierError> {
        let low_stock = sqlx::query(
            r#"
            SELECT sku, product_name, stock, price
            FROM supplier_inventory 
            WHERE supplier_id = $1 AND stock < 5
            ORDER BY stock ASC
            "#
        )
        .bind(id)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        let total_items: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM supplier_inventory WHERE supplier_id = $1
            "#
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .unwrap_or(0);

        let total_stock: i64 = sqlx::query_scalar(
            r#"
            SELECT COALESCE(SUM(stock), 0) FROM supplier_inventory WHERE supplier_id = $1
            "#
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .unwrap_or(0);

        let low_stock_list: Vec<String> = low_stock
            .iter()
            .map(|row| row.get::<String, _>("sku"))
            .collect();

        Ok(serde_json::json!({
            "total_items": total_items,
            "total_stock": total_stock,
            "low_stock_items": low_stock_list,
            "low_stock_count": low_stock_list.len(),
            "health_status": if low_stock_list.is_empty() { "Good" } else { "LowStock" },
        }))
    }

    // ========================================================================
    // Inventory Webhooks
    // ========================================================================

    pub async fn register_inventory_webhook(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        supplier_id: Uuid,
        url: &str,
        events: Vec<String>,
        secret: Option<&str>,
    ) -> Result<WebhookConfig, SupplierError> {
        let id = Uuid::new_v4();
        let secret_key = secret.unwrap_or(&uuid::Uuid::new_v4().to_string()).to_string();
        let now = Utc::now();

        let webhook = sqlx::query_as::<_, WebhookConfig>(
            r#"
            INSERT INTO webhook_configs (
                id, supplier_id, target_url, hmac_secret, events,
                retry_count, timeout_seconds, active, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, 3, 30, true, $6, $6)
            RETURNING 
                id, supplier_id, target_url, hmac_secret, events,
                retry_count, timeout_seconds, active, created_at, updated_at
            "#
        )
        .bind(id)
        .bind(supplier_id)
        .bind(url)
        .bind(&secret_key)
        .bind(&events)
        .bind(now)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to register inventory webhook for {}: {}", supplier_id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Inventory webhook registered for supplier: {}", supplier_id);
        Ok(webhook)
    }

    // ========================================================================
    // Region Operations
    // ========================================================================

    pub async fn enable_region(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        region: &Value,
    ) -> Result<SupplierZone, SupplierError> {
        let zone = sqlx::query_as::<_, SupplierZone>(
            r#"
            INSERT INTO supplier_zones (id, supplier_id, zone_config, enabled, created_at, updated_at)
            VALUES (gen_random_uuid(), $1, $2, true, NOW(), NOW())
            ON CONFLICT (supplier_id) 
            DO UPDATE SET 
                zone_config = EXCLUDED.zone_config,
                enabled = EXCLUDED.enabled,
                updated_at = NOW()
            RETURNING 
                id, supplier_id, zone_config, enabled, created_at, updated_at
            "#
        )
        .bind(id)
        .bind(region)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to enable region for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Region enabled for supplier: {}", id);
        Ok(zone)
    }

    // ========================================================================
    // Rental Policy Operations
    // ========================================================================

    pub async fn configure_rental_policies(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        policy: &Value,
    ) -> Result<RentalPolicy, SupplierError> {
        let rental_policy = sqlx::query_as::<_, RentalPolicy>(
            r#"
            INSERT INTO rental_policies (id, supplier_id, rules, created_at, updated_at)
            VALUES (gen_random_uuid(), $1, $2, NOW(), NOW())
            ON CONFLICT (supplier_id) 
            DO UPDATE SET 
                rules = EXCLUDED.rules,
                updated_at = NOW()
            RETURNING 
                id, supplier_id, rules, created_at, updated_at
            "#
        )
        .bind(id)
        .bind(policy)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to configure rental policies for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Rental policies configured for supplier: {}", id);
        Ok(rental_policy)
    }

    // ========================================================================
    // Dispute Operations
    // ========================================================================

    pub async fn open_dispute(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        dispute: &Value,
    ) -> Result<Uuid, SupplierError> {
        let dispute_id = Uuid::new_v4();
        let reason = dispute.get("reason")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown reason");

        let description = dispute.get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let amount = dispute.get("amount")
            .and_then(|v| v.as_i64())
            .unwrap_or(0);

        let currency = dispute.get("currency")
            .and_then(|v| v.as_str())
            .unwrap_or("USD");

        let transaction_id = dispute.get("transaction_id")
            .and_then(|v| v.as_str())
            .and_then(|s| Uuid::parse_str(s).ok())
            .ok_or_else(|| SupplierError::Validation("Invalid transaction_id".to_string()))?;

        let evidence = dispute.get("evidence").cloned().unwrap_or_else(|| Value::Null);

        sqlx::query(
            r#"
            INSERT INTO rental_disputes (
                id, supplier_id, transaction_id, amount, currency,
                reason, description, evidence, status, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, 'Open', NOW(), NOW())
            "#
        )
        .bind(dispute_id)
        .bind(id)
        .bind(transaction_id)
        .bind(amount)
        .bind(currency)
        .bind(reason)
        .bind(description)
        .bind(evidence)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to open dispute for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Dispute opened for supplier {}: {}", id, dispute_id);
        Ok(dispute_id)
    }

    pub async fn resolve_dispute(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        supplier_id: Uuid,
        dispute_id: Uuid,
        resolution: Option<&Value>,
    ) -> Result<(), SupplierError> {
        // Verify dispute belongs to supplier
        let exists: bool = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (SELECT 1 FROM rental_disputes WHERE id = $1 AND supplier_id = $2)
            "#
        )
        .bind(dispute_id)
        .bind(supplier_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        if !exists {
            return Err(SupplierError::NotFound(dispute_id));
        }

        sqlx::query(
            r#"
            UPDATE rental_disputes 
            SET status = 'Resolved',
                resolution = $1,
                resolved_at = NOW(),
                updated_at = NOW()
            WHERE id = $2 AND supplier_id = $3
            "#
        )
        .bind(resolution)
        .bind(dispute_id)
        .bind(supplier_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to resolve dispute {}: {}", dispute_id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Dispute resolved: {} for supplier {}", dispute_id, supplier_id);
        Ok(())
    }

    // ========================================================================
    // Webhook Operations
    // ========================================================================

    pub async fn register_webhook(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        url: &str,
        events: Vec<String>,
        secret: Option<&str>,
    ) -> Result<WebhookConfig, SupplierError> {
        let webhook_id = Uuid::new_v4();
        let secret_key = secret.unwrap_or(&uuid::Uuid::new_v4().to_string()).to_string();
        let now = Utc::now();

        let config = sqlx::query_as::<_, WebhookConfig>(
            r#"
            INSERT INTO webhook_configs (
                id, supplier_id, target_url, hmac_secret, events,
                retry_count, timeout_seconds, active, created_at, updated_at
            ) VALUES ($1, $2, $3, $4, $5, 3, 30, true, $6, $6)
            ON CONFLICT (supplier_id, target_url) 
            DO UPDATE SET 
                hmac_secret = EXCLUDED.hmac_secret,
                events = EXCLUDED.events,
                updated_at = NOW()
            RETURNING 
                id, supplier_id, target_url, hmac_secret, events,
                retry_count, timeout_seconds, active, created_at, updated_at
            "#
        )
        .bind(webhook_id)
        .bind(id)
        .bind(url)
        .bind(&secret_key)
        .bind(&events)
        .bind(now)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to register webhook for {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Webhook registered for supplier: {}", id);
        Ok(config)
    }

    pub async fn get_webhook_logs(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        limit: i64,
        offset: i64,
    ) -> Result<Value, SupplierError> {
        let deliveries = sqlx::query_as::<_, WebhookDelivery>(
            r#"
            SELECT 
                id, webhook_id, supplier_id, event_type, payload, status,
                attempts, response_code, error_message, created_at, last_attempt_at
            FROM webhook_deliveries 
            WHERE supplier_id = $1
            ORDER BY created_at DESC
            LIMIT $2 OFFSET $3
            "#
        )
        .bind(id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) FROM webhook_deliveries WHERE supplier_id = $1
            "#
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await
        .unwrap_or(0);

        Ok(serde_json::json!({
            "deliveries": deliveries,
            "pagination": {
                "total": total,
                "limit": limit,
                "offset": offset,
                "pages": (total as f64 / limit as f64).ceil() as i64,
            }
        }))
    }

    pub async fn retry_webhook(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        supplier_id: Uuid,
        log_id: Uuid,
    ) -> Result<(), SupplierError> {
        // Verify log belongs to supplier
        let exists: bool = sqlx::query_scalar::<_, bool>(
            r#"
            SELECT EXISTS (SELECT 1 FROM webhook_deliveries WHERE id = $1 AND supplier_id = $2)
            "#
        )
        .bind(log_id)
        .bind(supplier_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?;

        if !exists {
            return Err(SupplierError::NotFound(log_id));
        }

        sqlx::query(
            r#"
            UPDATE webhook_deliveries 
            SET status = 'Retrying',
                attempts = attempts + 1,
                last_attempt_at = NOW()
            WHERE id = $1 AND supplier_id = $2
            "#
        )
        .bind(log_id)
        .bind(supplier_id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to retry webhook {}: {}", log_id, e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Webhook retry requested: {} for supplier {}", log_id, supplier_id);
        Ok(())
    }

    // ========================================================================
    // Geospatial Search
    // ========================================================================

    pub async fn search_geospatial(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        latitude: f64,
        longitude: f64,
        radius_meters: f64,
        limit: i64,
        offset: i64,
        category: Option<&str>,
        min_rating: Option<f64>,
    ) -> Result<Value, SupplierError> {
        let mut query = String::from(
            r#"
            SELECT 
                id,
                legal_name as name,
                ST_Distance(
                    location::geography,
                    ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography
                ) as distance,
                metadata->>'category' as category,
                (metadata->>'rating')::float as rating,
                ST_X(location::geometry) as longitude,
                ST_Y(location::geometry) as latitude
            FROM suppliers
            WHERE 
                ST_DWithin(
                    location::geography,
                    ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography,
                    $3
                )
                AND deleted_at IS NULL
                AND kyc_status = 'Verified'
            "#
        );

        let mut params: Vec<sqlx::types::Json<Value>> = Vec::new();
        let mut idx = 4;

        if let Some(category) = category {
            query.push_str(&format!(" AND metadata->>'category' = ${}", idx));
            params.push(sqlx::types::Json(Value::String(category.to_string())));
            idx += 1;
        }

        if let Some(min_rating) = min_rating {
            query.push_str(&format!(" AND (metadata->>'rating')::float >= ${}", idx));
            params.push(sqlx::types::Json(Value::Number(serde_json::Number::from_f64(min_rating).unwrap())));
            idx += 1;
        }

        query.push_str(&format!(" ORDER BY distance LIMIT ${} OFFSET ${}", idx, idx + 1));
        params.push(sqlx::types::Json(Value::Number(serde_json::Number::from(limit))));
        params.push(sqlx::types::Json(Value::Number(serde_json::Number::from(offset))));

        // Build and execute query with parameters
        let mut query_builder = sqlx::query(&query);
        query_builder = query_builder.bind(longitude).bind(latitude).bind(radius_meters);
        for param in params {
            query_builder = query_builder.bind(param);
        }

        let rows = query_builder
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| {
                error!("Geospatial search failed: {}", e);
                SupplierError::Database(e.to_string())
            })?;

        let mut results = Vec::new();
        for row in rows {
            results.push(serde_json::json!({
                "supplier_id": row.get::<Uuid, _>("id"),
                "name": row.get::<String, _>("name"),
                "distance_meters": row.get::<f64, _>("distance"),
                "category": row.get::<String, _>("category"),
                "rating": row.get::<f64, _>("rating"),
                "location": {
                    "latitude": row.get::<f64, _>("latitude"),
                    "longitude": row.get::<f64, _>("longitude"),
                }
            }));
        }

        let total: i64 = sqlx::query_scalar(
            r#"
            SELECT COUNT(*) 
            FROM suppliers 
            WHERE 
                ST_DWithin(
                    location::geography,
                    ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography,
                    $3
                )
                AND deleted_at IS NULL
                AND kyc_status = 'Verified'
            "#
        )
        .bind(longitude)
        .bind(latitude)
        .bind(radius_meters)
        .fetch_one(&mut **tx)
        .await
        .unwrap_or(0);

        Ok(serde_json::json!({
            "results": results,
            "pagination": {
                "total": total,
                "limit": limit,
                "offset": offset,
                "pages": (total as f64 / limit as f64).ceil() as i64,
            },
            "search_params": {
                "latitude": latitude,
                "longitude": longitude,
                "radius_meters": radius_meters,
            }
        }))
    }

    // ========================================================================
    // Outbox Operations
    // ========================================================================

    pub async fn create_outbox_event(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        event_type: &str,
        payload: &Value,
    ) -> Result<Uuid, SupplierError> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO outbox_events (
                id, event_type, payload, status, retry_count, max_retries,
                created_at, scheduled_at
            ) VALUES ($1, $2, $3, 'Pending', 0, 5, $4, $4)
            "#
        )
        .bind(id)
        .bind(event_type)
        .bind(payload)
        .bind(now)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to create outbox event: {}", e);
            SupplierError::Database(e.to_string())
        })?;

        info!("Outbox event created: {} - {}", event_type, id);
        Ok(id)
    }

    pub async fn get_pending_outbox_events(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        limit: i64,
    ) -> Result<Vec<OutboxEvent>, SupplierError> {
        let events = sqlx::query_as::<_, OutboxEvent>(
            r#"
            SELECT 
                id, event_type, payload, status, retry_count, max_retries,
                error_message, created_at, scheduled_at, processed_at
            FROM outbox_events 
            WHERE status = 'Pending' 
                AND (scheduled_at IS NULL OR scheduled_at <= NOW())
            ORDER BY created_at ASC
            LIMIT $1
            FOR UPDATE SKIP LOCKED
            "#
        )
        .bind(limit)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to get pending outbox events: {}", e);
            SupplierError::Database(e.to_string())
        })?;

        Ok(events)
    }

    pub async fn mark_outbox_event_published(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
    ) -> Result<(), SupplierError> {
        sqlx::query(
            r#"
            UPDATE outbox_events 
            SET status = 'Published', processed_at = NOW()
            WHERE id = $1
            "#
        )
        .bind(id)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to mark outbox event as published {}: {}", id, e);
            SupplierError::Database(e.to_string())
        })?;

        Ok(())
    }

    pub async fn mark_outbox_event_failed(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: Uuid,
        error_message: &str,
    ) -> Result<(), SupplierError> {
        let updated: u64 = sqlx::query(
            r#"
            UPDATE outbox_events 
            SET 
                retry_count = retry_count + 1,
                status = CASE 
                    WHEN retry_count + 1 >= max_retries THEN 'Failed' 
                    ELSE 'Retrying' 
                END,
                error_message = $2,
                scheduled_at = NOW() + (2 ^ retry_count) * INTERVAL '1 second'
            WHERE id = $1
            "#
        )
        .bind(id)
        .bind(error_message)
        .execute(&mut **tx)
        .await
        .map_err(|e| SupplierError::Database(e.to_string()))?
        .rows_affected();

        if updated == 0 {
            return Err(SupplierError::NotFound(id));
        }

        Ok(())
    }

    pub async fn cleanup_old_outbox_events(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        older_than_days: i64,
    ) -> Result<u64, SupplierError> {
        let result = sqlx::query(
            r#"
            DELETE FROM outbox_events 
            WHERE status = 'Published' 
                AND processed_at < NOW() - ($1 || ' days')::INTERVAL
            "#
        )
        .bind(older_than_days)
        .execute(&mut **tx)
        .await
        .map_err(|e| {
            error!("Failed to cleanup old outbox events: {}", e);
            SupplierError::Database(e.to_string())
        })?;

        Ok(result.rows_affected())
    }
}



<<<<<<< HEAD

=======
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
