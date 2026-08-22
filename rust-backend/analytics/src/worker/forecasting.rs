use sqlx::PgPool;
use tokio::time::{interval, Duration};
use tracing::{info, error};
use serde_json::json;
use crate::models::Event;
use crate::publisher::publish_example_event;
use chrono::Utc;
use uuid::Uuid;

pub async fn run_forecaster(pool: PgPool) {
    let mut ticker = interval(Duration::from_secs(3600 * 24)); // runs daily
    loop {
        ticker.tick().await;
        info!("Running inventory depletion forecaster...");
        if let Err(e) = forecast_inventory(&pool).await {
            error!("Error running forecaster: {:?}", e);
        }
    }
}

use sqlx::Row;

async fn forecast_inventory(pool: &PgPool) -> Result<(), Box<dyn std::error::Error>> {
    let records = sqlx::query(
        r#"
        SELECT day, product_id,
               COALESCE(restocked_qty, 0) as restocked_qty,
               COALESCE(deducted_qty, 0) as deducted_qty
        FROM analytics.inventory_daily
        WHERE day >= NOW() - INTERVAL '30 days'
        ORDER BY product_id, day ASC
        "#
    )
    .fetch_all(pool)
    .await?;
    
    use std::collections::HashMap;
    let mut product_data: HashMap<i64, Vec<(i64, i64)>> = HashMap::new(); 
    
    let mut day_mapping: HashMap<chrono::NaiveDateTime, i64> = HashMap::new();
    let mut day_index_counter = 0;
    
    for row in records {
        let ts: chrono::NaiveDateTime = row.get("day");
        let idx = *day_mapping.entry(ts).or_insert_with(|| {
            day_index_counter += 1;
            day_index_counter
        });
        
        let restocked: Option<i64> = row.get("restocked_qty");
        let deducted: Option<i64> = row.get("deducted_qty");
        let net = restocked.unwrap_or(0) - deducted.unwrap_or(0);
        let p_id: Option<i64> = row.get("product_id");
        product_data.entry(p_id.unwrap_or(0)).or_default().push((idx, net));
    }
    
    for (product_id, changes) in product_data {
        let mut n = 0.0;
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut sum_xx = 0.0;
        let mut sum_xy = 0.0;
        
        let mut cumulative_stock = 0.0; 
        
        for (x_val, net_change) in changes {
            cumulative_stock += net_change as f64;
            let x = x_val as f64;
            let y = cumulative_stock;
            
            n += 1.0;
            sum_x += x;
            sum_y += y;
            sum_xx += x * x;
            sum_xy += x * y;
        }
        
        if n > 1.0 {
            let denominator = (n * sum_xx) - (sum_x * sum_x);
            if denominator != 0.0 {
                let m = ((n * sum_xy) - (sum_x * sum_y)) / denominator;
                
                if m < 0.0 {
                    let total_stock_row = sqlx::query(
                        r#"
                        SELECT 
                            (sum(COALESCE(restocked_qty, 0)) - sum(COALESCE(deducted_qty, 0)))::bigint as current_stock
                        FROM analytics.inventory_daily
                        WHERE product_id = $1
                        "#
                    ).bind(product_id).fetch_one(pool).await?;
                    
                    let current_stock_val: Option<i64> = total_stock_row.get("current_stock");
                    let current_stock = current_stock_val.unwrap_or(0) as f64;
                    
                    if current_stock > 0.0 {
                        let days_to_zero = current_stock / (-m);
                        if days_to_zero <= 7.0 {
                            info!("Product {} forecast to run out in {} days!", product_id, days_to_zero);
                            let ev = Event {
                                id: Some(Uuid::new_v4()),
                                tenant_id: None,
                                event_type: "inventory.depletion_warning".to_string(),
                                event_timestamp: Some(Utc::now()),
                                data: json!({
                                    "product_id": product_id,
                                    "days_to_zero": days_to_zero,
                                    "current_stock": current_stock,
                                    "daily_depletion_rate": -m,
                                })
                            };
                            if let Err(e) = publish_example_event(ev).await {
                                error!("Failed to publish depletion warning: {}", e);
                            }
                        }
                    }
                }
            }
        }
    }
    
    Ok(())
}
