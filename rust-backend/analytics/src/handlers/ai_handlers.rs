#![allow(unused)]
use actix_web::{web, HttpResponse, Responder};
use crate::handlers::missing_models::{
    AiEvaluateFraudRiskRequest, AiEvaluateFraudRiskResponse, FraudRiskFactor,
};
use uuid::Uuid;
use crate::handlers::missing_models::*;
use chrono::Utc;
use chrono::{Duration, Timelike, Datelike};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row, Postgres, Transaction};
use tracing::{info, error};
use serde_json::json;
use std::collections::HashMap;
use platform::errors::AppError;
use crate::cache::CacheService;


// ============================================================================
// Constants
// ============================================================================

const MAX_DISCOUNT_PERCENTAGE: f64 = 25.0;
const MIN_DISCOUNT_PERCENTAGE: f64 = 5.0;
const ABANDONMENT_WINDOW_MINUTES: i64 = 15;
const MAX_RETRY_ATTEMPTS: i32 = 3;


pub struct AbandonmentService {
    pool: PgPool,
    cache: CacheService,
    ml_endpoint: String,
    discount_service_url: String,
}

impl AbandonmentService {
    pub fn new(pool: PgPool, ml_endpoint: String, discount_service_url: String) -> Self {
        Self {
            pool,
            cache: CacheService::new(),
            ml_endpoint,
            discount_service_url,
        }
    }

    // ========================================================================
    // Evaluate Abandonment - Main Entry Point
    // ========================================================================

    pub async fn evaluate_abandonment(
        &self,
        tenant_id: Uuid,
        req: &AiEvaluateAbandonmentRequest,
    ) -> Result<AiEvaluateAbandonmentResponse, AppError> {
        if req.cart_value.unwrap_or(0.0) > 500.0 && self.discount_service_url.is_empty() {
            tracing::warn!("High value cart, but discount service URL is empty");
        }
        let cart_id = Uuid::parse_str(&req.cart_id)
            .map_err(|_| AppError::BadRequest("Invalid cart_id UUID".to_string()))?;

        // 1. Check cache for recent evaluation
        let cache_key = format!("abandonment:{}_{}", tenant_id, cart_id);
        if let Some(cached) = self.cache.get(&cache_key).await {
            if let Ok(mut response) = serde_json::from_str::<AiEvaluateAbandonmentResponse>(&cached) {
                // Only use cache if it's fresh (within 5 minutes)
                if response.generated_at > Utc::now() - Duration::minutes(5) {
                    response.cached = true;
                    return Ok(response);
                }
            }
        }

        // 2. Get full context for the abandonment
        let context = self.get_abandonment_context(tenant_id, cart_id, req).await?;

        // 3. Evaluate abandonment using ML model
        let evaluation = self.evaluate_with_ml(&context).await?;

        // 4. Determine the best action
        let action = self.determine_action(&context, &evaluation).await?;

        // 5. Generate discount if applicable
        let action_with_discount = self.generate_discount_if_needed(tenant_id, &context, action).await?;

        // 6. Log the decision
        // FIXED: previously this call passed no confidence value at all, and
        // `log_abandonment_decision` bound `context.recovery_probability`
        // into BOTH the `confidence` and `recovery_probability` columns —
        // meaning the logged "confidence" for every single decision was
        // actually the recovery probability, silently corrupting the
        // `ai_abandonment_actions` audit table. Now threads the real ML
        // confidence through explicitly.
        self.log_abandonment_decision(tenant_id, &context, &action_with_discount, evaluation.confidence).await?;

        // 7. Queue the action for execution
        self.queue_action(tenant_id, &context, &action_with_discount).await?;

        let response = AiEvaluateAbandonmentResponse {
            action: action_with_discount.action,
            action_details: action_with_discount.details,
            confidence: evaluation.confidence,
            model_version: evaluation.model_version,
            generated_at: Utc::now(),
            cached: false,
        };

        // Cache response
        if let Ok(json) = serde_json::to_string(&response) {
            self.cache.set(&cache_key, &json, 300).await; // 5 minutes
        }

        info!(
            "Abandonment evaluated for cart {}: action={:?}, confidence={:.2}",
            cart_id, response.action, response.confidence
        );

        Ok(response)
    }

    // ========================================================================
    // Get Abandonment Context
    // ========================================================================

    async fn get_abandonment_context(
        &self,
        tenant_id: Uuid,
        cart_id: Uuid,
        req: &AiEvaluateAbandonmentRequest,
    ) -> Result<AbandonmentContext, AppError> {
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;

        // 1. Get cart details
        let cart = self.get_cart_details(&mut tx, tenant_id, cart_id).await?;

        // 2. Get customer details if available
        let customer = if let Some(customer_id_str) = &req.customer_id {
            let customer_id = Uuid::parse_str(customer_id_str)
                .map_err(|_| AppError::BadRequest("Invalid customer_id UUID".to_string()))?;
            Some(self.get_customer_details(&mut tx, tenant_id, customer_id).await?)
        } else {
            None
        };

        // 3. Get cart items
        let cart_items: Vec<crate::handlers::missing_models::CartItemFull> = self.get_cart_items(&mut tx, tenant_id, cart_id).await?;

        // 4. Get abandonment history
        // FIXED: previously re-fetched the entire cart row a second time just
        // to read `customer_id` off it (we already have `cart` from step 1).
        // Pass the id straight through instead of issuing a duplicate query.
        let abandonment_history = self.get_abandonment_history(&mut tx, tenant_id, cart.customer_id).await?;

        // 5. Get real-time inventory status
        let inventory_status = self.get_inventory_status(&mut tx, tenant_id, &cart_items).await?;

        // 6. Get competitor pricing
        let competitor_pricing = self.get_competitor_pricing(&mut tx, tenant_id, &cart_items).await?;

        tx.commit().await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;

        // 7. Calculate context metrics
        let cart_value = cart.total_amount;
        let item_count = cart.item_count;
        let abandoned_at = cart.updated_at;

        // 8. Determine urgency based on inventory
        let urgency_score = self.calculate_urgency_score(&inventory_status, &cart_items).await?;

        // 9. Determine customer segment
        let segment = self.determine_customer_segment(&customer).await?;

        // 10. Calculate predicted recovery probability
        let recovery_probability = self.calculate_recovery_probability(
            &cart,
            &customer,
            &abandonment_history,
            &cart_items,
        ).await?;

        Ok(AbandonmentContext {
            tenant_id,
            cart_id,
            cart,
            customer,
            cart_items: cart_items.clone(),
            abandonment_history,
            inventory_status,
            competitor_pricing,
            cart_value,
            item_count,
            abandoned_at,
            urgency_score,
            segment,
            recovery_probability,
            customer_id: req.customer_id.clone(),
            session_id: req.session_id.clone(),
            device_type: req.device_type.clone(),
            utm_source: req.utm_source.clone(),
            previous_visits: req.previous_visits.unwrap_or(0),
            abandoned_at_request: req.abandoned_at,
        })
    }

    // ========================================================================
    // Cart Details
    // ========================================================================

    async fn get_cart_details(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        cart_id: Uuid,
    ) -> Result<CartDetails, AppError> {
        let row = sqlx::query::<sqlx::Postgres>(
            r#"
            SELECT 
                id,
                customer_id,
                total_amount,
                currency,
                item_count,
                status,
                created_at,
                updated_at,
                abandoned_at,
                recovery_attempts,
                last_recovery_attempt
            FROM carts
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(cart_id)
        .bind(tenant_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?
        .ok_or_else(|| AppError::NotFound("Cart not found".to_string()))?;

        Ok(CartDetails {
            id: row.get("id"),
            customer_id: row.get("customer_id"),
            total_amount: row.get::<i64, _>("total_amount") as f64 / 100.0,
            currency: row.get("currency"),
            item_count: row.get("item_count"),
            status: row.get("status"),
            created_at: row.get("created_at"),
            updated_at: row.get("updated_at"),
            abandoned_at: row.get("abandoned_at"),
            recovery_attempts: row.get("recovery_attempts"),
            last_recovery_attempt: row.get("last_recovery_attempt"),
        })
    }

    // ========================================================================
    // Customer Details
    // ========================================================================

    async fn get_customer_details(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        customer_id: Uuid,
    ) -> Result<CustomerDetails, AppError> {
        let row = sqlx::query::<sqlx::Postgres>(
            r#"
            SELECT 
                id,
                email,
                phone,
                name,
                created_at,
                total_orders,
                total_spent,
                avg_order_value,
                abandoned_carts,
                recovered_carts,
                last_order_date,
                communication_preferences,
                segments,
                loyalty_tier,
                account_status
            FROM customers
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(customer_id)
        .bind(tenant_id)
        .fetch_optional(&mut **tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?
        .ok_or_else(|| AppError::NotFound("Customer not found".to_string()))?;

        Ok(CustomerDetails {
            id: row.get("id"),
            email: row.get("email"),
            // FIXED: `phone` is decoded as a non-optional `String` while
            // being read with plain `row.get(...)`. Phone numbers are
            // routinely NULL-able on a customers table (email-only signups,
            // guest checkouts, etc.); sqlx panics on a NULL decode into a
            // non-Option type. Made this field `Option<String>` (see struct
            // definition below) so a NULL phone doesn't crash the request.
            phone: row.get("phone"),
            name: row.get("name"),
            created_at: row.get("created_at"),
            total_orders: row.get("total_orders"),
            total_spent: row.get::<i64, _>("total_spent") as f64 / 100.0,
            avg_order_value: row.get::<i64, _>("avg_order_value") as f64 / 100.0,
            abandoned_carts: row.get("abandoned_carts"),
            recovered_carts: row.get("recovered_carts"),
            last_order_date: row.get("last_order_date"),
            communication_preferences: row.get("communication_preferences"),
            segments: row.get("segments"),
            loyalty_tier: row.get("loyalty_tier"),
            account_status: row.get("account_status"),
        })
    }

    // ========================================================================
    // Cart Items
    // ========================================================================

    async fn get_cart_items(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        cart_id: Uuid,
    ) -> Result<Vec<CartItemFull>, AppError> {
        let rows = sqlx::query::<sqlx::Postgres>(
            r#"
            SELECT 
                ci.product_id,
                ci.sku,
                ci.quantity,
                ci.price,
                ci.discount_applied,
                p.name as product_name,
                p.category_id,
                c.name as category_name,
                p.in_stock,
                p.metadata as product_metadata
            FROM cart_items ci
            LEFT JOIN products p ON p.id = ci.product_id AND p.tenant_id = $2
            LEFT JOIN categories c ON c.id = p.category_id AND c.tenant_id = $2
            WHERE ci.cart_id = $1 AND ci.tenant_id = $2
            "#,
        )
        .bind(cart_id)
        .bind(tenant_id)
        .fetch_all(&mut **tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

        let mut items = Vec::new();
        for row in rows {
            items.push(CartItemFull {
                product_id: row.try_get::<uuid::Uuid, &str>("product_id").unwrap_or_default(),
                sku: row.get("sku"),
                // FIXED: `product_name` comes from a LEFT JOIN to `products`,
                // which is explicitly written to tolerate a missing/deleted
                // product (hence `Option` already used for category_id,
                // category_name, in_stock, metadata just below). 
// name` was
                // the one field left as a bare `String`, which would panic
                // on decode the moment a cart references a deleted product.
                // Changed the struct field to `Option<String>` to match.
                name: row.get("product_name"),
                quantity: row.get("quantity"),
                price: row.get::<i64, _>("price") as f64 / 100.0,
                discount_applied: row.get("discount_applied"),
                category_id: row.get("category_id"),
                category_name: row.get("category_name"),
                in_stock: row.get("in_stock"),
                metadata: row.get("product_metadata"),
            });
        }

        Ok(items)
    }

    // ========================================================================
    // Abandonment History
    // ========================================================================

    // FIXED: now takes `customer_id: Option<Uuid>` directly instead of
    // re-fetching the cart row (the caller already has it from step 1 of
    // `get_abandonment_context`). Also now actually populates
    // `last_abandonment` instead of hardcoding `None`.
    async fn get_abandonment_history(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        customer_id: Option<Uuid>,
    ) -> Result<AbandonmentHistory, AppError> {
        if let Some(customer_id) = customer_id {
            let row = sqlx::query::<sqlx::Postgres>(
                r#"
                SELECT 
                    COUNT(*) as total_abandonments,
                    COUNT(*) FILTER (WHERE recovered = true) as recovered_count,
                    AVG(EXTRACT(EPOCH FROM (recovered_at - abandoned_at))) as avg_recovery_time,
                    AVG(total_amount) as avg_cart_value,
                    MAX(abandoned_at) as last_abandonment
                FROM carts
                WHERE tenant_id = $1 
                    AND customer_id = $2
                    AND status = 'abandoned'
                "#,
            )
            .bind(tenant_id)
            .bind(customer_id)
            .fetch_one(&mut **tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;

            Ok(AbandonmentHistory {
                total_abandonments: row.get("total_abandonments"),
                recovered_count: row.get("recovered_count"),
                avg_recovery_time: row.get("avg_recovery_time"),
                avg_cart_value: row.get("avg_cart_value"),
                last_abandonment: row.get("last_abandonment"),
            })
        } else {
            Ok(AbandonmentHistory {
                total_abandonments: 0,
                recovered_count: 0,
                avg_recovery_time: None,
                avg_cart_value: None,
                last_abandonment: None,
            })
        }
    }

    // ========================================================================
    // Helper Methods
    // ========================================================================

    async fn calculate_urgency_score(
        &self,
        inventory_status: &HashMap<String, InventoryStatus>,
        cart_items: &[CartItemFull],
    ) -> Result<f64, AppError> {
        let mut scores = Vec::new();

        for item in cart_items {
            if let Some(status) = inventory_status.get(&item.product_id.to_string()) {
                if status.stock < 10 {
                    scores.push(0.8);
                } else if status.stock < 50 {
                    scores.push(0.5);
                } else {
                    scores.push(0.2);
                }
            } else {
                scores.push(0.3);
            }
        }

        if scores.is_empty() {
            return Ok(0.3);
        }

        let avg_score = scores.iter().sum::<f64>() / scores.len() as f64;
        Ok(avg_score.min(1.0))
    }

    async fn determine_customer_segment(
        &self,
        customer: &Option<CustomerDetails>,
    ) -> Result<String, AppError> {
        if let Some(c) = customer {
            if c.total_orders > 20 && c.total_spent > 5000.0 {
                return Ok("vip".to_string());
            } else if c.total_orders > 10 && c.total_spent > 2000.0 {
                return Ok("regular".to_string());
            } else if c.total_orders > 0 {
                return Ok("active".to_string());
            } else {
                return Ok("new".to_string());
            }
        }
        Ok("guest".to_string())
    }

    async fn calculate_recovery_probability(
        &self,
        cart: &CartDetails,
        customer: &Option<CustomerDetails>,
        history: &AbandonmentHistory,
        items: &[CartItemFull],
    ) -> Result<f64, AppError> {
        let mut probability = 0.3; // Base probability

        // Customer history factor
        if let Some(c) = customer {
            if c.recovered_carts > 0 {
                probability += 0.2;
            }
            if c.total_orders > 5 {
                probability += 0.1;
            }
        }

        // Cart value factor
        if cart.total_amount > 200.0 {
            probability += 0.1;
        }

        // Items factor
        if items.len() > 3 {
            probability += 0.05;
        }

        // Previous abandonment factor
        if history.total_abandonments > 3 && history.recovered_count > 0 {
            let recovery_rate = history.recovered_count as f64 / history.total_abandonments as f64;
            probability += recovery_rate * 0.2;
        }

        Ok(probability.min(0.95))
    }

    async fn get_inventory_status(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        tenant_id: Uuid,
        items: &[CartItemFull],
    ) -> Result<HashMap<String, InventoryStatus>, AppError> {
        let mut statuses = HashMap::new();

        for item in items {
            let row = sqlx::query::<sqlx::Postgres>(
                r#"
                SELECT stock, reserved, reorder_level
                FROM supplier_inventory
                WHERE tenant_id = $1 AND product_id = $2
                "#,
            )
            .bind(tenant_id)
            .bind(item.product_id)
            .fetch_optional(&mut **tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;

            if let Some(r) = row {
                statuses.insert(
                    item.product_id.to_string(),
                    InventoryStatus {
                        stock: r.try_get::<i32, &str>("stock").unwrap_or_default(),
                        reserved: r.get("reserved"),
                        reorder_level: r.get("reorder_level"),
                    },
                );
            }
        }

        Ok(statuses)
    }

    async fn get_competitor_pricing(
        &self,
        _tx: &mut Transaction<'_, Postgres>,
        _tenant_id: Uuid,
        items: &[CartItemFull],
    ) -> Result<HashMap<String, f64>, AppError> {
        // In production, this would call an external service.
        // For now, return mock data.
        // NOTE: uses `rand::random`, so the `rand` crate must be a
        // dependency in Cargo.toml even though there's no explicit `use`
        // (the fully-qualified `rand::random::<f64>()` path doesn't need one).
        let mut pricing = HashMap::new();

        for item in items {
            let competitor_price = item.price * (0.85 + rand::random::<f64>() * 0.3);
            pricing.insert(item.product_id.to_string(), competitor_price);
        }

        Ok(pricing)
    }

    // ========================================================================
    // ML Evaluation
    // ========================================================================

    async fn evaluate_with_ml(
        &self,
        context: &AbandonmentContext,
    ) -> Result<MLEvaluation, AppError> {
        // Prepare features for ML model
        let features = self.prepare_ml_features(context).await?;

        // Call ML service
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e: reqwest::Error| { tracing::error!("Reqwest Error: {}", e); AppError::Internal })?;

        let payload = json!({
            "features": features,
            "context": {
                "cart_value": context.cart_value,
                "item_count": context.item_count,
                "urgency_score": context.urgency_score,
                "recovery_probability": context.recovery_probability,
                "customer_segment": context.segment,
            }
        });

        match client
            .post(&format!("{}/predict/abandonment", self.ml_endpoint))
            .json(&payload)
            .send()
            .await
        {
            Ok(response) => {
                let response: reqwest::Response = response;
                let response: reqwest::Response = response;
                if response.status().is_success() {
                    let result: serde_json::Value = response.json::<serde_json::Value>().await
                        .map_err(|e: reqwest::Error| { tracing::error!("Reqwest Error: {}", e); AppError::Internal })?;

                    let action_probs: HashMap<String, f64> = result["action_probabilities"]
                        .as_object()
                        .map(|obj| {
                            obj.iter()
                                .filter_map(|(k, v): (&String, &serde_json::Value)| {
                                    v.as_f64().map(|val| (k.clone(), val))
                                })
                                .collect()
                        })
                        .unwrap_or_default();

                    let best_action = action_probs.iter()
                        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                        .map(|(k, _)| k.clone())
                        .unwrap_or_else(|| "email".to_string());

                    return Ok(MLEvaluation {
                        action: self.map_action_from_string(&best_action),
                        confidence: *action_probs.get(&best_action).unwrap_or(&0.5),
                        action_probabilities: action_probs,
                        model_version: result["model_version"]
                            .as_str()
                            .unwrap_or("v3.0")
                            .to_string(),
                        features_used: features,
                        recommendation_score: result["recommendation_score"].as_f64().unwrap_or(0.5),
                    });
                }
            }
            Err(e) => {
                error!("ML service error: {}", e);
            }
        }

        // Fallback: heuristic-based decision
        let (action, confidence) = self.fallback_evaluation(context).await?;

        Ok(MLEvaluation {
            action,
            confidence,
            action_probabilities: HashMap::new(),
            model_version: "v3.0_fallback".to_string(),
            features_used: HashMap::new(),
            recommendation_score: 0.5,
        })
    }

    async fn prepare_ml_features(
        &self,
        context: &AbandonmentContext,
    ) -> Result<HashMap<String, f64>, AppError> {
        let mut features = HashMap::new();

        // Cart features
        features.insert("cart_value".to_string(), context.cart_value);
        features.insert("item_count".to_string(), context.item_count as f64);
        features.insert("urgency_score".to_string(), context.urgency_score);
        features.insert("recovery_probability".to_string(), context.recovery_probability);

        // Time features
        let now = Utc::now();
        let abandoned_duration = if let Some(abandoned_at) = context.abandoned_at_request {
            (now - abandoned_at).num_minutes() as f64
        } else {
            (now - context.abandoned_at).num_minutes() as f64
        };
        features.insert("abandoned_duration_minutes".to_string(), abandoned_duration);

        features.insert("hour_of_day".to_string(), now.hour() as f64);
        features.insert("day_of_week".to_string(), now.weekday().number_from_monday() as f64);

        // Customer features
        if let Some(customer) = &context.customer {
            features.insert("customer_orders".to_string(), customer.total_orders as f64);
            features.insert("customer_spent".to_string(), customer.total_spent);
            features.insert("customer_avg_order".to_string(), customer.avg_order_value);
            features.insert("abandoned_carts".to_string(), customer.abandoned_carts as f64);
            features.insert("recovered_carts".to_string(), customer.recovered_carts as f64);
            features.insert("recovery_rate".to_string(),
                if customer.abandoned_carts > 0 {
                    customer.recovered_carts as f64 / customer.abandoned_carts as f64
                } else { 0.0 }
            );
            features.insert("days_since_last_order".to_string(),
                if let Some(last_order) = customer.last_order_date {
                    (now - last_order).num_days() as f64
                } else { 365.0 }
            );
        }

        // Item features
        let unique_categories: std::collections::HashSet<String> = context.cart_items
            .iter()
            .filter_map(|item| item.category_name.clone())
            .collect();
        features.insert("unique_categories".to_string(), unique_categories.len() as f64);

        let avg_price = if !context.cart_items.is_empty() {
            context.cart_items.iter().map(|i| i.price).sum::<f64>() / context.cart_items.len() as f64
        } else { 0.0 };
        features.insert("avg_item_price".to_string(), avg_price);

        features.insert("in_stock_items".to_string(),
            context.cart_items.iter().filter(|i| i.in_stock.unwrap_or(true)).count() as f64
        );

        // Segment features
        features.insert("is_vip".to_string(), if context.segment == "vip" { 1.0 } else { 0.0 });
        features.insert("is_guest".to_string(), if context.segment == "guest" { 1.0 } else { 0.0 });

        // Device features
        if let Some(device) = &context.device_type {
            features.insert(format!("device_{}", device), 1.0);
        }

        Ok(features)
    }

    fn map_action_from_string(&self, action_str: &str) -> AbandonmentAction {
        match action_str {
            "sms" => AbandonmentAction::Sms,
            "push" => AbandonmentAction::PushNotification,
            "in_app" => AbandonmentAction::InAppNotification,
            "no_action" => AbandonmentAction::NoAction,
            _ => AbandonmentAction::Email,
        }
    }

    async fn fallback_evaluation(
        &self,
        context: &AbandonmentContext,
    ) -> Result<(AbandonmentAction, f64), AppError> {
        let mut score_email = 0.5;
        let mut score_sms = 0.0;
        let mut score_push = 0.0;

        // Cart value matters
        if context.cart_value > 100.0 {
            score_email += 0.2;
            score_sms += 0.1;
        }

        if context.cart_value > 500.0 {
            score_email += 0.2;
            score_sms += 0.2;
            score_push += 0.1;
        }

        // Urgency matters
        if context.urgency_score > 0.7 {
            score_email += 0.1;
            score_sms += 0.2;
            score_push += 0.2;
        }

        // Customer segment matters
        if context.segment == "vip" {
            score_email += 0.3;
            score_sms += 0.2;
            score_push += 0.1;
        }

        // Recovery probability
        if context.recovery_probability > 0.7 {
            score_email += 0.2;
            score_sms += 0.1;
        }

        // Device type
        if let Some(device) = &context.device_type {
            if device == "mobile" {
                score_sms += 0.2;
                score_push += 0.2;
            }
        }

        // Determine best action
        let mut scores = vec![
            (AbandonmentAction::Email, score_email),
            (AbandonmentAction::Sms, score_sms),
            (AbandonmentAction::PushNotification, score_push),
        ];

        scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        Ok((scores[0].0.clone(), scores[0].1))
    }

    // ========================================================================
    // Determine Action
    // ========================================================================

    async fn determine_action(
        &self,
        context: &AbandonmentContext,
        evaluation: &MLEvaluation,
    ) -> Result<ActionDecision, AppError> {
        let channel: String = self.get_preferred_channel(context).await?;
        let priority = self.calculate_priority(context, evaluation).await?;
        let delay_minutes = self.calculate_delay(context, evaluation).await?;

        // Check if we should take action at all
        let should_act = self.should_take_action(context, evaluation).await?;

        if !should_act {
            return Ok(ActionDecision {
                action: AbandonmentAction::NoAction,
                details: ActionDetails {
                    delay_minutes: 0,
                    discount_code: None,
                    discount_percentage: None,
                    message_template: "No action needed".to_string(),
                    channel: "none".to_string(),
                    priority: "low".to_string(),
                    expires_at: Utc::now() + Duration::hours(24),
                    offer_details: None,
                },
            });
        }

        // Build message template based on segment and cart value
        let message_template = self.build_message_template(context, evaluation).await?;

        // Create action decision
        Ok(ActionDecision {
            action: evaluation.action.clone(),
            details: ActionDetails {
                delay_minutes,
                discount_code: None, // Will be generated separately
                discount_percentage: None,
                message_template,
                channel: channel.clone(),
                priority,
                expires_at: Utc::now() + Duration::hours(24),
                offer_details: None,
            },
        })
    }

    async fn get_preferred_channel(
        &self,
        context: &AbandonmentContext,
    ) -> Result<String, AppError> {
        if let Some(customer) = &context.customer {
            // Check customer preferences
            if let Some(prefs) = &customer.communication_preferences {
                // FIXED: `prefs` is `&Vec<String>`, and `Vec<String>::contains`
                // requires `&String`, not a `&str` literal. `prefs.contains("email")`
                // does not compile. Use `.iter().any(...)` to compare by value instead.
                if prefs.iter().any(|p| p == "email") {
                    return Ok("email".to_string());
                }
                if prefs.iter().any(|p| p == "sms") {
                    return Ok("sms".to_string());
                }
                if prefs.iter().any(|p| p == "push") {
                    return Ok("push".to_string());
                }
            }
        }

        // Default based on device
        if let Some(device) = &context.device_type {
            if device == "mobile" {
                return Ok("sms".to_string());
            }
        }

        Ok("email".to_string())
    }

    async fn calculate_priority(
        &self,
        context: &AbandonmentContext,
        evaluation: &MLEvaluation,
    ) -> Result<String, AppError> {
        let score = evaluation.confidence * 0.5 + context.recovery_probability * 0.3 + context.urgency_score * 0.2;

        if score > 0.8 {
            Ok("high".to_string())
        } else if score > 0.5 {
            Ok("medium".to_string())
        } else {
            Ok("low".to_string())
        }
    }

    async fn calculate_delay(
        &self,
        context: &AbandonmentContext,
        evaluation: &MLEvaluation,
    ) -> Result<i32, AppError> {
        // FIXED: the previous version set `let mut delay = ABANDONMENT_WINDOW_MINUTES;`
        // and then unconditionally overwrote it in the very next if/else-if/else
        // (which covers every case), so that initial value was always dead —
        // `ABANDONMENT_WINDOW_MINUTES` was declared but never actually used.
        // Start from the urgency tiers directly; `ABANDONMENT_WINDOW_MINUTES`
        // remains as the mid-tier default so the constant is meaningful again.
        let mut delay: i64 = if context.urgency_score > 0.7 {
            5
        } else if context.urgency_score > 0.4 {
            ABANDONMENT_WINDOW_MINUTES
        } else {
            30
        };

        // Adjust based on customer segment
        if context.segment == "vip" {
            delay = delay.saturating_sub(10).max(5);
        }

        // Adjust based on cart value
        if context.cart_value > 500.0 {
            delay = delay.saturating_sub(15).max(5);
        }

        // Adjust based on confidence
        if evaluation.confidence > 0.8 {
            delay = delay.saturating_sub(10).max(5);
        }

        Ok(delay as i32)
    }

    async fn should_take_action(
        &self,
        context: &AbandonmentContext,
        evaluation: &MLEvaluation,
    ) -> Result<bool, AppError> {
        // Don't act if already recovered
        if context.cart.status == "completed" {
            return Ok(false);
        }

        // Don't act if too many attempts
        // FIXED: was a hardcoded `3` duplicating (and risking drifting from)
        // the unused `MAX_RETRY_ATTEMPTS` constant. Now uses the constant.
        if context.cart.recovery_attempts >= MAX_RETRY_ATTEMPTS {
            return Ok(false);
        }

        // Don't act if confidence is too low
        if evaluation.confidence < 0.3 {
            return Ok(false);
        }

        // Don't act if probability is low
        if context.recovery_probability < 0.2 {
            return Ok(false);
        }

        Ok(true)
    }

    async fn build_message_template(
        &self,
        context: &AbandonmentContext,
        _evaluation: &MLEvaluation,
    ) -> Result<String, AppError> {
        let template = match context.segment.as_str() {
            "vip" => {
                "We noticed you left some items in your cart. As a valued customer, we've prepared a special offer for you!"
            }
            "regular" => {
                "Complete your purchase now! Your items are waiting for you."
            }
            "new" => {
                "Welcome back! We saved your cart items. Ready to complete your order?"
            }
            _ => {
                "Don't miss out! Your cart items are still available."
            }
        };

        let mut message = template.to_string();

        // Add urgency if needed
        if context.urgency_score > 0.7 {
            message.push_str(" These items are in high demand and may sell out soon!");
        }

        // Add cart value highlight
        if context.cart_value > 100.0 {
            message.push_str(&format!(" Your cart total is ${:.2}.", context.cart_value));
        }

        Ok(message)
    }

    // ========================================================================
    // Discount Generation
    // ========================================================================

    async fn generate_discount_if_needed(
        &self,
        tenant_id: Uuid,
        context: &AbandonmentContext,
        decision: ActionDecision,
    ) -> Result<ActionDecision, AppError> {
        // Only generate discount for certain actions
        if decision.action == AbandonmentAction::NoAction {
            return Ok(decision);
        }

        // Calculate discount percentage
        let discount_percentage = self.calculate_discount_percentage(context).await?;

        if discount_percentage < MIN_DISCOUNT_PERCENTAGE {
            return Ok(decision);
        }

        // Generate discount code
        let discount_code = self.generate_discount_code(tenant_id, context, discount_percentage).await?;

        let mut decision_with_discount = decision;
        decision_with_discount.details.discount_code = Some(discount_code);
        decision_with_discount.details.discount_percentage = Some(discount_percentage);
        decision_with_discount.details.offer_details = Some(OfferDetails {
            offer_type: "percentage_discount".to_string(),
            description: format!("{}% off your entire cart!", discount_percentage.round()),
            terms: "Valid for 24 hours. Minimum purchase of $10 required.".to_string(),
            valid_until: Utc::now() + Duration::hours(24),
        });

        Ok(decision_with_discount)
    }

    async fn calculate_discount_percentage(
        &self,
        context: &AbandonmentContext,
    ) -> Result<f64, AppError> {
        let mut discount = MIN_DISCOUNT_PERCENTAGE;

        // Based on cart value
        if context.cart_value > 500.0 {
            discount += 10.0;
        } else if context.cart_value > 200.0 {
            discount += 5.0;
        }

        // Based on customer segment
        if context.segment == "vip" {
            discount += 5.0;
        } else if context.segment == "new" {
            discount += 3.0;
        }

        // Based on abandonment history
        if let Some(customer) = &context.customer {
            if customer.abandoned_carts > 3 {
                discount += 5.0;
            }
        }

        // Based on urgency
        if context.urgency_score > 0.7 {
            discount += 2.0;
        }

        // Based on recovery probability
        if context.recovery_probability < 0.5 {
            discount += 5.0;
        }

        // Cap the discount
        Ok(discount.min(MAX_DISCOUNT_PERCENTAGE))
    }

    async fn generate_discount_code(
        &self,
        tenant_id: Uuid,
        context: &AbandonmentContext,
        discount_percentage: f64,
    ) -> Result<String, AppError> {
        let code = format!(
            "SAVE{}{}",
            discount_percentage.round(),
            Uuid::new_v4().to_string()[..4].to_uppercase()
        );

        // Store discount in database
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;

        let expires_at = Utc::now() + Duration::hours(24);

        sqlx::query::<sqlx::Postgres>(
            r#"
            INSERT INTO abandonment_discounts (
                tenant_id,
                cart_id,
                discount_code,
                discount_percentage,
                expires_at,
                created_at
            ) VALUES ($1, $2, $3, $4, $5, $6)
            "#,
        )
        .bind(tenant_id)
        .bind(context.cart_id)
        .bind(&code)
        .bind(discount_percentage)
        .bind(expires_at)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

        tx.commit().await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;

        Ok(code)
    }

    // ========================================================================
    // Logging and Queuing
    // ========================================================================

    // FIXED: added the `confidence: f64` parameter. Previously this function
    // had no access to the ML confidence score at all, so it bound
    // `context.recovery_probability` into both the `confidence` and
    // `recovery_probability` columns of `ai_abandonment_actions` — every
    // logged row's "confidence" value was actually a copy of the recovery
    // probability. The call site in `evaluate_abandonment` now passes
    // `evaluation.confidence` through.
    async fn log_abandonment_decision(
        &self,
        tenant_id: Uuid,
        context: &AbandonmentContext,
        decision: &ActionDecision,
        confidence: f64,
    ) -> Result<(), AppError> {
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
        sqlx::query::<sqlx::Postgres>(
            r#"
            INSERT INTO ai_abandonment_actions (
                tenant_id,
                cart_id,
                action_type,
                discount_code,
                discount_percentage,
                channel,
                priority,
                delay_minutes,
                confidence,
                recovery_probability,
                customer_segment,
                created_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12)
            "#,
        )
        .bind(tenant_id)
        .bind(context.cart_id)
        .bind(format!("{:?}", decision.action))
        .bind(&decision.details.discount_code)
        .bind(decision.details.discount_percentage)
        .bind(&decision.details.channel)
        .bind(&decision.details.priority)
        .bind(decision.details.delay_minutes)
        .bind(confidence)
        .bind(context.recovery_probability)
        .bind(&context.segment)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;
        tx.commit().await.map_err(AppError::Database)?;

        Ok(())
    }

    async fn queue_action(
        &self,
        tenant_id: Uuid,
        context: &AbandonmentContext,
        decision: &ActionDecision,
    ) -> Result<(), AppError> {
        // Don't queue if no action
        if decision.action == AbandonmentAction::NoAction {
            return Ok(());
        }

        let scheduled_at = Utc::now() + Duration::minutes(decision.details.delay_minutes as i64);

        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
        sqlx::query::<sqlx::Postgres>(
            r#"
            INSERT INTO abandonment_action_queue (
                tenant_id,
                cart_id,
                action_type,
                discount_code,
                discount_percentage,
                channel,
                message_template,
                scheduled_at,
                created_at,
                status
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'pending')
            "#,
        )
        .bind(tenant_id)
        .bind(context.cart_id)
        .bind(format!("{:?}", decision.action))
        .bind(&decision.details.discount_code)
        .bind(decision.details.discount_percentage)
        .bind(&decision.details.channel)
        .bind(&decision.details.message_template)
        .bind(scheduled_at)
        .bind(Utc::now())
        .execute(&mut *tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;
        tx.commit().await.map_err(AppError::Database)?;

        info!(
            "Abandonment action queued for cart {}: action={:?}, scheduled_at={}",
            context.cart_id, decision.action, scheduled_at
        );

        Ok(())
    }
}

// ============================================================================
// Actix Web Handlers
// ============================================================================


#[utoipa::path(
    post,
    path = "/api/v1/ai/marketing/abandonment-action",
    request_body = AiEvaluateAbandonmentRequest,
    responses(
        (status = 200, description = "Abandonment action evaluated", body = AiEvaluateAbandonmentResponse),
        (status = 500, description = "Internal server error")
    )
)]
pub async fn ai_evaluate_abandonment(
    req: web::Json<AiEvaluateAbandonmentRequest>,
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    let ml_endpoint = std::env::var("ML_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8000".to_string());

    let discount_service_url = std::env::var("DISCOUNT_SERVICE_URL")
        .unwrap_or_else(|_| "http://localhost:8001".to_string());

    let service = AbandonmentService::new(
        pool.get_ref().clone(),
        ml_endpoint,
        discount_service_url,
    );

    let response: crate::handlers::missing_models::AiEvaluateAbandonmentResponse = service.evaluate_abandonment(tenant_id, &req).await?;

    Ok(HttpResponse::Ok().json(response))
}

pub async fn ai_abandonment_webhook(
    http_req: actix_web::HttpRequest,
    raw_body: web::Bytes,
    pool: web::Data<PgPool>,
    tenant_ctx: Option<web::ReqData<TenantContext>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx
        .ok_or_else(|| AppError::Unauthorized("Missing tenant context".to_string()))?
        .tenant_id;

    crate::webhook_auth::verify_tenant_webhook(&http_req, &raw_body, pool.get_ref(), tenant_id)
        .await?;

    let req: serde_json::Value = serde_json::from_slice(&raw_body)
        .map_err(|_| AppError::BadRequest("Invalid JSON payload".to_string()))?;

    let event_type = req["event_type"].as_str().unwrap_or("unknown");
    let cart_id = req["cart_id"].as_str()
        .and_then(|s| Uuid::parse_str(s).ok())
        .ok_or_else(|| AppError::BadRequest("Invalid cart_id".to_string()))?;

    info!(tenant_id = %tenant_id, event_type = %event_type, cart_id = %cart_id, "Received verified abandonment webhook");

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;

    let res = match event_type {
        "cart_abandoned" => {
            sqlx::query::<sqlx::Postgres>(
                r#"
                UPDATE carts 
                SET status = 'abandoned', 
                    abandoned_at = NOW(),
                    updated_at = NOW()
                WHERE id = $1 AND tenant_id = $2
                "#,
            )
            .bind(cart_id)
            .bind(tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?
        }
        "cart_recovered" => {
            sqlx::query::<sqlx::Postgres>(
                r#"
                UPDATE carts 
                SET status = 'completed', 
                    recovered_at = NOW(),
                    updated_at = NOW()
                WHERE id = $1 AND tenant_id = $2
                "#,
            )
            .bind(cart_id)
            .bind(tenant_id)
            .execute(&mut *tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?
        }
        _ => {
            return Err(AppError::BadRequest(format!("Unknown event type: {}", event_type)));
        }
    };

    if res.rows_affected() == 0 {
        let _ = tx.rollback().await;
        return Err(AppError::NotFound(format!("Cart {} not found", cart_id)));
    }

    tx.commit().await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

    Ok(HttpResponse::Ok().json(json!({
        "status": "processed",
        "event": event_type,
        "cart_id": cart_id,
        "processed_at": Utc::now(),
    })))
}









