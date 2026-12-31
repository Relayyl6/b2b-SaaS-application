#[cfg(test)]
mod tests {
    use actix_web::{http::StatusCode, test, web, App, HttpResponse};
    use platform::middleware::tenant_middleware::TenantAuthMiddleware;
    use platform::middleware::RequirePermission;
    use platform::tenant::TenantContext;

    #[actix_web::test]
    async fn test_tenant_auth_middleware_rejects_missing_auth() {
        let app = test::init_service(
            App::new()
                .wrap(TenantAuthMiddleware::new())
                .route(
                    "/api/v1/analytics/revenue",
                    web::get().to(|ctx: TenantContext| async move {
                        HttpResponse::Ok().json(serde_json::json!({ "tenant_id": ctx.tenant_id }))
                    }),
                ),
        )
        .await;

        let req = test::TestRequest::get()
            .uri("/api/v1/analytics/revenue")
            .to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    }

    #[actix_web::test]
    async fn test_require_permission_rejects_unauthenticated_context() {
        let app = test::init_service(
            App::new().route(
                "/admin",
                web::post()
                    .to(|| async { HttpResponse::Ok().finish() })
                    .wrap(RequirePermission::new("security:admin")),
            ),
        )
        .await;

        let req = test::TestRequest::post().uri("/admin").to_request();
        let resp = test::call_service(&app, req).await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }
}
