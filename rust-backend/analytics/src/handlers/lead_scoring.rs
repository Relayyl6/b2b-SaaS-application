#![allow(unused)]
// ============================================================================
// handlers/lead_scoring.rs
//
// Predictive Lead Scoring for B2B Sales
// POST /api/v1/ai/sales/score-lead
//
// Aggregates clickstream data from Redis and historical CRM signals from
// Postgres to produce a 0–100 lead score and a conversion probability,
// using a weighted multi-factor model. Scores are persisted in
// `ai_lead_scores` and recalculated nightly by a background Tokio task.
// ============================================================================
use utoipa::ToSchema;
use actix_web::{web, HttpResponse};
use chrono::Utc;
use platform::errors::AppError;
use platform::tenant::TenantContext;
use redis::AsyncCommands;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::handlers::missing_models::*;

#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct ScoreLeadRequest {
    pub company_domain: String,
    pub recent_page_views: u32,
    pub company_size: Option<String>,
    pub industry: Option<String>,
}

#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct ScoringFactors {
    pub page_view_score: f64,
    pub recency_score: f64,
    pub company_size_score: f64,
    pub industry_fit_score: f64,
    pub historical_engagement_score: f64,
}

#[derive(Debug, serde::Deserialize, serde::Serialize, utoipa::ToSchema)]
pub struct ScoreLeadResponse {
    pub lead_score: f64,
    pub conversion_probability: f64,
    pub recommendation: String,
    pub scoring_factors: ScoringFactors,
    pub scored_at: chrono::DateTime<chrono::Utc>,
    pub cached: bool,
}

// ============================================================================
// Scoring Logic
// ============================================================================

/// Multi-factor weighted lead scorer.
///
/// Weights:
///   - Page view velocity:       30%
///   - Recency of last activity: 20%
///   - Company size fit:         20%
///   - Industry vertical fit:    15%
///   - Historical CRM signals:   15%
struct LeadScorer;

impl LeadScorer {
    /// Score page-view velocity. 45+ views → full score.
    fn score_page_views(recent_views: u32) -> f64 {
        (recent_views as f64 / 45.0).min(1.0) * 100.0
    }

    /// Score how recently a lead was last seen (days since last activity).
    fn score_recency(days_since_last_seen: f64) -> f64 {
        if days_since_last_seen <= 1.0 {
            100.0
        } else if days_since_last_seen <= 7.0 {
            80.0
        } else if days_since_last_seen <= 30.0 {
            50.0
        } else {
            10.0
        }
    }

    /// Score based on company size; enterprise buyers have higher LTV in B2B.
    fn score_company_size(size: Option<&str>) -> f64 {
        match size {
            Some("enterprise") => 100.0,
            Some("mid-market") => 75.0,
            Some("smb") => 50.0,
            _ => 40.0, // unknown — assume SMB
        }
    }

    /// Score based on vertical fit with our ICP (Ideal Customer Profile).
    fn score_industry(industry: Option<&str>) -> f64 {
        match industry {
            Some("manufacturing") | Some("wholesale") | Some("distribution") => 100.0,
            Some("retail") | Some("healthcare") => 75.0,
            Some("technology") | Some("finance") => 60.0,
            _ => 40.0,
        }
    }

    /// Compute a weighted composite score from all factors.
    fn composite(factors: &ScoringFactors) -> f64 {
        let weighted =
            factors.page_view_score          * 0.30
            + factors.recency_score          * 0.20
            + factors.company_size_score     * 0.20
            + factors.industry_fit_score     * 0.15
            + factors.historical_engagement_score * 0.15;

        weighted.clamp(0.0, 100.0)
    }

    /// Convert a raw 0–100 score into a conversion probability using a
    /// sigmoid-shaped piecewise function tuned to our historical win rates.
    fn conversion_probability(score: f64) -> f64 {
        let p = if score >= 90.0 {
            0.80 + (score - 90.0) * 0.02  // 80–100% range
        } else if score >= 70.0 {
            0.50 + (score - 70.0) * 0.015 // 50–80% range
        } else if score >= 50.0 {
            0.20 + (score - 50.0) * 0.015 // 20–50% range
        } else {
            (score / 50.0) * 0.20          // 0–20% range
        };
        p.clamp(0.0, 1.0)
    }

    /// Derive a human-readable sales recommendation from the score.
    fn recommendation(score: f64) -> &'static str {
        if score >= 85.0 {
            "immediate_outreach"
        } else if score >= 65.0 {
            "schedule_demo"
        } else if score >= 45.0 {
            "nurture_sequence"
        } else {
            "monitor_and_wait"
        }
    }
}

// ============================================================================
// HTTP Handler
// ============================================================================

/// POST /api/v1/ai/sales/score-lead
///
/// Accepts a company domain and recent page-view count, enriches with
/// historical CRM data from Postgres and live clickstream data from Redis,
/// computes a weighted lead score, persists the result, and returns the
/// full scoring breakdown to the caller.
#[utoipa::path(
    post,
    path = "/api/v1/ai/sales/score-lead",
    request_body = ScoreLeadRequest,
    responses(
        (status = 200, description = "Lead scored successfully", body = ScoreLeadResponse)
    )
)]
pub async fn score_lead(
    req: web::Json<ScoreLeadRequest>,
    db: web::Data<PgPool>,
    redis_client: web::Data<redis::Client>,
    tenant_ctx: web::ReqData<TenantContext>,
) -> Result<HttpResponse, AppError> {
    let tenant_id = tenant_ctx.tenant_id;

    // ------------------------------------------------------------------
    // Input validation
    // ------------------------------------------------------------------
    let domain = req.company_domain.trim().to_lowercase();
    if domain.is_empty() || !domain.contains('.') {
        return Err(AppError::BadRequest(
            "company_domain must be a valid domain (e.g. acmecorp.com)".to_string(),
        ));
    }
    if req.recent_page_views > 10_000 {
        return Err(AppError::BadRequest(
            "recent_page_views value is implausibly large".to_string(),
        ));
    }

    // ------------------------------------------------------------------
    // Sweep 1: Redis clickstream — last-seen recency & session page views
    // ------------------------------------------------------------------
    let mut redis_conn = redis_client
        .get_multiplexed_async_connection()
        .await
        .map_err(|e| {
            error!("Redis connection failed for lead scoring: {}", e);
            AppError::Internal
        })?;

    // Aggregate page views across all sessions for this domain+tenant
    let clickstream_key = format!("clickstream:{}:{}", tenant_id, domain);
    let redis_page_views: u32 = redis_conn
        .scard::<_, u32>(&clickstream_key)
        .await
        .unwrap_or(req.recent_page_views); // fall back to caller-supplied value

    // Use the higher of the two signals
    let effective_page_views = redis_page_views.max(req.recent_page_views);

    // Last-seen timestamp stored by the clickstream ingestion worker
    let last_seen_key = format!("clickstream:last_seen:{}:{}", tenant_id, domain);
    let last_seen_ts: Option<i64> = redis_conn
        .get(&last_seen_key)
        .await
        .unwrap_or(None);

    let days_since_last_seen = last_seen_ts
        .map(|ts| {
            let elapsed = Utc::now().timestamp() - ts;
            (elapsed as f64 / 86_400.0).max(0.0)
        })
        .unwrap_or(0.0); // no record = assume brand-new / just arrived

    // ------------------------------------------------------------------
    // Sweep 2: Postgres CRM — historical engagement signals (FORCE RLS)
    // ------------------------------------------------------------------
    let mut tx = crate::db::begin_rls_tx(db.get_ref(), tenant_id).await?;

    // Count past interactions: meetings, demos, email opens
    let historical_row = sqlx::query(
        r#"
        SELECT
            COUNT(*)                                    AS total_interactions,
            COUNT(*) FILTER (WHERE type = 'demo')       AS demo_count,
            COUNT(*) FILTER (WHERE type = 'meeting')    AS meeting_count,
            MAX(created_at)                             AS last_interaction_at
        FROM crm_interactions
        WHERE tenant_id = $1 AND company_domain = $2
        "#,
    )
    .bind(tenant_id)
    .bind(&domain)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| {
        error!("CRM interaction query failed for lead scoring: {}", e);
        AppError::Database(e)
    })?;

    let (total_interactions, demo_count): (i64, i64) = historical_row
        .as_ref()
        .map(|r| (
            r.try_get("total_interactions").unwrap_or(0i64),
            r.try_get("demo_count").unwrap_or(0i64),
        ))
        .unwrap_or((0, 0));

    // Historical engagement score: each interaction +10 pts, demos +20, cap 100
    let historical_score = ((total_interactions as f64 * 10.0)
        + (demo_count as f64 * 20.0))
        .min(100.0);

    // ------------------------------------------------------------------
    // Sweep 3: Build scoring factors & compute composite
    // ------------------------------------------------------------------
    let factors = ScoringFactors {
        page_view_score: LeadScorer::score_page_views(effective_page_views),
        recency_score: LeadScorer::score_recency(days_since_last_seen),
        company_size_score: LeadScorer::score_company_size(req.company_size.as_deref()),
        industry_fit_score: LeadScorer::score_industry(req.industry.as_deref()),
        historical_engagement_score: historical_score,
    };

    let lead_score = LeadScorer::composite(&factors);
    let conversion_probability = LeadScorer::conversion_probability(lead_score);
    let recommendation = LeadScorer::recommendation(lead_score).to_string();
    let scored_at = Utc::now();

    // ------------------------------------------------------------------
    // Sweep 4: Persist score to `ai_lead_scores`
    // ------------------------------------------------------------------
    sqlx::query(
        r#"
        INSERT INTO ai_lead_scores (
            id,
            tenant_id,
            company_domain,
            score,
            conversion_probability,
            recommendation,
            scoring_factors,
            updated_at
        ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        ON CONFLICT (tenant_id, company_domain)
        DO UPDATE SET
            score                = EXCLUDED.score,
            conversion_probability = EXCLUDED.conversion_probability,
            recommendation       = EXCLUDED.recommendation,
            scoring_factors      = EXCLUDED.scoring_factors,
            updated_at           = EXCLUDED.updated_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(tenant_id)
    .bind(&domain)
    .bind(lead_score)
    .bind(conversion_probability)
    .bind(&recommendation)
    .bind(serde_json::to_value(&factors).unwrap_or_default())
    .bind(scored_at)
    .execute(&mut *tx)
    .await
    .map_err(|e| {
        error!("Failed to persist lead score for {}: {}", domain, e);
        AppError::Database(e)
    })?;

    tx.commit().await.map_err(AppError::Database)?;

    info!(
        tenant_id  = %tenant_id,
        domain     = %domain,
        lead_score = lead_score,
        conversion = conversion_probability,
        recommendation = %recommendation,
        "Lead score calculated"
    );

    Ok(HttpResponse::Ok().json(ScoreLeadResponse {
        lead_score:             (lead_score * 10.0).round() / 10.0,
        conversion_probability: (conversion_probability * 1000.0).round() / 1000.0,
        recommendation,
        scoring_factors: factors,
        scored_at,
        cached: false,
    }))
}

// ============================================================================
// Nightly Background Scoring Worker
// ============================================================================

/// Spawned once at startup via `tokio::spawn`.
/// Wakes at midnight UTC, pulls every distinct (tenant_id, company_domain)
/// from `crm_interactions`, and re-scores each lead using the latest
/// clickstream data from Redis — writing updated scores back to
/// `ai_lead_scores` so the sales dashboard is always fresh in the morning.
pub async fn nightly_lead_scoring_worker(
    pool: PgPool,
    redis_client: redis::Client,
) {
    loop {
        // Sleep until midnight UTC
        let now = Utc::now();
        let tomorrow_midnight = (now.date_naive() + chrono::Duration::days(1))
            .and_hms_opt(0, 0, 0)
            .expect("valid midnight datetime")
            .and_utc();
        let sleep_duration = (tomorrow_midnight - now)
            .to_std()
            .unwrap_or(std::time::Duration::from_secs(86_400));

        tokio::time::sleep(sleep_duration).await;

        const LEAD_SCORING_LOCK_KEY: i64 = 0x414E_414C_0005;
        let lock_tx = match crate::db::try_acquire_job_lock(&pool, LEAD_SCORING_LOCK_KEY).await {
            Ok(Some(tx)) => tx,
            Ok(None) => {
                info!("Nightly lead scoring skipped: another replica holds advisory lock");
                continue;
            }
            Err(e) => {
                error!("Nightly lead scoring lock error: {}", e);
                continue;
            }
        };

        info!("Nightly lead scoring worker waking up (leader lock acquired)");

        let leads: Vec<(Uuid, String)> = match sqlx::query(
            r#"
            SELECT DISTINCT tenant_id, company_domain
            FROM crm_interactions
            WHERE company_domain IS NOT NULL
            LIMIT 1000
            "#,
        )
        .fetch_all(&pool)
        .await
        {
            Ok(rows) => rows
                .iter()
                .map(|r| (r.get("tenant_id"), r.get("company_domain")))
                .collect(),
            Err(e) => {
                error!("Nightly lead scorer: failed to fetch leads: {}", e);
                let _ = lock_tx.commit().await;
                continue;
            }
        };

        let mut redis_conn = match redis_client.get_multiplexed_async_connection().await {
            Ok(c) => c,
            Err(e) => {
                error!("Nightly lead scorer: Redis unavailable: {}", e);
                let _ = lock_tx.commit().await;
                continue;
            }
        };

        let total = leads.len();
        let mut updated = 0usize;

        for (tenant_id, domain) in leads {
            let clickstream_key = format!("clickstream:{}:{}", tenant_id, domain);
            let page_views: u32 = redis_conn
                .scard::<_, u32>(&clickstream_key)
                .await
                .unwrap_or(0);

            let last_seen_key = format!("clickstream:last_seen:{}:{}", tenant_id, domain);
            let last_seen_ts: Option<i64> = redis_conn.get(&last_seen_key).await.unwrap_or(None);
            let days_since = last_seen_ts
                .map(|ts| ((Utc::now().timestamp() - ts) as f64 / 86_400.0).max(0.0))
                .unwrap_or(30.0);

            let mut tx = match crate::db::begin_rls_tx(&pool, tenant_id).await {
                Ok(t) => t,
                Err(e) => {
                    warn!(tenant_id = %tenant_id, "Failed to open RLS tx for lead scoring: {:?}", e);
                    continue;
                }
            };

            let hist_row = sqlx::query(
                r#"
                SELECT
                    COUNT(*) AS total_interactions,
                    COUNT(*) FILTER (WHERE type = 'demo') AS demo_count
                FROM crm_interactions
                WHERE tenant_id = $1 AND company_domain = $2
                "#,
            )
            .bind(tenant_id)
            .bind(&domain)
            .fetch_optional(&mut *tx)
            .await;

            // Preserve prior firmographic scores so nightly rescoring does not erase them
            let prev_factors: Option<serde_json::Value> = sqlx::query_scalar(
                "SELECT scoring_factors FROM ai_lead_scores WHERE tenant_id = $1 AND company_domain = $2 LIMIT 1"
            )
            .bind(tenant_id)
            .bind(&domain)
            .fetch_optional(&mut *tx)
            .await
            .ok()
            .flatten();

            let preserved_size = prev_factors
                .as_ref()
                .and_then(|v| v.get("company_size_score"))
                .and_then(|v| v.as_f64())
                .unwrap_or_else(|| LeadScorer::score_company_size(None));
            let preserved_industry = prev_factors
                .as_ref()
                .and_then(|v| v.get("industry_fit_score"))
                .and_then(|v| v.as_f64())
                .unwrap_or_else(|| LeadScorer::score_industry(None));

            let (total_int, demo_cnt): (i64, i64) = hist_row
                .ok()
                .flatten()
                .map(|r| (
                    r.try_get("total_interactions").unwrap_or(0i64),
                    r.try_get("demo_count").unwrap_or(0i64),
                ))
                .unwrap_or((0, 0));

            let factors = ScoringFactors {
                page_view_score:             LeadScorer::score_page_views(page_views),
                recency_score:               LeadScorer::score_recency(days_since),
                company_size_score:          preserved_size,
                industry_fit_score:          preserved_industry,
                historical_engagement_score: ((total_int as f64 * 10.0) + (demo_cnt as f64 * 20.0)).min(100.0),
            };

            let score = LeadScorer::composite(&factors);
            let conv  = LeadScorer::conversion_probability(score);
            let rec   = LeadScorer::recommendation(score);

            let result = sqlx::query(
                r#"
                INSERT INTO ai_lead_scores (
                    id, tenant_id, company_domain, score,
                    conversion_probability, recommendation, scoring_factors, updated_at
                ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
                ON CONFLICT (tenant_id, company_domain)
                DO UPDATE SET
                    score                  = EXCLUDED.score,
                    conversion_probability = EXCLUDED.conversion_probability,
                    recommendation         = EXCLUDED.recommendation,
                    scoring_factors        = EXCLUDED.scoring_factors,
                    updated_at             = EXCLUDED.updated_at
                "#,
            )
            .bind(Uuid::new_v4())
            .bind(tenant_id)
            .bind(&domain)
            .bind(score)
            .bind(conv)
            .bind(rec)
            .bind(serde_json::to_value(&factors).unwrap_or_default())
            .bind(Utc::now())
            .execute(&mut *tx)
            .await;

            match result {
                Ok(_) => {
                    if tx.commit().await.is_ok() {
                        updated += 1;
                    }
                }
                Err(e) => warn!(tenant_id = %tenant_id, domain = %domain, "Failed to update lead score: {}", e),
            }
        }
        let _ = lock_tx.commit().await;

        info!(
            "Nightly lead scoring complete: {}/{} leads updated",
            updated, total
        );
    }
}

// ============================================================================
// Migration guard — run this in main.rs alongside sqlx::migrate!()
// ============================================================================

/// Creates the `ai_lead_scores` table if it does not already exist.
/// Safe to call repeatedly — uses IF NOT EXISTS.
pub async fn run_lead_scoring_migrations(pool: &PgPool) -> Result<(), AppError> {
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS ai_lead_scores (
            id                     UUID PRIMARY KEY DEFAULT gen_random_uuid(),
            tenant_id              UUID NOT NULL,
            company_domain         VARCHAR(255) NOT NULL,
            score                  FLOAT NOT NULL,
            conversion_probability FLOAT,
            recommendation         VARCHAR(64),
            scoring_factors        JSONB,
            updated_at             TIMESTAMPTZ NOT NULL DEFAULT NOW(),
            UNIQUE (tenant_id, company_domain)
        );
        CREATE INDEX IF NOT EXISTS idx_lead_scores_tenant_score
            ON ai_lead_scores (tenant_id, score DESC);
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| {
        error!("Lead scoring migration failed: {}", e);
        AppError::Database(e)
    })?;

    info!("ai_lead_scores table ready");
    Ok(())
}

// ============================================================================
// Unit Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_page_view_scoring_caps_at_100() {
        assert_eq!(LeadScorer::score_page_views(45), 100.0);
        assert_eq!(LeadScorer::score_page_views(200), 100.0);
    }

    #[test]
    fn test_page_view_scoring_below_cap() {
        let score = LeadScorer::score_page_views(9); // 9/45 * 100 = 20
        assert!((score - 20.0).abs() < 0.01);
    }

    #[test]
    fn test_recency_same_day() {
        assert_eq!(LeadScorer::score_recency(0.5), 100.0);
    }

    #[test]
    fn test_recency_stale_lead() {
        assert_eq!(LeadScorer::score_recency(60.0), 10.0);
    }

    #[test]
    fn test_company_size_enterprise() {
        assert_eq!(LeadScorer::score_company_size(Some("enterprise")), 100.0);
    }

    #[test]
    fn test_conversion_probability_high_score() {
        let p = LeadScorer::conversion_probability(98.5);
        assert!(p >= 0.85, "Expected >= 0.85, got {}", p);
    }

    #[test]
    fn test_recommendation_immediate_outreach() {
        assert_eq!(LeadScorer::recommendation(98.5), "immediate_outreach");
    }

    #[test]
    fn test_recommendation_monitor() {
        assert_eq!(LeadScorer::recommendation(20.0), "monitor_and_wait");
    }

    #[test]
    fn test_composite_score_clamped() {
        let factors = ScoringFactors {
            page_view_score: 100.0,
            recency_score: 100.0,
            company_size_score: 100.0,
            industry_fit_score: 100.0,
            historical_engagement_score: 100.0,
        };
        let score = LeadScorer::composite(&factors);
        assert_eq!(score, 100.0);
    }

    #[test]
    fn test_composite_score_weighted() {
        let factors = ScoringFactors {
            page_view_score: 100.0,       // 30%
            recency_score: 0.0,           // 20%
            company_size_score: 0.0,      // 20%
            industry_fit_score: 0.0,      // 15%
            historical_engagement_score: 0.0, // 15%
        };
        let score = LeadScorer::composite(&factors);
        assert!((score - 30.0).abs() < 0.01);
    }
}

