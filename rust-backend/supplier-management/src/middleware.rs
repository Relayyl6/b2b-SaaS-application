use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use futures_util::future::LocalBoxFuture;
use std::rc::Rc;
use tracing::{info, error, span, Level};
use tracing::Instrument;

pub struct ObservabilityMiddleware;

impl<S, B> Transform<S, ServiceRequest> for ObservabilityMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = ObservabilityMiddlewareService<S>;
    type InitError = ();
    type Future = LocalBoxFuture<'static, Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        Box::pin(async move {
            Ok(ObservabilityMiddlewareService {
                service: Rc::new(service),
            })
        })
    }
}

pub struct ObservabilityMiddlewareService<S> {
    service: Rc<S>,
}

impl<S, B> Service<ServiceRequest> for ObservabilityMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    fn poll_ready(
        &self,
        ctx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Result<(), Self::Error>> {
        self.service.poll_ready(ctx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let service = self.service.clone();
        let span = span!(
            Level::INFO,
            "request",
            method = %req.method(),
            path = %req.path(),
            remote_addr = %req.connection_info().realip_remote_addr().unwrap_or("unknown"),
        );

        Box::pin(async move {
            let start = std::time::Instant::now();
            let path = req.path().to_string();
            let method = req.method().to_string();

            let res = service.call(req).instrument(span.clone()).await?;

            let duration = start.elapsed();
            let status = res.status();

            info!(
                %method,
                %path,
                status = %status.as_u16(),
                duration_ms = duration.as_millis(),
                "Request completed"
            );

            if status.is_server_error() {
                error!(
                    %method,
                    %path,
                    status = %status.as_u16(),
                    duration_ms = duration.as_millis(),
                    "Server error occurred"
                );
            }

            Ok(res)
        })
    }
}
