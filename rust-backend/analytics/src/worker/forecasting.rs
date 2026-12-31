// worker/forecasting.rs
use sqlx::PgPool;
use tokio::time::{interval, Duration};
use tracing::{info, error};
use serde_json::json;
use crate::models::Event;
use crate::publisher::RabbitPublisher;   // was: publish_example_event
use chrono::Utc;
use uuid::Uuid;
use sqlx::Row;

// Publisher is now injected, not constructed per-call and not called via
// a free function that dials its own connection.
pub async fn run_forecaster(pool: PgPool, publisher: RabbitPublisher) {
    let mut ticker = interval(Duration::from_secs(3600 * 24));
    loop {
        ticker.tick().await;
        info!("Running inventory depletion forecaster...");
        if let Err(e) = forecast_inventory(&pool, &publisher).await {
            error!("Error running forecaster: {:?}", e);
        }
    }
}

const FORECASTER_LOCK_KEY: i64 = 0x414E_414C_0004;

async fn forecast_inventory(
    pool: &PgPool,
    publisher: &RabbitPublisher,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(mut lock_tx) = crate::db::try_acquire_job_lock(pool, FORECASTER_LOCK_KEY).await? else {
        return Ok(());
    };

    let forecasts = sqlx::query(
        r#"
        WITH recent_burn AS (
            SELECT
                tenant_id,
                product_id,
                (SUM(COALESCE(deducted_qty, 0)) - SUM(COALESCE(restocked_qty, 0)))::float8 / 30.0 AS daily_burn_rate
            FROM analytics.inventory_daily
            WHERE day >= NOW() - INTERVAL '30 days'
            GROUP BY tenant_id, product_id
        ),
        current_stock AS (
            SELECT
                tenant_id,
                product_id,
                SUM(COALESCE(restocked_qty, 0)) - SUM(COALESCE(deducted_qty, 0)) AS stock
            FROM analytics.inventory_daily
            GROUP BY tenant_id, product_id
        )
        SELECT
            rb.tenant_id,
            rb.product_id,
            rb.daily_burn_rate,
            cs.stock AS current_stock
        FROM recent_burn rb
        JOIN current_stock cs ON cs.tenant_id = rb.tenant_id AND cs.product_id = rb.product_id
        WHERE rb.daily_burn_rate > 1e-6 AND cs.stock > 0
        LIMIT 1000
        "#,
    )
    .fetch_all(&mut *lock_tx)
    .await?;

    let alert_bucket = Utc::now().format("%Y-%m-%d").to_string();

    for row in forecasts {
        let tenant_id: Uuid = row.get("tenant_id");
        let product_id: Uuid = row.get("product_id");
        let daily_burn_rate: f64 = row.get("daily_burn_rate");
        let current_stock: i64 = row.get("current_stock");

        if !daily_burn_rate.is_finite() || daily_burn_rate <= 1e-6 {
            continue;
        }
        let days_to_zero = current_stock as f64 / daily_burn_rate;
        if days_to_zero.is_finite() && days_to_zero <= 7.0 {
            info!(
                tenant_id = %tenant_id,
                product_id = %product_id,
                days_to_zero = days_to_zero,
                "Product forecast to deplete within 7 days"
            );
            let deterministic_id = Uuid::new_v5(
                &Uuid::NAMESPACE_OID,
                format!("depletion:{}:{}:{}", tenant_id, product_id, alert_bucket).as_bytes(),
            );
            let ev = Event {
                id: Some(deterministic_id),
                tenant_id: Some(tenant_id),
                event_type: "inventory.depletion_warning".to_string(),
                event_timestamp: Some(Utc::now()),
                data: json!({
                    "id": deterministic_id,
                    "tenant_id": tenant_id,
                    "product_id": product_id,
                    "days_to_zero": days_to_zero,
                    "current_stock": current_stock,
                    "daily_depletion_rate": daily_burn_rate,
                }),
            };
            if let Err(e) = publisher.publish(ev).await {
                error!(tenant_id = %tenant_id, product_id = %product_id, error = %e, "Failed to publish depletion warning");
            }
        }
    }

    lock_tx.commit().await?;
    Ok(())
}