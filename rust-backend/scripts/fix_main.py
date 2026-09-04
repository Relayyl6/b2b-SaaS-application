import re

# Fix lib.rs
with open('analytics/src/lib.rs', 'r') as f:
    lib = f.read()

lib = "pub mod events_pipeline;\n" + lib
with open('analytics/src/lib.rs', 'w') as f:
    f.write(lib)

# Fix handlers/mod.rs process_cart_recovery_worker visibility
with open('analytics/src/handlers/mod.rs', 'r') as f:
    mod = f.read()
mod = mod.replace('async fn process_cart_recovery_worker', 'pub async fn process_cart_recovery_worker')
with open('analytics/src/handlers/mod.rs', 'w') as f:
    f.write(mod)

# Fix main.rs
with open('analytics/src/main.rs', 'r') as f:
    main_rs = f.read()

# Add imports
imports = '''
use analytics::publisher::RabbitPublisher;
use apalis_sql::postgres::PostgresStorage;
use apalis::prelude::{Monitor, WorkerBuilder, WorkerFactoryFn};
use analytics::handlers::{process_cart_recovery_worker, CartRecoveryJob};
'''
main_rs = imports + main_rs

# Fix pool definition
# We want to move let pool = PgPoolOptions... up before let pool_data = ...
# Let's just find the pool block and move it.
pool_def = r'''    let pool = PgPoolOptions::new\(\)
        \.max_connections\(5\)
        \.connect\(&db_url\)
        \.await
        \.expect\("postgres"\);'''

main_rs = re.sub(pool_def, '', main_rs)

pool_data_pos = main_rs.find('let pool_data = web::Data::new(pool.clone());')
if pool_data_pos != -1:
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

with open('analytics/src/main.rs', 'w') as f:
    f.write(main_rs)

print("Fixed main.rs and lib.rs")
