use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::PgExecutor;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct LedgerEntry {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub payment_intent_id: Uuid,
    pub debit_account: String,
    pub credit_account: String,
    pub amount_cents: i64,
    pub currency: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

pub async fn record_transfer<'a, E>(
    executor: E,
    tenant_id: Uuid,
    payment_intent_id: Uuid,
    debit_account: &str,
    credit_account: &str,
    amount_cents: i64,
    currency: &str,
    description: &str,
) -> Result<LedgerEntry, sqlx::Error>
where
    E: PgExecutor<'a>,
{
    sqlx::query_as::<_, LedgerEntry>(
        r#"
        INSERT INTO payment_ledger (
            id, tenant_id, payment_intent_id, debit_account, credit_account,
            amount_cents, currency, description, created_at
        ) VALUES (
            gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, NOW()
        )
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(payment_intent_id)
    .bind(debit_account)
    .bind(credit_account)
    .bind(amount_cents)
    .bind(currency)
    .bind(description)
    .fetch_one(executor)
    .await
}
