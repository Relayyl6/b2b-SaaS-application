use actix_web::HttpRequest;
use chrono::Utc;
use hmac::{Hmac, Mac};
use platform::errors::AppError;
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use subtle::ConstantTimeEq;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

const MAX_WEBHOOK_AGE_SECS: i64 = 300; // ±5 minute replay window

/// Generates a 256-bit CSPRNG secret prefixed with `prefix_` (e.g. `whsec_...` or `vtok_...`).
pub fn generate_csprng_secret(prefix: &str) -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    format!("{}_{}", prefix, hex::encode(bytes))
}

/// Computes SHA-256 hex digest of a secret/token (used so raw secrets are never stored in DB).
pub fn sha256_hex(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

/// Computes HMAC-SHA256 hex signature over `"{timestamp}.{raw_body}"`.
pub fn compute_webhook_signature(secret: &str, timestamp: i64, raw_body: &[u8]) -> String {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts keys of any size");
    mac.update(timestamp.to_string().as_bytes());
    mac.update(b".");
    mac.update(raw_body);
    hex::encode(mac.finalize().into_bytes())
}

/// Verifies `X-Webhook-Signature` (optional `sha256=` prefix) and `X-Webhook-Timestamp`
/// in constant time with a ±5 minute replay window.
pub fn verify_hmac_headers(
    req: &HttpRequest,
    raw_body: &[u8],
    secret: &str,
) -> Result<(), AppError> {
    if secret.trim().is_empty() {
        return Err(AppError::Unauthorized(
            "Webhook signing secret not configured".to_string(),
        ));
    }

    let sig_header = req
        .headers()
        .get("X-Webhook-Signature")
        .or_else(|| req.headers().get("X-Signature-256"))
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing X-Webhook-Signature header".to_string()))?;

    let ts_header = req
        .headers()
        .get("X-Webhook-Timestamp")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing X-Webhook-Timestamp header".to_string()))?;

    let timestamp: i64 = ts_header
        .trim()
        .parse()
        .map_err(|_| AppError::Unauthorized("Invalid X-Webhook-Timestamp header".to_string()))?;

    let now = Utc::now().timestamp();
    if (now - timestamp).abs() > MAX_WEBHOOK_AGE_SECS {
        tracing::warn!(
            timestamp = timestamp,
            now = now,
            "Inbound webhook rejected: timestamp outside replay window"
        );
        return Err(AppError::Unauthorized(
            "Webhook timestamp expired or outside tolerance".to_string(),
        ));
    }

    let provided_hex = sig_header
        .trim()
        .strip_prefix("sha256=")
        .unwrap_or(sig_header.trim());

    let provided_bytes = hex::decode(provided_hex)
        .map_err(|_| AppError::Unauthorized("Malformed webhook signature".to_string()))?;

    let expected_hex = compute_webhook_signature(secret, timestamp, raw_body);
    let expected_bytes = hex::decode(&expected_hex)
        .map_err(|_| AppError::Internal)?;

    let is_valid: bool = provided_bytes.len() == expected_bytes.len()
        && bool::from(provided_bytes.ct_eq(&expected_bytes));

    if !is_valid {
        tracing::warn!(
            path = %req.path(),
            "Inbound webhook rejected: HMAC signature mismatch"
        );
        return Err(AppError::Unauthorized(
            "Invalid webhook signature".to_string(),
        ));
    }

    Ok(())
}

/// Resolves the tenant's inbound webhook secret (from `WEBHOOK_SIGNING_SECRET` env var or
/// the tenant's active `analytics_webhooks` records) and verifies the request HMAC.
pub async fn verify_tenant_webhook(
    req: &HttpRequest,
    raw_body: &[u8],
    pool: &PgPool,
    tenant_id: Uuid,
) -> Result<(), AppError> {
    if let Ok(global_secret) = std::env::var("WEBHOOK_SIGNING_SECRET") {
        if !global_secret.trim().is_empty() {
            if verify_hmac_headers(req, raw_body, &global_secret).is_ok() {
                return Ok(());
            }
        }
    }

    let secrets: Vec<String> = sqlx::query_scalar(
        "SELECT secret FROM analytics_webhooks WHERE tenant_id = $1 AND status = 'active' LIMIT 20",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await
    .map_err(AppError::Database)?;

    for secret in secrets {
        if verify_hmac_headers(req, raw_body, &secret).is_ok() {
            return Ok(());
        }
    }

    Err(AppError::Unauthorized(
        "Webhook signature verification failed".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test::TestRequest;

    #[test]
    fn test_csprng_secret_entropy_and_prefix() {
        let s1 = generate_csprng_secret("whsec");
        let s2 = generate_csprng_secret("whsec");
        assert!(s1.starts_with("whsec_"));
        assert_eq!(s1.len(), "whsec_".len() + 64);
        assert_ne!(s1, s2);
    }

    #[test]
    fn test_webhook_hmac_verification_matrix() {
        let secret = format!("{}_{}", "whsec", "0123456789abcdef".repeat(4));
        let secret = secret.as_str();
        let body = br#"{"event":"ticket.created","id":"123"}"#;
        let now = Utc::now().timestamp();
        let valid_sig = compute_webhook_signature(secret, now, body);

        // 1. Valid signature succeeds
        let req_ok = TestRequest::post()
            .insert_header(("X-Webhook-Timestamp", now.to_string()))
            .insert_header(("X-Webhook-Signature", format!("sha256={}", valid_sig)))
            .to_http_request();
        assert!(verify_hmac_headers(&req_ok, body, secret).is_ok());

        // 2. Missing signature fails
        let req_missing = TestRequest::post()
            .insert_header(("X-Webhook-Timestamp", now.to_string()))
            .to_http_request();
        assert!(verify_hmac_headers(&req_missing, body, secret).is_err());

        // 3. Tampered body fails
        assert!(verify_hmac_headers(&req_ok, br#"{"event":"tampered"}"#, secret).is_err());

        // 4. Expired timestamp (>5m old) fails
        let stale_ts = now - 600;
        let stale_sig = compute_webhook_signature(secret, stale_ts, body);
        let req_stale = TestRequest::post()
            .insert_header(("X-Webhook-Timestamp", stale_ts.to_string()))
            .insert_header(("X-Webhook-Signature", format!("sha256={}", stale_sig)))
            .to_http_request();
        assert!(verify_hmac_headers(&req_stale, body, secret).is_err());
    }
}
