use actix_web::{
    dev::{forward_ready, Service, ServiceRequest, ServiceResponse, Transform},
    Error, HttpMessage, HttpResponse,
};
use std::future::{ready, Ready};
use std::pin::Pin;
use std::rc::Rc;
use crate::tenant::TenantContext;

pub struct RequirePermission {
    permission: String,
}

impl RequirePermission {
    pub fn new(permission: impl Into<String>) -> Self {
        Self {
            permission: permission.into(),
        }
    }
}

impl<S, B> Transform<S, ServiceRequest> for RequirePermission
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type InitError = ();
    type Transform = RequirePermissionMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RequirePermissionMiddleware {
            service: Rc::new(service),
            permission: self.permission.clone(),
        }))
    }
}

pub struct RequirePermissionMiddleware<S> {
    service: Rc<S>,
    permission: String,
}

use actix_web::body::EitherBody;

impl<S, B> Service<ServiceRequest> for RequirePermissionMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<EitherBody<B>>;
    type Error = Error;
    type Future = Pin<Box<dyn std::future::Future<Output = Result<Self::Response, Self::Error>>>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let svc = self.service.clone();
        let required_permission = self.permission.clone();

        Box::pin(async move {
            let (has_permission, tenant_id, user_id) =
                if let Some(tenant) = req.extensions().get::<TenantContext>() {
                    (
                        crate::tenant::has_permission(&tenant.permissions, &required_permission),
                        Some(tenant.tenant_id),
                        tenant.user_id,
                    )
                } else {
                    (false, None, None)
                };

            if !has_permission {
                tracing::warn!(
                    tenant_id = ?tenant_id,
                    user_id = ?user_id,
                    path = %req.path(),
                    method = %req.method(),
                    required_permission = %required_permission,
                    "Authorization denied: insufficient permissions"
                );
                let (request, _) = req.into_parts();
                let response = HttpResponse::Forbidden()
                    .json(serde_json::json!({
                        "error": "Forbidden",
                        "message": "Insufficient permissions"
                    }))
                    .map_into_right_body();
                return Ok(ServiceResponse::new(request, response));
            }

            let res = svc.call(req).await?;
            Ok(res.map_into_left_body())
        })
    }
}