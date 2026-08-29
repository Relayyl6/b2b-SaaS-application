use serde_json::Value;
<<<<<<< HEAD
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;
use chrono::Utc;
use crate::models::OutboxEvent;
=======
use sqlx::{PgPool, Postgres, Transaction, FromRow};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use crate::models::{OutboxEvent, OutboxStatus};
>>>>>>> eac663331d34137c4223482489047e4a77fa5213

pub struct OutboxService {
    pool: PgPool,
}

impl OutboxService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create_event(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        event_type: &str,
        payload: Value,
    ) -> Result<Uuid, sqlx::Error> {
        let id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query(
            r#"
            INSERT INTO outbox_events (id, event_type, payload, status, created_at)
            VALUES ($1, $2, $3, 'pending', $4)
            "#,
        )
        .bind(id)
        .bind(event_type)
        .bind(payload)
        .bind(now)
        .execute(&mut **tx)
        .await?;

        Ok(id)
    }

    pub async fn publish_pending_events(&self) -> Result<Vec<OutboxEvent>, sqlx::Error> {
        let events = sqlx::query_as::<_, OutboxEvent>(
            r#"
            SELECT * FROM outbox_events
            WHERE status = 'pending'
            ORDER BY created_at ASC
            LIMIT 100
            "#
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(events)
    }
}
