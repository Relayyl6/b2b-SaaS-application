use actix_web::dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{Error, HttpMessage, HttpResponse};
use actix_web::body::EitherBody;
use futures_util::future::LocalBoxFuture;
use std::future::{ready, Ready};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::tenant::TenantContext;
use crate::tenant::PricingTier;

pub struct RateLimiter {
    pub redis_client: redis::Client,
}

impl<S, B> Transform<S, ServiceRequest> for RateLimiter
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = RateLimiterMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RateLimiterMiddleware {
            service: Rc::new(service),
            redis_client: self.redis_client.clone(),
        }))
    }
}

pub struct RateLimiterMiddleware<S> {
    service: Rc<S>,
    redis_client: redis::Client,
}

impl<S, B> Service<ServiceRequest> for RateLimiterMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let tenant_ctx = req.extensions().get::<TenantContext>().cloned();
        
        let (tenant_id, tier) = match tenant_ctx {
            Some(ctx) => (ctx.tenant_id.to_string(), ctx.tier),
            None => ("anonymous".to_string(), PricingTier::Free),
        };

        // Per-minute sliding window limits based on tier (Enterprise has a high finite ceiling, never unbounded)
        let enterprise_limit = std::env::var("ENTERPRISE_RATE_LIMIT_PER_MIN")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(10_000);
        let limit = match tier {
            PricingTier::Enterprise => enterprise_limit,
            PricingTier::Growth => 1_000,
            PricingTier::Free => 100,
        };

        let trust_proxy = std::env::var("TRUST_PROXY_HEADERS").as_deref() == Ok("true");
        let ip = if trust_proxy {
            req.connection_info()
                .realip_remote_addr()
                .unwrap_or("unknown_ip")
                .to_string()
        } else {
            req.peer_addr()
                .map(|a| a.ip().to_string())
                .unwrap_or_else(|| "unknown_ip".to_string())
        };

        let redis_client = self.redis_client.clone();
        let service = self.service.clone();

        Box::pin(async move {
            let mut conn = match redis_client.get_multiplexed_async_connection().await {
                Ok(c) => c,
                Err(e) => {
                    tracing::error!(error = %e, tenant_id = %tenant_id, "Rate limiter failed to connect to Redis");
                    let err_res = HttpResponse::ServiceUnavailable()
                        .json(serde_json::json!({
                            "error": "service_unavailable",
                            "message": "Rate limiting backend unavailable"
                        }))
                        .map_into_right_body();
                    return Ok(req.into_response(err_res));
                }
            };

            let key = format!("rate_limit:sliding:{}:{}", tenant_id, ip);

            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64;
            let window_size_ms: u64 = 60_000;
            let window_start = now.saturating_sub(window_size_ms);
            let member = format!("{}-{}", now, uuid::Uuid::new_v4());

            // Atomic sliding-window check + increment in a single Lua script (eliminates TOCTOU bursts)
            const SLIDING_WINDOW_LUA: &str = r#"
                local key = KEYS[1]
                local window_start = tonumber(ARGV[1])
                local now = tonumber(ARGV[2])
                local limit = tonumber(ARGV[3])
                local member = ARGV[4]
                redis.call('ZREMRANGEBYSCORE', key, '-inf', window_start)
                local count = redis.call('ZCARD', key)
                if count >= limit then
                    return 0
                end
                redis.call('ZADD', key, now, member)
                redis.call('PEXPIRE', key, 65000)
                return 1
            "#;

            let allowed: Result<i64, _> = redis::Script::new(SLIDING_WINDOW_LUA)
                .key(&key)
                .arg(window_start)
                .arg(now)
                .arg(limit)
                .arg(&member)
                .invoke_async(&mut conn)
                .await;

            match allowed {
                Ok(1) => {}
                Ok(_) => {
                    tracing::warn!(tenant_id = %tenant_id, ip = %ip, limit = limit, "Rate limit exceeded");
                    let err_res = HttpResponse::TooManyRequests()
                        .json(serde_json::json!({
                            "error": "rate_limit_exceeded",
                            "message": "Per-minute API limit exceeded for your pricing tier",
                            "limit": limit
                        }))
                        .map_into_right_body();
                    return Ok(req.into_response(err_res));
                }
                Err(e) => {
                    tracing::error!(error = %e, tenant_id = %tenant_id, "Rate limiter Redis script error");
                    let err_res = HttpResponse::ServiceUnavailable()
                        .json(serde_json::json!({
                            "error": "service_unavailable",
                            "message": "Rate limiting check failed"
                        }))
                        .map_into_right_body();
                    return Ok(req.into_response(err_res));
                }
            }

            let fut = service.call(req);
            let res = fut.await?;
            Ok(res.map_into_left_body())
        })
    }
}
