use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tracing::{info, error};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct PaymentsEvent {
    pub event_id: Uuid,
    pub event_type: String,
    pub aggregate_id: Uuid,
    pub payload: Value,
    pub timestamp: DateTime<Utc>,
}

impl PaymentsEvent {
    pub fn new(event_type: &str, aggregate_id: Uuid, payload: Value) -> Self {
        Self {
            event_id: Uuid::new_v4(),
            event_type: event_type.to_string(),
            aggregate_id,
            payload,
            timestamp: Utc::now(),
        }
    }
}

