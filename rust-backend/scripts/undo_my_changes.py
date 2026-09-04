# Revert handlers/mod.rs - undo 'pub async fn process_cart_recovery_worker'
with open('analytics/src/handlers/mod.rs', 'r', encoding='utf-8') as f:
    mod = f.read()
mod = mod.replace('pub async fn process_cart_recovery_worker', 'async fn process_cart_recovery_worker')
with open('analytics/src/handlers/mod.rs', 'w', encoding='utf-8') as f:
    f.write(mod)

# Revert worker/consumer.rs - undo type annotation
with open('analytics/src/worker/consumer.rs', 'r', encoding='utf-8') as f:
    cons = f.read()
cons = cons.replace(
    'let (db_res, redis_res, advanced_res): (Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>) = process_event(pool, redis_client, &analytics_event).await;',
    'let (db_res, redis_res, advanced_res) = process_event(pool, redis_client, &analytics_event).await;'
)
with open('analytics/src/worker/consumer.rs', 'w', encoding='utf-8') as f:
    f.write(cons)

# Revert worker/redis_consumer.rs - undo type annotation
with open('analytics/src/worker/redis_consumer.rs', 'r', encoding='utf-8') as f:
    rcons = f.read()
rcons = rcons.replace(
    'let (db_res, redis_res, advanced_res): (Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>) = process_event(pool, redis_client, &analytics_event).await;',
    'let (db_res, redis_res, advanced_res) = process_event(pool, redis_client, &analytics_event).await;'
)
with open('analytics/src/worker/redis_consumer.rs', 'w', encoding='utf-8') as f:
    f.write(rcons)

print("All reverted")
