#![allow(unused)]
#![allow(ambiguous_glob_reexports)]

pub mod ai_domain_handlers;
pub mod ai_handlers;
pub mod ai_ml_engines;
pub mod analytics_domain_handlers;
pub mod analytics_handlers;
pub mod catalog_handlers;
pub mod catalog_intelligence;
pub mod commerce_handlers;
pub mod crm_handlers;
pub mod crm_intelligence;
pub mod data_handlers;
pub mod dynamic_pricing;
pub mod growth_handlers;
pub mod infrastructure_handlers;
pub mod lead_scoring;
pub mod missing_models;
pub mod procurement_handlers;
pub mod recommendations_crud;
pub mod rfq_handlers;
pub mod security_handlers;
pub mod support_handlers;

pub use ai_domain_handlers::*;
pub use ai_handlers::*;
pub use ai_ml_engines::*;
pub use analytics_domain_handlers::*;
pub use analytics_handlers::*;
pub use catalog_handlers::*;
pub use catalog_intelligence::*;
pub use commerce_handlers::*;
pub use crm_handlers::*;
pub use crm_intelligence::*;
pub use data_handlers::*;
pub use dynamic_pricing::*;
pub use growth_handlers::*;
pub use infrastructure_handlers::*;
pub use lead_scoring::{nightly_lead_scoring_worker, run_lead_scoring_migrations, score_lead};
pub use missing_models::*;
pub use procurement_handlers::*;
pub use recommendations_crud::{
    create_recommendation_config, delete_recommendation_config, get_recommendation_config,
    list_recommendation_configs, update_recommendation_config,
};
pub use rfq_handlers::*;
pub use security_handlers::*;
pub use support_handlers::*;

use crate::cache::CacheService;
use platform::errors::AppError;
use reqwest::Client;
use serde_json::json;
use sha2::{Digest, Sha256};
use tracing::error;
use uuid::Uuid;

const EMBEDDING_DIMENSION: usize = 384;

/// Shared ML/CV HTTP client with tenant-scoped embedding cache — construct ONCE at startup
/// and inject via `web::Data<AIService>`.
#[derive(Clone)]
pub struct AIService {
    cache: CacheService,
    client: Client,
    ml_endpoint: String,
    cv_endpoint: String,
}

impl AIService {
    pub fn new(ml_endpoint: String, cv_endpoint: String) -> Self {
        Self {
            cache: CacheService::new(),
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .pool_max_idle_per_host(10)
                .build()
                .expect("Failed to create HTTP client"),
            ml_endpoint,
            cv_endpoint,
        }
    }

    pub async fn get_embedding(&self, tenant_id: Uuid, text: &str) -> Result<Vec<f32>, AppError> {
        if text.trim().is_empty() {
            return Err(AppError::BadRequest("query text cannot be empty".to_string()));
        }

        let mut hasher = Sha256::new();
        hasher.update(text.as_bytes());
        let text_hash = format!("{:x}", hasher.finalize());
        let cache_key = format!("embedding:{}", text_hash);

        if let Some(cached) = self.cache.get_scoped(tenant_id, &cache_key).await {
            if let Ok(embedding) = serde_json::from_str(&cached) {
                return Ok(embedding);
            }
        }

        let response = self
            .client
            .post(&format!("{}/embed", self.ml_endpoint))
            .header("X-Tenant-Id", tenant_id.to_string())
            .json(&json!({ "text": text }))
            .send()
            .await
            .map_err(|e| {
                error!(tenant_id = %tenant_id, error = %e, "Embedding request to ML service failed");
                AppError::Internal
            })?;

        if !response.status().is_success() {
            let status = response.status();
            error!(tenant_id = %tenant_id, status = %status, "Embedding service returned non-2xx");
            return Err(AppError::Internal);
        }

        let result: serde_json::Value = response.json().await.map_err(|e| {
            error!(tenant_id = %tenant_id, error = %e, "Failed to parse embedding response");
            AppError::Internal
        })?;

        let embedding: Vec<f32> = result["embedding"]
            .as_array()
            .ok_or(AppError::Internal)?
            .iter()
            .filter_map(|v| v.as_f64().map(|f| f as f32))
            .collect();

        if embedding.len() != EMBEDDING_DIMENSION {
            error!(
                tenant_id = %tenant_id,
                expected = EMBEDDING_DIMENSION,
                actual = embedding.len(),
                "Embedding dimension mismatch"
            );
            return Err(AppError::Internal);
        }

        if let Ok(json) = serde_json::to_string(&embedding) {
            self.cache.set_scoped(tenant_id, &cache_key, &json, 3600).await;
        }

        Ok(embedding)
    }
}
