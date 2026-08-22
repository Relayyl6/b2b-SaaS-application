import re

path = r"c:\Users\USER\Documents\Previous\E-commerce\b2b-SaaS-application\rust-backend\tenant-management\src\handlers.rs"

with open(path, "r", encoding="utf-8") as f:
    content = f.read()

new_handler = """pub async fn generate_api_key_handler(
    pool: web::Data<PgPool>,
    redis_client: web::Data<redis::Client>,
    req: web::Json<GenerateKeyRequest>,
) -> impl Responder {
    let api_key = auth::generate_api_key(&req.key_type, &req.environment);
    let new_id = uuid::Uuid::new_v4();

    // 1. Source of Truth: Save to PostgreSQL
    let row = sqlx::query(
        r#"
        INSERT INTO api_keys (id, tenant_id, name, key_prefix, key_hash, key_type, environment, scopes)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        "#
    )
    .bind(new_id)
    .bind(req.tenant_id)
    .bind(&req.name)
    .bind(&api_key.prefix)
    .bind(&api_key.hash)
    .bind(&req.key_type)
    .bind(&req.environment)
    .bind(&req.scopes)
    .execute(pool.get_ref())
    .await;

    if row.is_err() {
        return HttpResponse::InternalServerError().body("Database error");
    }

    // 2. The Production Sync: Write-Through Cache to Redis
    let record = serde_json::json!({
        "id": new_id,
        "tenant_id": req.tenant_id,
        "key_prefix": api_key.prefix,
        "key_hash": api_key.hash,
        "permissions": req.scopes,
        "rate_limit_override": None::<u64>,
        "is_active": true
    });

    if let Ok(mut conn) = redis_client.get_multiplexed_async_connection().await {
        // The Gateway looks for `api_key:{plaintext_key}`
        let redis_key = format!("api_key:{}", api_key.plaintext);
        let _: Result<(), _> = redis::cmd("SET")
            .arg(&redis_key)
            .arg(record.to_string())
            .query_async(&mut conn)
            .await;
    }

    // 3. Return plaintext key exactly once to the user
    HttpResponse::Created().json(GenerateKeyResponse {
        plaintext_key: api_key.plaintext,
        prefix: api_key.prefix,
        key_type: req.key_type.clone(),
        environment: req.environment.clone(),
    })
}"""

content = re.sub(
    r"pub async fn generate_api_key_handler.*?match row \{.*?}", 
    new_handler, 
    content, 
    flags=re.DOTALL
)

with open(path, "w", encoding="utf-8") as f:
    f.write(content)

print("Injected production Redis Write-Through Cache logic!")
