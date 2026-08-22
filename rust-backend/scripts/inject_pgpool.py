import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\api-gateway\src\main.rs"
with open(path, "r", encoding="utf-8") as f:
    content = f.read()

# Add sqlx import
content = content.replace("use actix_web::{web, App, HttpServer, HttpResponse};", 
                          "use actix_web::{web, App, HttpServer, HttpResponse};\nuse sqlx::postgres::PgPoolOptions;")

# Add PostgreSQL connection logic
pg_logic = """
    // Connect to PostgreSQL
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://commerce_user:commerce_secret@127.0.0.1:5432/commerce_shared".to_string());
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&db_url)
        .await
        .expect("Failed to connect to PostgreSQL");
    println!("✅ Gateway connected to PostgreSQL Database");

    let gateway_pool = pool.clone();
    let gateway_redis = redis_client.clone();

    HttpServer::new(move || {
"""
content = re.sub(r"\s*HttpServer::new\(move \|\| \{", pg_logic, content)

# Inject app_data
app_data_logic = """        App::new()
            .app_data(web::Data::new(gateway_pool.clone()))
            .app_data(web::Data::new(gateway_redis.clone()))"""
content = content.replace("        App::new()", app_data_logic)

with open(path, "w", encoding="utf-8") as f:
    f.write(content)

print("Injected PgPool into api-gateway/src/main.rs")
