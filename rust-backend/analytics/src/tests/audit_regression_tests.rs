//! Regression tests validating closure of Analytics Audit findings (AUD-01..AUD-30),
//! restored operative ML/CRM/Catalog engines, and Central Event Store cross-service contracts.

#[cfg(test)]
mod tests {
    use actix_web::{http::StatusCode, test as actix_test, App, HttpMessage};
    use chrono::Utc;
    use platform::contracts::events::{event_types, CentralEvent, CENTRAL_EVENTS_STREAM};
    use platform::streams::stream_for_event;
    use platform::tenant::{AuthMethod, PricingTier, TenantContext};
    use uuid::Uuid;

    use crate::cache::CacheService;
    use crate::events_pipeline::resolve_valid_tenant_id;
    use crate::handlers::analytics_handlers::{
        allowed_aggregate_fields, allowed_group_by, metric_table_map, parse_window_to_interval,
    };
    use crate::models::Event;
    use crate::routes;
    use crate::webhook_auth::{compute_webhook_signature, generate_csprng_secret, verify_hmac_headers};

    #[tokio::test]
    async fn test_cache_service_enforces_strict_tenant_isolation_and_bounds() {
        let cache = CacheService::with_capacity(4);
        let tenant_a = Uuid::new_v4();
        let tenant_b = Uuid::new_v4();

        cache.set_scoped(tenant_a, "sentiment:abc", "tenant_a_secret", 60).await;
        cache.set_scoped(tenant_b, "sentiment:abc", "tenant_b_secret", 60).await;

        assert_eq!(
            cache.get_scoped(tenant_a, "sentiment:abc").await.as_deref(),
            Some("tenant_a_secret")
        );
        assert_eq!(
            cache.get_scoped(tenant_b, "sentiment:abc").await.as_deref(),
            Some("tenant_b_secret")
        );

        // Invalidating tenant A must NOT touch tenant B
        cache.invalidate_tenant(tenant_a, "sentiment:").await;
        assert!(cache.get_scoped(tenant_a, "sentiment:abc").await.is_none());
        assert_eq!(
            cache.get_scoped(tenant_b, "sentiment:abc").await.as_deref(),
            Some("tenant_b_secret")
        );
    }

    #[test]
    fn test_webhook_hmac_signature_verification_and_replay_window() {
        let secret = generate_csprng_secret("whsec");
        assert!(secret.starts_with("whsec_"));
        assert!(secret.len() >= 70, "CSPRNG secret must have >= 256 bits of hex entropy");

        let body = br#"{"event":"ticket.created","ticket_id":"t_123"}"#;
        let now_ts = Utc::now().timestamp();
        let sig = compute_webhook_signature(&secret, now_ts, body);

        let valid_req = actix_test::TestRequest::post()
            .insert_header(("X-Webhook-Timestamp", now_ts.to_string()))
            .insert_header(("X-Webhook-Signature", format!("sha256={}", sig)))
            .to_http_request();
        assert!(verify_hmac_headers(&valid_req, body, &secret).is_ok());

        // Tampered body must fail
        assert!(verify_hmac_headers(&valid_req, br#"{"tampered":true}"#, &secret).is_err());

        // Expired timestamp (>5m drift) must fail replay protection
        let stale_ts = now_ts - 600;
        let stale_sig = compute_webhook_signature(&secret, stale_ts, body);
        let stale_req = actix_test::TestRequest::post()
            .insert_header(("X-Webhook-Timestamp", stale_ts.to_string()))
            .insert_header(("X-Webhook-Signature", format!("sha256={}", stale_sig)))
            .to_http_request();
        assert!(verify_hmac_headers(&stale_req, body, &secret).is_err());
    }

    #[test]
    fn test_events_pipeline_rejects_missing_or_nil_tenant() {
        let valid = Uuid::new_v4();
        let mk = |tid: Option<Uuid>, data: serde_json::Value| Event {
            id: Some(Uuid::new_v4()),
            tenant_id: tid,
            event_type: "order.created".to_string(),
            event_timestamp: Some(Utc::now()),
            data,
        };

        let ev_env = mk(Some(valid), serde_json::json!({}));
        let ev_data = mk(None, serde_json::json!({ "tenant_id": valid.to_string() }));
        let ev_missing = mk(None, serde_json::json!({}));
        let ev_nil_env = mk(Some(Uuid::nil()), serde_json::json!({}));
        let ev_nil_data = mk(None, serde_json::json!({ "tenant_id": Uuid::nil().to_string() }));
        let ev_mismatch = mk(
            Some(Uuid::new_v4()),
            serde_json::json!({ "tenant_id": valid.to_string() }),
        );

        assert_eq!(resolve_valid_tenant_id(&ev_env).unwrap(), valid);
        assert_eq!(resolve_valid_tenant_id(&ev_data).unwrap(), valid);
        assert!(resolve_valid_tenant_id(&ev_missing).is_err());
        assert!(resolve_valid_tenant_id(&ev_nil_env).is_err());
        assert!(resolve_valid_tenant_id(&ev_nil_data).is_err());
        assert!(resolve_valid_tenant_id(&ev_mismatch).is_err());
    }

    #[tokio::test]
    async fn test_analytics_handlers_strict_allowlists() {
        let map = metric_table_map().await;
        assert_eq!(map.get("revenue"), Some(&"analytics.revenue_daily"));
        assert_eq!(map.get("orders"), Some(&"analytics.orders_daily"));
        assert_eq!(map.get("inventory"), Some(&"analytics.inventory_daily"));
        assert!(!map.contains_key("users"));

        assert!(allowed_aggregate_fields("revenue").contains(&"revenue"));
        assert!(!allowed_aggregate_fields("revenue").contains(&"password"));
        assert!(allowed_group_by("revenue").contains(&"day"));
        assert_eq!(parse_window_to_interval("daily"), Some("1 day"));
        assert_eq!(parse_window_to_interval("DROP TABLE orders"), None);
    }

    #[test]
    fn test_central_event_store_contracts_and_stream_routing() {
        assert_eq!(CENTRAL_EVENTS_STREAM, "stream:central_events");
        assert_eq!(stream_for_event(event_types::RFQ_APPROVED), "stream:commerce");
        assert_eq!(stream_for_event(event_types::TICKET_ROUTED), "stream:support");
        assert_eq!(stream_for_event(event_types::AI_PO_GENERATED), "stream:ai");
        assert_eq!(stream_for_event(event_types::CRM_WALLET_CREDIT_ISSUED), "stream:crm");
        assert_eq!(stream_for_event(event_types::SECURITY_AUDIT_RECORDED), "stream:security");
        assert_eq!(stream_for_event(event_types::DATA_EVENTS_INGESTED), "stream:analytics");

        // Nil tenant must be rejected
        assert!(
            CentralEvent::new(Uuid::nil(), event_types::RFQ_CREATED, "analytics", serde_json::json!({}))
                .is_err()
        );
    }

    #[actix_web::test]
    async fn test_rbac_blocks_read_only_role_on_mutating_routes() {
        let app = actix_test::init_service(App::new().configure(routes::configure)).await;

        let read_only_ctx = TenantContext::new(
            Uuid::new_v4(),
            Some(Uuid::new_v4()),
            PricingTier::Growth,
            vec![
                "analytics:read".to_string(),
                "data:read".to_string(),
                "security:read".to_string(),
                "infra:read".to_string(),
                "commerce:write".to_string(),
            ],
            AuthMethod::Jwt,
        );

        let forbidden_mutations = vec![
            ("POST", "/api/v1/analytics/dashboards/subscribe"),
            ("POST", "/api/v1/analytics/reports/generate"),
            ("POST", "/api/v1/analytics/rfm-clusters"),
            ("POST", "/api/v1/analytics/ltv-cohorts"),
            ("POST", "/api/v1/analytics/anomaly-detection"),
            ("POST", "/api/v1/analytics/cache-predict"),
            ("POST", "/api/v1/data/data-quality/scan"),
            ("POST", "/api/v1/data/federated-query"),
            ("POST", "/api/v1/data/federation/query"),
            ("POST", "/api/v1/data/exports/parquet"),
            ("POST", "/api/v1/security/identity/resolve"),
            ("POST", "/api/v1/security/cdp/resolve"),
            ("POST", "/api/v1/infrastructure/replication/sync"),
            ("POST", "/api/v1/commerce/rfqs/rfq_123/cancel"),
            ("POST", "/api/v1/events/store/publish"),
        ];

        for (method, uri) in forbidden_mutations {
            let req = match method {
                "POST" => actix_test::TestRequest::post().uri(uri).to_request(),
                _ => actix_test::TestRequest::get().uri(uri).to_request(),
            };
            req.extensions_mut().insert(read_only_ctx.clone());
            let resp = actix_test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "Expected 403 FORBIDDEN for read-only token on {} {}, got {}",
                method,
                uri,
                resp.status()
            );
        }
    }

    #[actix_web::test]
    async fn test_previously_shadowed_and_restored_routes_are_reachable() {
        let app = actix_test::init_service(App::new().configure(routes::configure)).await;

        let routes_to_check = vec![
            ("GET", "/api/v1/ai/pricing/dynamic"),
            ("POST", "/api/v1/ai/procurement/bots/configure"),
            ("POST", "/api/v1/ai/procurement/bots/generate-pos"),
            ("POST", "/api/v1/analytics/dashboards/subscribe"),
            ("GET", "/api/v1/commerce/orders/replenishments"),
            ("GET", "/api/v1/commerce/orders/history"),
            ("GET", "/api/v1/commerce/inventory/forecast"),
            ("GET", "/api/v1/commerce/inventory/history"),
            ("POST", "/api/v1/crm/accounts/hierarchy"),
            ("POST", "/api/v1/crm/net-terms/adjust"),
            ("POST", "/api/v1/data/segments/clickstream"),
            ("POST", "/api/v1/data/segments/evaluate"),
            ("GET", "/api/v1/data/lineage/rules"),
            ("POST", "/api/v1/growth/campaigns/launch"),
            ("POST", "/api/v1/growth/promotions/geo-validate"),
            ("POST", "/api/v1/growth/promotions/budget-caps"),
            ("POST", "/api/v1/growth/surveys/submit"),
            ("POST", "/api/v1/growth/recommendations/cross-sell/evaluate"),
            ("POST", "/api/v1/webhooks/wh_123/test"),
            ("POST", "/api/v1/webhooks/wh_123/redeliver"),
            ("GET", "/api/v1/events/store"),
            ("POST", "/api/v1/events/store/publish"),
            // Restored & hardened operative ML/CRM/Catalog intelligence engines
            ("POST", "/api/v1/ai/ml/semantic-search"),
            ("POST", "/api/v1/ai/ml/dynamic-price"),
            ("POST", "/api/v1/ai/ml/inventory-forecast"),
            ("POST", "/api/v1/ai/ml/fraud-risk"),
            ("POST", "/api/v1/ai/ml/demand-forecast"),
            ("POST", "/api/v1/ai/ml/churn-risk"),
            ("POST", "/api/v1/ai/ml/image-quality"),
            ("POST", "/api/v1/ai/ml/recommendations"),
            ("POST", "/api/v1/crm/intelligence/score-lead"),
            ("POST", "/api/v1/crm/intelligence/calculate-lead-score"),
            ("POST", "/api/v1/crm/intelligence/cart-recovery"),
            ("POST", "/api/v1/crm/intelligence/predict-churn"),
            ("POST", "/api/v1/crm/intelligence/contract-alert"),
            ("POST", "/api/v1/catalog/intelligence/auto-tag-image"),
            ("POST", "/api/v1/catalog/intelligence/semantic-search"),
            ("POST", "/api/v1/catalog/intelligence/cross-sells"),
            ("POST", "/api/v1/catalog/intelligence/personalized-index"),
        ];

        for (method, uri) in routes_to_check {
            let req = match method {
                "POST" => actix_test::TestRequest::post().uri(uri).to_request(),
                _ => actix_test::TestRequest::get().uri(uri).to_request(),
            };
            let resp = actix_test::call_service(&app, req).await;
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "Route {} {} should match and hit RequirePermission (403), got {}",
                method,
                uri,
                resp.status()
            );
        }
    }
}
