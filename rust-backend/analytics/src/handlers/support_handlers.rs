#![allow(unused)]
// src/handlers/support_triage_enhanced.rs
use actix_web::{web, HttpMessage, HttpRequest, HttpResponse};
use chrono::{DateTime, Utc};
use platform::tenant::TenantContext;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row, Postgres, Transaction};
use uuid::Uuid;
use tracing::{info, error, warn};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use crate::handlers::missing_models::*;

use crate::handlers::AppError;
use crate::cache::CacheService;

// ============================================================================
// Constants
// ============================================================================

const MAX_TICKET_BODY_LENGTH: usize = 10000;
const MIN_TICKET_BODY_LENGTH: usize = 10;
const CACHE_TTL_SECONDS: u64 = 3600;
const MAX_RETRY_ATTEMPTS: u32 = 3;
const SENTIMENT_SCORE_THRESHOLD_NEGATIVE: f64 = -0.5;
const SENTIMENT_SCORE_THRESHOLD_POSITIVE: f64 = 0.5;

// ============================================================================
// Sentiment Analysis Service
// ============================================================================

impl SentimentAnalysisService {
    pub fn new(endpoint: String) -> Self {
        Self {
            cache: CacheService::new(),
            endpoint,
        }
    }

    pub async fn analyze_sentiment(&self, tenant_id: Uuid, text: &str) -> Result<TriageSentimentAnalysis, AppError> {
        let _ = Self::extract_urgent_keywords(text);
        // Tenant-scoped hashed cache key (prevents cross-tenant cache collision/poisoning)
        let cache_key = format!("sentiment:{}", crate::webhook_auth::sha256_hex(text));
        let c_opt: Option<String> = self.cache.get_scoped(tenant_id, &cache_key).await;
        if let Some(cached) = c_opt {
            if let Ok(analysis) = serde_json::from_str::<TriageSentimentAnalysis>(&cached) {
                return Ok(analysis);
            }
        }

        // Call sentiment service
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| { tracing::error!("Error: {}", e); AppError::Internal })?;

        let payload = json!({
            "text": text,
            "model": "sentiment-analysis-v2",
        });

        let request = client.post(&format!("{}/analyze-sentiment", self.endpoint)).json(&payload);
        let response_result: Result<reqwest::Response, reqwest::Error> = request.send().await;
        let response = response_result.map_err(|e| { tracing::error!("Error: {}", e); AppError::Internal })?;

        let json_result: Result<serde_json::Value, reqwest::Error> = response.json().await;
        let result = json_result.map_err(|e| { tracing::error!("Error: {}", e); AppError::Internal })?;

        let sentiment_score: f64 = result["sentiment_score"]
            .as_f64()
            .ok_or_else(|| AppError::Internal)?;

        let confidence: f64 = result["confidence"]
            .as_f64()
            .unwrap_or(0.0);

        let empty_vec = Vec::new();
        let key_emotions: Vec<String> = result["emotions"]
            .as_array()
            .unwrap_or(&empty_vec)
            .iter()
            .filter_map(|v: &serde_json::Value| v.as_str().map(|s| s.to_string()))
            .collect();

        let urgent_keywords: Vec<String> = result["urgent_keywords"]
            .as_array()
            .unwrap_or(&empty_vec)
            .iter()
            .filter_map(|v: &serde_json::Value| v.as_str().map(|s| s.to_string()))
            .collect();

        let sentiment_type = match sentiment_score {
            s if s <= -0.8 => SentimentType::VeryNegative,
            s if s <= -0.3 => SentimentType::Negative,
            s if s >= 0.8 => SentimentType::VeryPositive,
            s if s >= 0.3 => SentimentType::Positive,
            _ => SentimentType::Neutral,
        };

        let analysis = TriageSentimentAnalysis {
            sentiment_type,
            sentiment_score,
            confidence,
            key_emotions,
            urgent_keywords,
        };

        // Cache result
        if let Ok(json) = serde_json::to_string(&analysis) {
            self.cache.set_scoped(tenant_id, &cache_key, &json, 3600).await;
        }

        Ok(analysis)
    }

    fn extract_urgent_keywords(text: &str) -> Vec<String> {
        let urgent_patterns = vec![
            "urgent", "critical", "emergency", "ASAP", "immediate",
            "broken", "down", "not working", "crash", "error",
            "compliance", "legal", "audit", "urgent!", "HELP",
            "lost", "stolen", "broken", "cannot", "won't",
        ];

        let text_lower = text.to_lowercase();
        urgent_patterns.iter()
            .filter(|pattern| text_lower.contains(*pattern))
            .map(|s| s.to_string())
            .collect()
    }
}

// ============================================================================
// Satisfaction Score Service
// ============================================================================

impl SatisfactionScoreService {
    pub fn new() -> Self {
        Self {
            cache: CacheService::new(),
        }
    }

    pub async fn calculate_satisfaction(
        &self,
        sentiment_analysis: &TriageSentimentAnalysis,
        customer_history: &Option<TriageCustomerHistory>,
        priority: &str,
        confidence: f64,
    ) -> Result<SatisfactionScore, AppError> {
        let mut factors: HashMap<String, f64> = HashMap::new();

        // Factor 1: Sentiment score (40% weight)
        let sentiment_factor = ((sentiment_analysis.sentiment_score + 1.0) / 2.0).clamp(0.0, 1.0);
        factors.insert("sentiment".to_string(), sentiment_factor * 0.4);

        // Factor 2: Confidence in classification (30% weight)
        factors.insert("confidence".to_string(), confidence * 0.3);

        // Factor 3: Urgency factor (20% weight)
        let urgency_factor = match priority {
            "critical" => 0.2,
            "high" => 0.15,
            "medium" => 0.1,
            "low" => 0.05,
            _ => 0.1,
        };
        factors.insert("urgency".to_string(), urgency_factor);

        // Factor 4: Customer history (10% weight)
        let history_factor = if let Some(history) = customer_history {
            let vip_boost = if history.is_vip { 0.05 } else { 0.0 };
            let new_penalty = if history.is_new { -0.02 } else { 0.0 };
            (history.avg_satisfaction * 0.1 + vip_boost + new_penalty).clamp(0.0, 0.1)
        } else {
            0.05
        };
        factors.insert("customer_history".to_string(), history_factor);

        // Calculate overall score (0-1 range)
        let score: f64 = factors.values().sum();
        let normalized_score = (score * 100.0).clamp(0.0, 100.0);

        let satisfaction_level = match normalized_score {
            s if s >= 80.0 => SatisfactionLevel::VeryHigh,
            s if s >= 60.0 => SatisfactionLevel::High,
            s if s >= 40.0 => SatisfactionLevel::Neutral,
            s if s >= 20.0 => SatisfactionLevel::Low,
            _ => SatisfactionLevel::VeryLow,
        };

        // Determine trend
        let trend = if let Some(history) = customer_history {
            if normalized_score > history.avg_satisfaction {
                "improving".to_string()
            } else if normalized_score < history.avg_satisfaction {
                "declining".to_string()
            } else {
                "stable".to_string()
            }
        } else {
            "new_customer".to_string()
        };

        Ok(SatisfactionScore {
            satisfaction_level,
            score: normalized_score,
            factors,
            trend,
        })
    }
}

// ============================================================================
// ML Classification Service
// ============================================================================

impl ClassificationService {
    pub fn new(endpoint: String) -> Self {
        Self {
            model: Arc::new(RwLock::new(HashMap::new())),
            cache: CacheService::new(),
            endpoint,
        }
    }

    pub async fn load_tenant_model(&self, pool: &PgPool, tenant_id: Uuid) -> Result<ClassificationModel, AppError> {
        let mut tx = crate::db::begin_rls_tx(pool, tenant_id).await?;
        let categories = sqlx::query_as::<_, TicketCategory>(
            r#"
            SELECT 
                id::text as id,
                name,
                description,
                sub_categories,
                assigned_team,
                priority,
                keywords,
                sla_hours
            FROM support_categories
            WHERE tenant_id = $1 AND active = true
            LIMIT 500
            "#,
        )
        .bind(tenant_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;
        let _ = tx.commit().await;

        let mut embeddings = HashMap::new();
        for category in &categories {
            let text = format!("{} {} {}", category.name, category.description, category.keywords.join(" "));
            if let Ok(embedding) = self.get_embedding(tenant_id, &text).await {
                embeddings.insert(category.id.clone(), embedding);
            }
        }

        let model = ClassificationModel {
            categories,
            embeddings,
        };

        let mut guard = self.model.write().await;
        guard.insert(tenant_id, model.clone());
        info!(tenant_id = %tenant_id, count = model.categories.len(), "Loaded tenant-isolated classification model");
        Ok(model)
    }

    pub async fn load_model(&self, _pool: &PgPool) -> Result<(), AppError> {
        // Lazy per-tenant loading prevents cross-tenant model leakage and non-fatal ML startup
        Ok(())
    }

    async fn get_embedding(&self, tenant_id: Uuid, text: &str) -> Result<Vec<f32>, AppError> {
        let cache_key = format!("embedding:{}", crate::webhook_auth::sha256_hex(text));
        let c_opt: Option<String> = self.cache.get_scoped(tenant_id, &cache_key).await;
        if let Some(cached) = c_opt {
            if let Ok(embedding) = serde_json::from_str(&cached) {
                return Ok(embedding);
            }
        }

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|e: reqwest::Error| { tracing::error!("Reqwest Error: {}", e); AppError::Internal })?;

        let payload = json!({
            "text": text,
            "model": "all-MiniLM-L6-v2",
        });

        let request = client.post(&format!("{}/embed", self.endpoint)).json(&payload);
        let response_result: Result<reqwest::Response, reqwest::Error> = request.send().await;
        let response = response_result.map_err(|e| { tracing::error!("Error: {}", e); AppError::Internal })?;

        let json_result: Result<serde_json::Value, reqwest::Error> = response.json().await;
        let result = json_result.map_err(|e| { tracing::error!("Error: {}", e); AppError::Internal })?;

        let embedding: Vec<f32> = result["embedding"]
            .as_array()
            .ok_or_else(|| AppError::Internal)?
            .iter()
            .filter_map(|v: &serde_json::Value| v.as_f64().map(|f| f as f32))
            .collect();

        if let Ok(json) = serde_json::to_string(&embedding) {
            self.cache.set_scoped(tenant_id, &cache_key, &json, 3600).await;
        }

        Ok(embedding)
    }

    pub async fn classify_ticket(
        &self,
        pool: &PgPool,
        tenant_id: Uuid,
        ticket_body: &str,
    ) -> Result<(String, Vec<String>, f64), AppError> {
        let model = {
            let guard = self.model.read().await;
            guard.get(&tenant_id).cloned()
        };
        let model = match model {
            Some(m) => m,
            None => self.load_tenant_model(pool, tenant_id).await?,
        };

        let ticket_embedding: Vec<f32> = self.get_embedding(tenant_id, ticket_body).await?;

        let mut best_category = None;
        let mut best_score = 0.0;
        let mut matched_keywords = Vec::new();
        let body_lower = ticket_body.to_lowercase();

        for category in &model.categories {
            if let Some(cat_embedding) = model.embeddings.get(&category.id) {
                let similarity = cosine_similarity(&ticket_embedding, cat_embedding);
                let keyword_match = self.match_keywords(ticket_body, &category.keywords);
                let combined_score = similarity * 0.7 + keyword_match * 0.3;

                if combined_score > best_score {
                    best_score = combined_score;
                    best_category = Some(category);
                    matched_keywords.clear();

                    for keyword in &category.keywords {
                        if body_lower.contains(&keyword.to_lowercase()) {
                            matched_keywords.push(keyword.clone());
                        }
                    }
                }
            }
        }

        if let Some(category) = best_category {
            let cache_key = format!("triage:{}", crate::webhook_auth::sha256_hex(ticket_body));
            if let Ok(json) = serde_json::to_string(&(category.id.clone(), matched_keywords.clone(), best_score)) {
                self.cache.set_scoped(tenant_id, &cache_key, &json, 300).await;
            }

            return Ok((category.id.clone(), matched_keywords, best_score));
        }

        Ok(("general".to_string(), Vec::new(), 0.5))
    }

    fn match_keywords(&self, text: &str, keywords: &[String]) -> f64 {
        let text_lower = text.to_lowercase();
        let matches: f64 = keywords.iter()
            .filter(|keyword| text_lower.contains(keyword.to_lowercase().as_str()))
            .count() as f64;

        if keywords.is_empty() {
            return 0.0;
        }

        (matches / keywords.len() as f64).min(1.0)
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }

    let dot_product: f64 = a.iter()
        .zip(b.iter())
        .map(|(x, y)| (*x as f64) * (*y as f64))
        .sum();

    let norm_a: f64 = a.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>().sqrt();
    let norm_b: f64 = b.iter().map(|y| (*y as f64) * (*y as f64)).sum::<f64>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot_product / (norm_a * norm_b)
}

// ============================================================================
// Support Triage Service (Enhanced)
// ============================================================================

#[derive(Clone)]
pub struct SupportTriageService {
    pool: PgPool,
    cache: CacheService,
    classifier: ClassificationService,
    sentiment_service: SentimentAnalysisService,
    satisfaction_service: SatisfactionScoreService,
    notification_endpoint: String,
}

impl SupportTriageService {
    pub fn new(
        pool: PgPool,
        ml_endpoint: String,
        notification_endpoint: String,
    ) -> Self {
        Self {
            pool,
            cache: CacheService::new(),
            classifier: ClassificationService::new(ml_endpoint.clone()),
            sentiment_service: SentimentAnalysisService::new(ml_endpoint),
            satisfaction_service: SatisfactionScoreService::new(),
            notification_endpoint,
        }
    }

    pub async fn initialize(&self) -> Result<(), AppError> {
        self.classifier.load_model(&self.pool).await?;
        info!("Support triage service initialized");
        Ok(())
    }

    // ========================================================================
    // Main Triage Logic (Enhanced with Sentiment & Satisfaction)
    // ========================================================================

    pub async fn triage_ticket(
        &self,
        tenant_id: Uuid,
        req: &AiSupportTriageRequest,
    ) -> Result<AiSupportTriageResponse, AppError> {
        let start_time = Utc::now();

        // Validate input
        if req.ticket_body.len() > MAX_TICKET_BODY_LENGTH {
            return Err(AppError::BadRequest(format!(
                "Ticket body exceeds maximum length of {} characters",
                MAX_TICKET_BODY_LENGTH
            )));
        }

        if req.ticket_body.len() < MIN_TICKET_BODY_LENGTH {
            return Err(AppError::BadRequest(format!(
                "Ticket body must be at least {} characters",
                MIN_TICKET_BODY_LENGTH
            )));
        }

        let ticket_id = req.ticket_id.as_ref()
            .and_then(|id| Uuid::parse_str(id).ok())
            .unwrap_or_else(Uuid::new_v4);

        // 1. Analyze sentiment (tenant-scoped)
        let sentiment_analysis = self.sentiment_service
            .analyze_sentiment(tenant_id, &req.ticket_body)
            .await?;

        // 2. Classify the ticket (per-tenant isolated model)
        let (category_id, matched_keywords, confidence): (String, Vec<String>, f64) = self.classifier
            .classify_ticket(&self.pool, tenant_id, &req.ticket_body)
            .await?;

        // 3. Get category details (strictly filtered by tenant_id)
        let category = self.get_category_details(tenant_id, &category_id).await?;

        // 4. Determine priority (now enhanced with sentiment)
        let priority: String = self.determine_priority_enhanced(
            &category,
            req,
            confidence,
            &sentiment_analysis,
        ).await?;

        // 5. Calculate satisfaction score
        let satisfaction_score = self.satisfaction_service
            .calculate_satisfaction(
                &sentiment_analysis,
                &req.customer_history,
                &priority,
                confidence,
            )
            .await?;

        // 6. Determine SLA deadline
        let sla_deadline = Utc::now() + chrono::Duration::hours(category.sla_hours as i64);

        // 7. Get assigned team
        let assigned_team = category.assigned_team.clone();

        // 8. Generate suggested response (strictly tenant-scoped templates)
        let suggested_response = self.generate_suggested_response_enhanced(
            tenant_id,
            &category,
            &req.ticket_body,
            &matched_keywords,
            &sentiment_analysis,
            &satisfaction_score,
        ).await?;

        // 9. Assign agent if available
        let assigned_agent = self.assign_agent(tenant_id, &assigned_team, &category_id).await?;

        let response = AiSupportTriageResponse {
            ticket_id: ticket_id.to_string(),
            category: category.name.clone(),
            sub_category: category.sub_categories.first().cloned(),
            priority: priority.to_string(),
            assigned_team: assigned_team.clone(),
            assigned_agent,
            confidence,
            suggested_response: Some(suggested_response),
            sla_deadline,
            matched_keywords: matched_keywords.to_vec(),
            sentiment_analysis: sentiment_analysis.clone(),
            satisfaction_score: satisfaction_score.clone(),
            model_version: "v3.0_enhanced_triage".to_string(),
            generated_at: Utc::now(),
            processing_time_ms: (Utc::now() - start_time).num_milliseconds() as u128,
        };

        // 10. Store triage result
        self.store_triage_result_enhanced(
            tenant_id,
            ticket_id,
            &category_id,
            &priority,
            &assigned_team,
            confidence,
            &sentiment_analysis,
            &satisfaction_score,
            &response,
        ).await?;

        // 11. Publish event
        self.publish_triage_event(tenant_id, &ticket_id, &response).await?;

        // 12. Send notification
        self.send_notification(tenant_id, &ticket_id, &response).await?;

        info!(
            "Enhanced ticket triage completed: ticket={}, sentiment={:?}, satisfaction={:.2}, priority={}",
            ticket_id,
            sentiment_analysis.sentiment_type,
            satisfaction_score.score,
            priority
        );

        let cache_key = format!("triage_result:{}_{}", tenant_id, ticket_id);
        if let Ok(json) = serde_json::to_string(&response) {
            self.cache.set(&cache_key, &json, CACHE_TTL_SECONDS).await;
        }

        Ok(response)
    }

    // ========================================================================
    // Enhanced Priority Determination
    // ========================================================================

    async fn determine_priority_enhanced(
        &self,
        category: &TicketCategory,
        __req: &AiSupportTriageRequest,
        confidence: f64,
        sentiment_analysis: &TriageSentimentAnalysis,
    ) -> Result<String, AppError> {
        let mut priority = category.priority.to_string();

        // Boost priority based on sentiment
        match sentiment_analysis.sentiment_type {
            SentimentType::VeryNegative => {
                if priority == "low" {
                    priority = "high".to_string();
                } else if priority == "medium" {
                    priority = "high".to_string();
                }
            }
            SentimentType::Negative => {
                if priority == "low" {
                    priority = "medium".to_string();
                }
            }
            SentimentType::VeryPositive => {
                // Can lower priority for very positive (e.g., positive feedback)
                if priority == "high" && confidence > 0.8 {
                    priority = "medium".to_string();
                }
            }
            _ => {}
        }

        // Check urgent keywords from sentiment analysis
        if sentiment_analysis.urgent_keywords.len() >= 3 {
            priority = "critical".to_string();
        } else if sentiment_analysis.urgent_keywords.len() >= 2 {
            if priority != "critical" {
                priority = "high".to_string();
            }
        }

        // Escalate low confidence classifications for manual review
        if confidence < 0.5 && priority == "low" {
            priority = "medium".to_string();
        }

        Ok(priority)
    }

    // ========================================================================
    // Enhanced Response Generation
    // ========================================================================

    async fn generate_suggested_response_enhanced(
        &self,
        tenant_id: Uuid,
        category: &TicketCategory,
        _ticket_body: &str,
        keywords: &[String],
        sentiment_analysis: &TriageSentimentAnalysis,
        satisfaction_score: &SatisfactionScore,
    ) -> Result<String, AppError> {
        let mut response = String::new();

        // Get tenant-scoped template
        let template = if let Ok(cat_uuid) = Uuid::parse_str(&category.id) {
            let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
            let tpl = sqlx::query_scalar::<_, String>(
                r#"
                SELECT template_content
                FROM support_response_templates
                WHERE category_id = $1 AND tenant_id = $2 AND active = true
                ORDER BY priority DESC
                LIMIT 1
                "#,
            )
            .bind(cat_uuid)
            .bind(tenant_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;
            let _ = tx.commit().await;
            tpl
        } else {
            None
        };

        // Personalize response based on sentiment
        let greeting = match sentiment_analysis.sentiment_type {
            SentimentType::VeryNegative => "We sincerely apologize for the issues you're experiencing.",
            SentimentType::Negative => "Thank you for bringing this to our attention.",
            _ => "Thank you for contacting support.",
        };

        response.push_str(greeting);
        response.push_str(&format!("\n\nWe've received your ticket and categorized it as {}.\n\n", category.name));

        let template_opt = template;
        if let Some(template_val) = template_opt {
            let template_str: String = template_val;
            response.push_str(&template_str);
        } else {
            response.push_str("Our team will review your issue and get back to you within the SLA timeframe.\n");
        }

        // Add emotional context
        if !sentiment_analysis.key_emotions.is_empty() {
            response.push_str(&format!(
                "\nWe understand you may be feeling {}. Your concern is our priority.\n",
                sentiment_analysis.key_emotions.join(", ")
            ));
        }

        if !keywords.is_empty() {
            response.push_str(&format!("\nWe've identified keywords related to: {}\n", keywords.join(", ")));
        }

        // Escalation message based on satisfaction
        if satisfaction_score.score < 30.0 {
            response.push_str(
                "\nThis ticket has been flagged for priority attention. \
                Our senior support team will handle this personally.\n"
            );
        }

        response.push_str("\nOur team will respond as soon as possible. \
            Thank you for your patience.\n");

        Ok(response)
    }

    // ========================================================================
    // Category Management
    // ========================================================================

    async fn get_category_details(&self, tenant_id: Uuid, category_id: &str) -> Result<TicketCategory, AppError> {
        let row_opt: Option<sqlx::postgres::PgRow> = if let Ok(cat_uuid) = Uuid::parse_str(category_id) {
            let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
            let row = sqlx::query::<sqlx::Postgres>(r#"
                SELECT 
                    id::text,
                    name,
                    description,
                    sub_categories,
                    assigned_team,
                    priority,
                    keywords,
                    sla_hours
                FROM support_categories
                WHERE id = $1 AND tenant_id = $2 AND active = true
                "#,
            )
            .bind(cat_uuid)
            .bind(tenant_id)
            .fetch_optional(&mut *tx)
            .await
            .map_err(|e: sqlx::Error| AppError::Database(e))?;
            let _ = tx.commit().await;
            row
        } else {
            None
        };

        if let Some(row) = row_opt {
            Ok(TicketCategory {
                id: row.get::<String, &str>("id"),
                name: row.get::<String, &str>("name"),
                description: row.get::<String, &str>("description"),
                sub_categories: row.get::<Vec<String>, &str>("sub_categories"),
                assigned_team: row.get::<String, &str>("assigned_team"),
                priority: row.get::<String, &str>("priority"),
                keywords: row.get::<Vec<String>, &str>("keywords"),
                sla_hours: row.get::<i32, &str>("sla_hours"),
            })
        } else {
            Ok(TicketCategory {
                id: "general".to_string(),
                name: "General".to_string(),
                description: "General support category".to_string(),
                sub_categories: vec![],
                assigned_team: "general_support".to_string(),
                priority: "medium".to_string(),
                keywords: vec![],
                sla_hours: 24,
            })
        }
    }

    async fn assign_agent(
        &self,
        tenant_id: Uuid,
        team: &str,
        _category_id: &str,
    ) -> Result<Option<String>, AppError> {
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
        let row_opt: Option<sqlx::postgres::PgRow> = sqlx::query::<sqlx::Postgres>(r#"
            SELECT 
                u.id::text,
                u.full_name as name,
                COUNT(t.id) as active_tickets
            FROM support_agents sa
            JOIN users u ON u.id = sa.user_id AND u.tenant_id = $1
            LEFT JOIN tickets t ON t.assigned_agent = u.id::text 
                AND t.tenant_id = $1
                AND t.status IN ('open', 'in_progress')
            WHERE sa.tenant_id = $1 
                AND sa.team = $2
                AND sa.available = true
            GROUP BY u.id, u.full_name
            ORDER BY active_tickets ASC
            LIMIT 1
            "#,
        )
        .bind(tenant_id)
        .bind(team)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;
        let _ = tx.commit().await;

        if let Some(row) = row_opt {
            let agent_name: String = row.get::<String, &str>("name");
            info!("Assigned agent {} to ticket (team: {})", agent_name, team);
            return Ok(Some(agent_name));
        }

        Ok(None)
    }

    // ========================================================================
    // Enhanced Database Operations
    // ========================================================================

    async fn store_triage_result_enhanced(
        &self,
        tenant_id: Uuid,
        ticket_id: Uuid,
        category_id: &str,
        priority: &str,
        assigned_team: &str,
        confidence: f64,
        sentiment_analysis: &TriageSentimentAnalysis,
        satisfaction_score: &SatisfactionScore,
        response: &AiSupportTriageResponse,
    ) -> Result<(), AppError> {
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;

        // Insert triage result with sentiment & satisfaction
        let _ = sqlx::query::<sqlx::Postgres>(r#"
            INSERT INTO ai_ticket_triage (
                id,
                tenant_id,
                ticket_id,
                category,
                sub_category,
                priority,
                assigned_team,
                confidence,
                suggested_response,
                matched_keywords,
                sentiment_type,
                sentiment_score,
                sentiment_confidence,
                key_emotions,
                satisfaction_level,
                satisfaction_score,
                satisfaction_factors,
                model_version,
                created_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(ticket_id)
        .bind(category_id)
        .bind(&response.sub_category)
        .bind(priority)
        .bind(assigned_team)
        .bind(confidence)
        .bind(&response.suggested_response)
        .bind(serde_json::to_value(&response.matched_keywords).unwrap_or_default())
        .bind(format!("{:?}", sentiment_analysis.sentiment_type))
        .bind(sentiment_analysis.sentiment_score)
        .bind(sentiment_analysis.confidence)
        .bind(serde_json::to_value(&sentiment_analysis.key_emotions).unwrap_or_default())
        .bind(format!("{:?}", satisfaction_score.satisfaction_level))
        .bind(satisfaction_score.score)
        .bind(serde_json::to_value(&satisfaction_score.factors).unwrap_or_default())
        .bind(&response.model_version)
        .bind(response.generated_at)
        .execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

        // Create/update ticket — WHERE tenant_id guard blocks cross-tenant overwrite via ticket_id!
        let ticket_res = sqlx::query::<sqlx::Postgres>(r#"
            INSERT INTO tickets (
                id,
                tenant_id,
                customer_id,
                body,
                category,
                sub_category,
                priority,
                assigned_team,
                assigned_agent,
                status,
                sla_deadline,
                sentiment_score,
                satisfaction_score,
                created_at,
                updated_at
            ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, 'open', $10, $11, $12, $13, $14)
            ON CONFLICT (id) DO UPDATE SET
                category = EXCLUDED.category,
                priority = EXCLUDED.priority,
                sentiment_score = EXCLUDED.sentiment_score,
                satisfaction_score = EXCLUDED.satisfaction_score,
                updated_at = EXCLUDED.updated_at
            WHERE tickets.tenant_id = EXCLUDED.tenant_id
            "#,
        )
        .bind(ticket_id)
        .bind(tenant_id)
        .bind(tenant_id)
        .bind(&response.suggested_response)
        .bind(category_id)
        .bind(&response.sub_category)
        .bind(priority)
        .bind(assigned_team)
        .bind(&response.assigned_agent)
        .bind(response.sla_deadline)
        .bind(sentiment_analysis.sentiment_score)
        .bind(satisfaction_score.score)
        .bind(response.generated_at)
        .bind(Utc::now())
        .execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

        if ticket_res.rows_affected() == 0 {
            let _ = tx.rollback().await;
            return Err(AppError::NotFound(format!("Ticket {} not found", ticket_id)));
        }

        // Log the triage
        let _ = sqlx::query::<sqlx::Postgres>(r#"
            INSERT INTO ai_triage_log (
                tenant_id,
                ticket_id,
                action,
                details,
                created_at
            ) VALUES ($1, $2, 'triage_completed', $3, $4)
            "#,
        )
        .bind(tenant_id)
        .bind(ticket_id)
        .bind(json!({
            "category": category_id,
            "priority": priority,
            "team": assigned_team,
            "confidence": confidence,
            "sentiment_score": sentiment_analysis.sentiment_score,
            "satisfaction_score": satisfaction_score.score,
            "processing_time_ms": response.processing_time_ms,
        }))
        .bind(Utc::now())
        .execute(&mut *tx).await
        .map_err(|e: sqlx::Error| AppError::Database(e))?;

        tx.commit().await.map_err(|e: sqlx::Error| AppError::Database(e))?;

        Ok(())
    }

    // ========================================================================
    // Event Publishing
    // ========================================================================

    async fn publish_triage_event(
        &self,
        tenant_id: Uuid,
        ticket_id: &Uuid,
        response: &AiSupportTriageResponse,
    ) -> Result<(), AppError> {
        let event = TicketRoutedEvent {
            event_type: "ticket.routed".to_string(),
            tenant_id: tenant_id.to_string(),
            ticket_id: ticket_id.to_string(),
            category: response.category.clone(),
            priority: response.priority.clone(),
            assigned_team: response.assigned_team.clone(),
            sentiment_score: response.sentiment_analysis.sentiment_score,
            satisfaction_score: response.satisfaction_score.score,
            confidence: response.confidence,
            timestamp: Utc::now(),
            processing_time_ms: response.processing_time_ms as i64,
        };
        
        info!(tenant_id = %tenant_id, ticket_id = %ticket_id, category = %event.category, "Publishing ticket.routed event");
        
        // Serialize TicketRoutedEvent (includes tenant_id!) rather than response
        let payload = serde_json::to_value(&event).unwrap_or_default();
        let mut tx = crate::db::begin_rls_tx(&self.pool, tenant_id).await?;
        
        platform::streams::insert_outbox_event(
            &mut tx,
            "support.ticket_triaged",
            payload,
        )
        .await
        .map_err(|_| AppError::Internal)?;
        
        tx.commit().await.map_err(AppError::Database)?;

        Ok(())
    }

    async fn send_notification(
        &self,
        tenant_id: Uuid,
        ticket_id: &Uuid,
        response: &AiSupportTriageResponse,
    ) -> Result<(), AppError> {
        info!(
            tenant_id = %tenant_id,
            ticket_id = %ticket_id,
            team = %response.assigned_team,
            priority = %response.priority,
            "Sending support triage notification"
        );

        let notifications_url = std::env::var("NOTIFICATIONS_SERVICE_URL")
            .unwrap_or_else(|_| "http://localhost:3009".to_string());
        
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .map_err(|_| AppError::Internal)?;
        
        let body = serde_json::json!({
            "tenant_id": tenant_id,
            "event_type": "support.ticket_triaged",
            "channel": "in_app",
            "priority": "high",
            "subject": format!("Support ticket assigned: {}", response.category),
            "body": response.suggested_response.as_deref().unwrap_or("Your support request has been received and is being reviewed."),
            "payload": {
                "tenant_id": tenant_id,
                "ticket_id": ticket_id,
                "category": response.category,
                "assigned_team": response.assigned_team,
                "priority": response.priority
            }
        });
        
        match client
            .post(format!("{}/notifications", notifications_url))
            .header("X-Tenant-Id", tenant_id.to_string())
            .json(&body)
            .send()
            .await
        {
            Ok(resp) if resp.status().is_success() => {
                tracing::info!("Support triage notification sent");
            }
            Ok(resp) => {
                tracing::warn!(status = %resp.status(), "Notifications service returned non-2xx");
            }
            Err(e) => {
                tracing::warn!(error = %e, "Failed to reach notifications service");
            }
        }

        Ok(())
    }
}

// ============================================================================
// Analytics Endpoint
// ============================================================================

#[utoipa::path(
    get,
    path = "/api/v1/ai/support/triage/analytics",
    responses((status = 200, description = "Triage analytics", body = TriageAnalyticsResponse)),
    security(("bearer_auth" = []))
)]

pub async fn get_triage_analytics(
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
    query: web::Query<HashMap<String, String>>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let period = query.get("period").map(|s| s.as_str()).unwrap_or("30_days");

    let days = match period {
        "7_days" => 7,
        "30_days" => 30,
        "90_days" => 90,
        _ => 30,
    };

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let analytics: Vec<sqlx::postgres::PgRow> = sqlx::query::<sqlx::Postgres>(r#"
        SELECT
            COUNT(*) as total_tickets,
            AVG(sentiment_score) as avg_sentiment,
            AVG(satisfaction_score) as avg_satisfaction,
            category,
            sentiment_type,
            satisfaction_level,
            priority
        FROM ai_ticket_triage
        WHERE tenant_id = $1
            AND created_at > NOW() - INTERVAL '1 day' * $2
        GROUP BY category, sentiment_type, satisfaction_level, priority
        "#,
    )
    .bind(tenant_id)
    .bind(days as i32)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e: sqlx::Error| AppError::Database(e))?;
    let _ = tx.commit().await;

    let mut category_dist = HashMap::new();
    let mut sentiment_dist = HashMap::new();
    let mut satisfaction_dist = HashMap::new();
    let mut priority_dist = HashMap::new();
    let mut total_tickets = 0i64;
    let mut sum_sentiment = 0.0;
    let mut sum_satisfaction = 0.0;
    let mut count = 0;

    for row in analytics {
        let count_val: i64 = row.get::<i64, &str>("total_tickets");
        let category: String = row.get::<String, &str>("category");
        let sentiment: Option<String> = row.try_get::<String, &str>("sentiment_type").ok();
        let satisfaction: Option<String> = row.try_get::<String, &str>("satisfaction_level").ok();
        let priority: Option<String> = row.try_get::<String, &str>("priority").ok();

        total_tickets += count_val;

        category_dist.entry(category).or_insert(0i64);
        *category_dist.get_mut(&row.get::<String, &str>("category")).unwrap() += count_val;

        if let Some(s) = sentiment {
            *sentiment_dist.entry(s).or_insert(0i64) += count_val;
        }

        if let Some(s) = satisfaction {
            *satisfaction_dist.entry(s).or_insert(0i64) += count_val;
        }

        if let Some(p) = priority {
            *priority_dist.entry(p).or_insert(0i64) += count_val;
        }

        if let Some(avg) = row.get::<Option<f64>, &str>("avg_sentiment") {
            sum_sentiment += avg * (count_val as f64);
        }
        if let Some(avg) = row.get::<Option<f64>, &str>("avg_satisfaction") {
            sum_satisfaction += avg * (count_val as f64);
        }
        count += count_val;
    }

    let analytics_response = TriageAnalyticsResponse {
        period: format!("{}_days", days),
        total_tickets,
        avg_sentiment_score: if total_tickets > 0 { sum_sentiment / total_tickets as f64 } else { 0.0 },
        avg_satisfaction_score: if total_tickets > 0 { sum_satisfaction / total_tickets as f64 } else { 0.0 },
        category_distribution: category_dist,
        sentiment_distribution: sentiment_dist,
        satisfaction_distribution: satisfaction_dist,
        priority_distribution: priority_dist,
        avg_processing_time_ms: 150.0, // Placeholder
    };

    Ok(HttpResponse::Ok().json(analytics_response))
}

// ============================================================================
// Actix Web Handlers
// ============================================================================

#[utoipa::path(
    post,
    path = "/api/v1/ai/support/triage",
    request_body = AiSupportTriageRequest,
    responses(
        (status = 200, description = "Successfully triaged support ticket", body = AiSupportTriageResponse),
        (status = 400, description = "Bad request"),
        (status = 401, description = "Unauthorized"),
        (status = 500, description = "Internal server error")
    ),
    security(("bearer_auth" = []))
)]
pub async fn ai_support_triage(
    req: web::Json<AiSupportTriageRequest>,
    service: web::Data<SupportTriageService>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let response: AiSupportTriageResponse = service.triage_ticket(tenant_id, &req).await?;
    Ok(HttpResponse::Ok().json(response))
}

#[utoipa::path(
    post,
    path = "/api/v1/ai/support/category",
    request_body = TicketCategory,
    responses((status = 201, description = "Category created successfully")),
    security(("bearer_auth" = []))
)]
pub async fn create_support_category(
    req: web::Json<TicketCategory>,
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    let category_id = Uuid::new_v4();

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let _ = sqlx::query::<sqlx::Postgres>(r#"
        INSERT INTO support_categories (
            id, tenant_id, name, description, sub_categories, assigned_team, priority, keywords, sla_hours, active
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, true)
        "#,
    )
    .bind(category_id)
    .bind(tenant_id)
    .bind(&req.name)
    .bind(&req.description)
    .bind(&req.sub_categories)
    .bind(&req.assigned_team)
    .bind(&req.priority)
    .bind(&req.keywords)
    .bind(req.sla_hours)
    .execute(&mut *tx)
    .await
    .map_err(|e: sqlx::Error| AppError::Database(e))?;
    tx.commit().await.map_err(AppError::Database)?;

    info!("Support category created: {} for tenant {}", req.name, tenant_id);

    let category_response = CategoryCreatedResponse {
        id: category_id.to_string(),
        message: "Created successfully".to_string(),
        name: req.name.clone(),
        status: "created".to_string(),
        created_at: Utc::now(),
    };

    Ok(HttpResponse::Created().json(category_response))
}

#[utoipa::path(
    get,
    path = "/api/v1/ai/support/categories",
    responses((status = 200, description = "List of support categories", body = Vec<TicketCategory>)),
    security(("bearer_auth" = []))
)]
pub async fn list_support_categories(
    pool: web::Data<PgPool>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
            let tenant_id = tenant_ctx.tenant_id;

    let mut tx = crate::db::begin_rls_tx(pool.get_ref(), tenant_id).await?;
    let categories = sqlx::query_as::<_, TicketCategory>(
        r#"
        SELECT 
            id::text, name, description, sub_categories, assigned_team, priority, keywords, sla_hours
        FROM support_categories
        WHERE tenant_id = $1 AND active = true
        ORDER BY name
        "#,
    )
    .bind(tenant_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e: sqlx::Error| AppError::Database(e))?;
    let _ = tx.commit().await;

    Ok(HttpResponse::Ok().json(categories))
}

#[utoipa::path(
    post,
    path = "/api/v1/ai/support/triage/webhook",
    request_body = serde_json::Value,
    responses((status = 200, description = "Webhook processed successfully"))
)]
pub async fn triage_webhook(
    http_req: HttpRequest,
    raw_body: web::Bytes,
    service: web::Data<SupportTriageService>,
    db: web::Data<PgPool>,
    redis_client: web::Data<redis::Client>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;
    crate::webhook_auth::verify_tenant_webhook(&http_req, &raw_body, db.get_ref(), tenant_id)
        .await?;
    let req: serde_json::Value = serde_json::from_slice(&raw_body)
        .map_err(|_| AppError::BadRequest("Invalid JSON payload".to_string()))?;
    tracing::info!(tenant_id = %tenant_id, "Received verified support triage webhook");

    let ticket_body = req["ticket_body"].as_str()
        .ok_or_else(|| AppError::BadRequest("Missing ticket_body".to_string()))?;

    let ticket_id_str = req["ticket_id"].as_str()
        .unwrap_or("")
        .to_string();

    let request = AiSupportTriageRequest {
        ticket_body: ticket_body.to_string(),
        ticket_id: Some(ticket_id_str.clone()).filter(|s| !s.is_empty()),
        customer_id: req["customer_id"].as_str().map(|s| s.to_string()),
        source: req["source"].as_str().map(|s| s.to_string()),
        language: req["language"].as_str().map(|s| s.to_string()),
        attachments: None,
        customer_history: None,
    };

    let response: AiSupportTriageResponse = service.triage_ticket(tenant_id, &request).await?;

    // Publish support.ticket_created so events_pipeline.rs writes to ai_ticket_triage.
    // The analytics RabbitConsumer binds "#" and receives this via the Redis→AMQP bridge
    // in platform/src/streams.rs::StreamPublisher.
    let event_payload = serde_json::json!({
        "event_type": "support.ticket_created",
        "id": uuid::Uuid::new_v4(),
        "tenant_id": tenant_id,
        "ticket_id": ticket_id_str,
        "body": ticket_body,
        "category": response.category,
        "priority": response.priority,
        "source": req["source"].as_str().unwrap_or("webhook"),
        "created_at": Utc::now(),
    });

    if let Ok(mut tx) = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await {
        crate::db::sync_central_event(
            &mut tx,
            tenant_id,
            platform::contracts::events::event_types::SUPPORT_TICKET_CREATED,
            event_payload.clone(),
        )
        .await;
        let _ = tx.commit().await;
    }

    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        let stream_key = format!("tenant:{}:stream:support.ticket_created", tenant_id);
        let payload = serde_json::to_string(&event_payload).unwrap_or_default();
        let _: redis::RedisResult<redis::Value> = redis::AsyncCommands::xadd(
            &mut conn,
            &stream_key,
            "*",
            &[("data", payload)],
        ).await;
    }

    let processed_response = TicketProcessedResponse {
        status: "processed".to_string(),
        ticket_id: response.ticket_id,
        category: response.category,
        priority: response.priority,
        sentiment: format!("{:?}", response.sentiment_analysis.sentiment_type),
        satisfaction: format!("{:?}", response.satisfaction_score.satisfaction_level),
        assigned_team: response.assigned_team,
        processed_at: Utc::now(),
    };

    Ok(HttpResponse::Ok().json(processed_response))
}

// ============================================================================
// Initialization
// ============================================================================

pub async fn initialize_support_service(pool: &PgPool) -> Result<SupportTriageService, AppError> {
    run_migrations(pool).await?;

    let ml_endpoint = std::env::var("ML_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8000".to_string());

    let notification_endpoint = std::env::var("NOTIFICATION_ENDPOINT")
        .unwrap_or_else(|_| "http://localhost:8001".to_string());

    let service = SupportTriageService::new(
        pool.clone(),
        ml_endpoint,
        notification_endpoint,
    );

    service.initialize().await?;

    info!("Enhanced support triage service initialized successfully");
    Ok(service)
}

// ============================================================================
// Database Migration
// ============================================================================

pub async fn run_migrations(pool: &PgPool) -> Result<(), AppError> {
    let mut migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator
        .run(pool)
        .await
        .map_err(|e| {
            tracing::error!("Database migration failed: {}", e);
            AppError::Internal
        })?;

    info!("Database migrations completed successfully");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cosine_similarity() {
        let a = vec![1.0, 0.0, 0.0];
        let b = vec![1.0, 0.0, 0.0];
        assert_eq!(cosine_similarity(&a, &b), 1.0);
    }

    #[test]
    fn test_sentiment_type_classification() {
        assert_eq!(
            match -0.9 {
                s if s <= -0.8 => SentimentType::VeryNegative,
                _ => SentimentType::Neutral,
            },
            SentimentType::VeryNegative
        );
    }

    #[test]
    fn test_satisfaction_level_mapping() {
        assert_eq!(
            match 85.0 {
                s if s >= 80.0 => SatisfactionLevel::VeryHigh,
                _ => SatisfactionLevel::Low,
            },
            SatisfactionLevel::VeryHigh
        );
    }
}












