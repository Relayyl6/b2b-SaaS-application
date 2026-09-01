use serde_json::Value;
use sqlx::PgPool;
use std::env;
use platform::rabbitmq;
use tracing::{info, error, warn};

pub async fn listen_to_events(pool: PgPool) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let amqp_url = env::var("RABBITMQ_URL").unwrap_or_else(|_| "amqp://guest:guest@localhost:5672".to_string());
    let consumer = env::var("CONSUMER_NAME").unwrap_or_else(|_| "tenant-management-1".to_string());
    
    let events = &["tenant.subscription.updated"];

    rabbitmq::consume_events(
        &amqp_url,
        "billing-exchange",
        "tenant-management-billing-queue",
        "tenant.subscription.*",
        move |event_type, payload| {
            let pool = pool.clone();
            async move {
                
                if event_type == "tenant.subscription.updated" {
                    if let Some(tenant_id_str) = payload.get("tenant_id").and_then(|v| v.as_str()) {
                        if let Some(new_tier_str) = payload.get("new_tier").and_then(|v| v.as_str()) {
                            if let Ok(tenant_id) = uuid::Uuid::parse_str(tenant_id_str) {
                                info!("Updating tenant {} to tier {}", tenant_id, new_tier_str);
                                
                                // 1. Update the tenant tier
                                let update_res = sqlx::query("UPDATE tenants SET tier = , updated_at = NOW() WHERE id = ")
                                    .bind(new_tier_str)
                                    .bind(tenant_id)
                                    .execute(&pool)
                                    .await;
                                    
                                if let Err(e) = update_res {
                                    error!("Failed to update tenant tier in DB: {}", e);
                                }
                                
                                // 2. Event-Driven Revocation (Optimized)
                                // Instead of a heavy cron job sweeping the whole DB, we instantly revoke premium features 
                                // only for THIS specific tenant the exact millisecond they downgrade to Free.
                                if new_tier_str.eq_ignore_ascii_case("free") {
                                    info!("Tenant {} downgraded to Free. Revoking active premium webhooks...", tenant_id);
                                    let revoke_query = r#"
                                        UPDATE webhook_configs wc
                                        SET active = false, updated_at = NOW()
                                        FROM suppliers s
                                        WHERE wc.supplier_id = s.id
                                          AND s.tenant_id = 
                                          AND wc.active = true
                                    "#;
                                    
                                    match sqlx::query(revoke_query).bind(tenant_id).execute(&pool).await {
                                        Ok(result) => {
                                            if result.rows_affected() > 0 {
                                                info!("Event Revocation: Successfully disabled {} premium webhooks.", result.rows_affected());
                                            }
                                        },
                                        Err(e) => error!("Failed to revoke webhooks for downgraded tenant: {}", e),
                                    }
                                }
                            }
                        }
                    }
                }
                
                Ok::<(), String>(())
            }
        },
    )
    .await?;

    Ok(())
}
