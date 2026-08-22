use actix_web::dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform};
use actix_web::{Error, HttpMessage, HttpResponse};
use actix_web::body::EitherBody;
use futures_util::future::LocalBoxFuture;
use redis::AsyncCommands;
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

        if tier == PricingTier::Enterprise {
            let fut = self.service.call(req);
            return Box::pin(async move {
                let res = fut.await?;
                Ok(res.map_into_left_body())
            });
        }

        // Per-minute sliding window limits based on tier
        let limit = match tier {
            PricingTier::Growth => 1000,
            PricingTier::Free => 100,
            PricingTier::Enterprise => u64::MAX,
        };

        let ip = req.connection_info().realip_remote_addr().unwrap_or("unknown_ip").to_string();
        
        let redis_client = self.redis_client.clone();
        let service = self.service.clone();

        Box::pin(async move {
            let mut conn = match redis_client.get_multiplexed_async_connection().await {
                Ok(c) => c,
                Err(_) => {
                    let err_res = HttpResponse::InternalServerError()
                        .json(serde_json::json!({
                            "error": "redis_error",
                            "message": "Failed to connect to Redis for rate limiting"
                        }))
                        .map_into_right_body();
                    return Ok(req.into_response(err_res));
                }
            };
            
            let key = format!("rate_limit:sliding:{}:{}", tenant_id, ip);
            
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
            let window_size_ms = 60_000; // 1 minute
            let window_start = now.saturating_sub(window_size_ms);

            // 1) Remove requests outside the sliding window
            let _: () = redis::cmd("ZREMRANGEBYSCORE")
                .arg(&key)
                .arg("-inf")
                .arg(window_start)
                .query_async(&mut conn)
                .await
                .unwrap_or_default();

            // 2) Count remaining valid requests
            let current_count: u64 = redis::cmd("ZCARD")
                .arg(&key)
                .query_async(&mut conn)
                .await
                .unwrap_or(0);

            if current_count >= limit {
                let err_res = HttpResponse::TooManyRequests()
                    .json(serde_json::json!({
                        "error": "rate_limit_exceeded",
                        "message": "Per-minute API limit exceeded for your pricing tier",
                        "limit": limit
                    }))
                    .map_into_right_body();
                return Ok(req.into_response(err_res));
            }

            // 3) Add new request
            let member = format!("{}-{}", now, uuid::Uuid::new_v4());
            let _: () = redis::cmd("ZADD")
                .arg(&key)
                .arg(now)
                .arg(member)
                .query_async(&mut conn)
                .await
                .unwrap_or_default();

            // 4) Expire to avoid memory leaks if tenant stops making requests
            let _: () = redis::cmd("EXPIRE")
                .arg(&key)
                .arg(60)
                .query_async(&mut conn)
                .await
                .unwrap_or_default();

            let fut = service.call(req);
            let res = fut.await?;
            Ok(res.map_into_left_body())
        })
    }
}
