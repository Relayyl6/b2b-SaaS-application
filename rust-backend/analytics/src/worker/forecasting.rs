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

async fn forecast_inventory(
    pool: &PgPool,
    publisher: &RabbitPublisher,
) -> Result<(), Box<dyn std::error::Error>> {
    let forecasts = sqlx::query(
        r#"
        WITH daily AS (
            SELECT
                tenant_id,
                product_id,
                day,
                COALESCE(restocked_qty, 0) - COALESCE(deducted_qty, 0) as net_change
            FROM analytics.inventory_daily
            WHERE day >= NOW() - INTERVAL '30 days'
        ),
        cumulative AS (
            SELECT
                tenant_id,
                product_id,
                day,
                EXTRACT(EPOCH FROM day)::float8 / 86400.0 as x,
                SUM(net_change) OVER (PARTITION BY tenant_id, product_id ORDER BY day) as running_stock
            FROM daily
        ),
        regression AS (
            SELECT
                tenant_id,
                product_id,
                regr_slope(running_stock, x) as slope,
                COUNT(*) as n
            FROM cumulative
            GROUP BY tenant_id, product_id
            HAVING COUNT(*) > 1
        ),
        current_stock AS (
            SELECT tenant_id, product_id,
                   SUM(COALESCE(restocked_qty, 0)) - SUM(COALESCE(deducted_qty, 0)) as stock
            FROM analytics.inventory_daily
            GROUP BY tenant_id, product_id
        )
        SELECT
            r.tenant_id,
            r.product_id,
            r.slope,
            cs.stock as current_stock
        FROM regression r
        JOIN current_stock cs ON cs.tenant_id = r.tenant_id AND cs.product_id = r.product_id
        WHERE r.slope < 0 AND cs.stock > 0
        "#,
    )
    .fetch_all(pool)
    .await?;

    for row in forecasts {
        let tenant_id: Uuid = row.get("tenant_id");
        let product_id: i64 = row.get("product_id");
        let slope: f64 = row.get("slope");
        let current_stock: i64 = row.get("current_stock");

        let days_to_zero = current_stock as f64 / (-slope);
        if days_to_zero <= 7.0 {
            info!(
                "Tenant {} product {} forecast to run out in {:.1} days",
                tenant_id, product_id, days_to_zero
            );
            let ev = Event {
                id: Some(Uuid::new_v4()),
                tenant_id: Some(tenant_id),
                event_type: "inventory.depletion_warning".to_string(),
                event_timestamp: Some(Utc::now()),
                data: json!({
                    "tenant_id": tenant_id,
                    "product_id": product_id,
                    "days_to_zero": days_to_zero,
                    "current_stock": current_stock,
                    "daily_depletion_rate": -slope,
                }),
            };
            if let Err(e) = publisher.publish(ev).await {
                error!("Failed to publish depletion warning: {}", e);
            }
        }
    }

    Ok(())
}