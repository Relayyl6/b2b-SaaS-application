import re

# Fix lib.rs
with open('analytics/src/lib.rs', 'r', encoding='utf-8') as f:
    lib = f.read()

if 'pub mod events_pipeline;' not in lib:
    lib = "pub mod events_pipeline;\n" + lib
    with open('analytics/src/lib.rs', 'w', encoding='utf-8') as f:
        f.write(lib)

# Fix handlers/mod.rs process_cart_recovery_worker visibility
with open('analytics/src/handlers/mod.rs', 'r', encoding='utf-8') as f:
    mod = f.read()
mod = mod.replace('async fn process_cart_recovery_worker', 'pub async fn process_cart_recovery_worker')
with open('analytics/src/handlers/mod.rs', 'w', encoding='utf-8') as f:
    f.write(mod)

# Fix main.rs
with open('analytics/src/main.rs', 'r', encoding='utf-8') as f:
    main_rs = f.read()

# Add imports if not there
if 'use analytics::publisher::RabbitPublisher;' not in main_rs:
    imports = '''
use analytics::publisher::RabbitPublisher;
use apalis_sql::postgres::PostgresStorage;
use apalis::prelude::{Monitor, WorkerBuilder, WorkerFactoryFn};
use analytics::handlers::{process_cart_recovery_worker, CartRecoveryJob};
'''
    main_rs = imports + main_rs

# Fix pool definition
pool_def = r'''    let pool = PgPoolOptions::new\(\)
        \.max_connections\(5\)
        \.connect\(&db_url\)
        \.await
        \.expect\("postgres"\);'''

main_rs = re.sub(pool_def, '', main_rs)

pool_data_pos = main_rs.find('let pool_data = web::Data::new(pool.clone());')
if pool_data_pos != -1:
    # check if pool is already moved up
    if 'let pool = PgPoolOptions' not in main_rs[:pool_data_pos]:
        main_rs = main_rs[:pool_data_pos] + '''    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await
        .expect("postgres");\n''' + main_rs[pool_data_pos:]

# Fix ml_endpoint vs model_endpoint
main_rs = main_rs.replace('model_endpoint);', 'ml_endpoint.clone());')

# Fix .await type inference
main_rs = main_rs.replace('let rabbit_publisher = RabbitPublisher::new()\n        .await', 'let rabbit_publisher: RabbitPublisher = RabbitPublisher::new()\n        .await')
main_rs = main_rs.replace('worker.run().await.unwrap();', 'let _ = worker.run().await;')

with open('analytics/src/main.rs', 'w', encoding='utf-8') as f:
    f.write(main_rs)

# Also fix the type annotations in consumer.rs and redis_consumer.rs
with open('analytics/src/worker/consumer.rs', 'r', encoding='utf-8') as f:
    cons = f.read()
cons = cons.replace('let (db_res, redis_res, advanced_res) = process_event(pool, redis_client, &analytics_event).await;', 'let (db_res, redis_res, advanced_res): (Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>) = process_event(pool, redis_client, &analytics_event).await;')
with open('analytics/src/worker/consumer.rs', 'w', encoding='utf-8') as f:
    f.write(cons)

with open('analytics/src/worker/redis_consumer.rs', 'r', encoding='utf-8') as f:
    rcons = f.read()
rcons = rcons.replace('let (db_res, redis_res, advanced_res) = process_event(pool, redis_client, &analytics_event).await;', 'let (db_res, redis_res, advanced_res): (Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>, Result<bool, platform::errors::AppError>) = process_event(pool, redis_client, &analytics_event).await;')
with open('analytics/src/worker/redis_consumer.rs', 'w', encoding='utf-8') as f:
    f.write(rcons)

print("Fixed main.rs, lib.rs, consumer.rs")
