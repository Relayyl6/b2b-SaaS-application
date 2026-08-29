use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;
<<<<<<< HEAD
use tenant_management::auth;
=======
use platform::auth;
>>>>>>> eac663331d34137c4223482489047e4a77fa5213

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Starting CI/CD Production Database Seed...");

    // 1. Connect to PostgreSQL and Redis
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "postgres://commerce_user:commerce_secret@127.0.0.1:5432/commerce_shared".to_string());
    let pool = PgPoolOptions::new().connect(&db_url).await?;
    
    let redis_url = std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".to_string());
    let redis_client = redis::Client::open(redis_url)?;
    let mut redis_conn = redis_client.get_multiplexed_async_connection().await?;

    println!("✅ Connected to Infrastructure.");

    // 2. Define the Super Admin
    let admin_tenant_id = Uuid::parse_str("11111111-1111-1111-1111-111111111111").unwrap();
    
    // 3. Generate a secure, deterministic Key for internal microservices
    // In reality, you'd pull a secure static string from AWS Secrets Manager here.
    let api_key = auth::generate_api_key("live", "production");
    let new_id = Uuid::new_v4();

    println!("🔐 Injecting Super Admin Key Hash into PostgreSQL...");
    // 4. Seed Postgres
    sqlx::query(
        r#"
        INSERT INTO api_keys (id, tenant_id, name, key_prefix, key_hash, key_type, environment, is_active)
        VALUES ($1, $2, 'Super Admin Internal Key', $3, $4, 'live', 'production', true)
        "#
    )
    .bind(new_id)
    .bind(admin_tenant_id)
    .bind(&api_key.prefix)
    .bind(&api_key.hash)
    .execute(&pool)
    .await?;

    println!("⚡ Pushing Super Admin Key to Redis Cache...");
    // 5. Seed Redis
    let record = serde_json::json!({
        "id": new_id,
        "tenant_id": admin_tenant_id,
        "key_prefix": api_key.prefix,
        "key_hash": api_key.hash,
        "permissions": ["all"],
        "is_active": true
    });

    let redis_key = format!("api_key:{}", api_key.plaintext);
    redis::cmd("SET")
        .arg(&redis_key)
        .arg(record.to_string())
<<<<<<< HEAD
        .query_async::<_, ()>(&mut redis_conn)
=======
        .query_async(&mut redis_conn)
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
        .await?;

    println!("🎉 SEED COMPLETE! Internal Microservices can now use this key:");
    println!("Authorization: ApiKey {}", api_key.plaintext);

    Ok(())
}
