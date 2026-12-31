//! Official Growth Domain API Contract Test Suite
//!
//! Independent QA & Contract Verification Suite validating:
//! 1. JSON Serialization & Deserialization of payloads matching the blueprint contract.
//! 2. Field types, renames (e.g. `type` <-> `campaign_type`), and optionality.
//! 3. Business logic invariants (e.g. discount bounds 0.0..=100.0, non-negative budgets, churn score range 0.0..=1.0).

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};
    use serde_json::json;
    use crate::handlers::growth_handlers::*;

    // ========================================================================
    // INVARIANT VALIDATION HELPERS (Business Logic Invariant Checkers)
    // ========================================================================

    fn validate_email(email: &str) -> Result<(), &'static str> {
        if email.contains('@') && email.contains('.') && !email.starts_with('@') && !email.ends_with('.') {
            Ok(())
        } else {
            Err("Invalid email format")
        }
    }

    fn check_create_campaign_invariants(req: &CreateCampaignRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Campaign name cannot be empty");
        }
        if req.campaign_type.trim().is_empty() {
            return Err("Campaign type cannot be empty");
        }
        if req.budget < 0.0 {
            return Err("Budget must be non-negative");
        }
        Ok(())
    }

    fn check_campaign_metrics_invariants(metrics: &CampaignMetrics) -> Result<(), &'static str> {
        if metrics.impressions < 0 {
            return Err("Impressions must be non-negative");
        }
        if metrics.conversions < 0 {
            return Err("Conversions must be non-negative");
        }
        if metrics.revenue_generated < 0.0 {
            return Err("Revenue generated must be non-negative");
        }
        if metrics.conversions > metrics.impressions {
            return Err("Conversions cannot exceed impressions");
        }
        Ok(())
    }

    fn check_update_campaign_invariants(req: &UpdateCampaignRequest) -> Result<(), &'static str> {
        if let Some(budget) = req.budget {
            if budget < 0.0 {
                return Err("Updated budget must be non-negative");
            }
        }
        if let Some(ref name) = req.name {
            if name.trim().is_empty() {
                return Err("Updated campaign name cannot be empty");
            }
        }
        Ok(())
    }

    fn check_launch_campaign_action_invariants(req: &LaunchCampaignActionRequest) -> Result<(), &'static str> {
        if let Some(throttle) = req.throttle_rate_per_sec {
            if throttle <= 0 {
                return Err("Throttle rate per sec must be positive");
            }
        }
        Ok(())
    }

    fn check_abandoned_cart_action_invariants(req: &AbandonedCartActionRequest) -> Result<(), &'static str> {
        if req.cart_id.trim().is_empty() {
            return Err("Cart ID cannot be empty");
        }
        if let Some(ref email) = req.customer_email {
            validate_email(email)?;
        }
        Ok(())
    }

    fn check_create_loyalty_tier_invariants(req: &CreateLoyaltyTierRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Tier name cannot be empty");
        }
        if req.min_points < 0 {
            return Err("Min points must be non-negative");
        }
        if req.multiplier <= 0.0 {
            return Err("Multiplier must be strictly positive");
        }
        Ok(())
    }

    fn check_update_loyalty_tier_invariants(req: &UpdateLoyaltyTierRequest) -> Result<(), &'static str> {
        if let Some(points) = req.min_points {
            if points < 0 {
                return Err("Min points must be non-negative");
            }
        }
        if let Some(multiplier) = req.multiplier {
            if multiplier <= 0.0 {
                return Err("Multiplier must be strictly positive");
            }
        }
        Ok(())
    }

    fn check_create_promotion_invariants(req: &CreatePromotionRequest) -> Result<(), &'static str> {
        if req.code.trim().is_empty() {
            return Err("Promotion code cannot be empty");
        }
        if req.value <= 0.0 {
            return Err("Promotion discount value must be positive");
        }
        if req.discount_type == "percentage" && req.value > 100.0 {
            return Err("Percentage discount cannot exceed 100.0");
        }
        if let Some(cap) = req.budget_cap {
            if cap < 0.0 {
                return Err("Budget cap must be non-negative");
            }
        }
        Ok(())
    }

    fn check_update_promotion_invariants(req: &UpdatePromotionRequest) -> Result<(), &'static str> {
        if let Some(cap) = req.budget_cap {
            if cap < 0.0 {
                return Err("Budget cap must be non-negative");
            }
        }
        Ok(())
    }

    fn check_geo_validate_invariants(req: &GeoValidateRequest) -> Result<(), &'static str> {
        if req.promo_code.trim().is_empty() {
            return Err("Promo code cannot be empty");
        }
        let len = req.country_code.trim().len();
        if len != 2 && len != 3 {
            return Err("Country code must be ISO 2 or 3 letters");
        }
        Ok(())
    }

    fn check_set_budget_caps_invariants(req: &SetBudgetCapsRequest) -> Result<(), &'static str> {
        if req.max_budget < 0.0 {
            return Err("Max budget must be non-negative");
        }
        if let Some(threshold) = req.alert_threshold_pct {
            if !(0.0..=100.0).contains(&threshold) {
                return Err("Alert threshold percentage must be between 0.0 and 100.0");
            }
        }
        Ok(())
    }

    fn check_create_subscription_invariants(req: &CreateSubscriptionRequest) -> Result<(), &'static str> {
        if req.account_id.trim().is_empty() {
            return Err("Account ID cannot be empty");
        }
        if req.plan_id.trim().is_empty() {
            return Err("Plan ID cannot be empty");
        }
        if let Some(ref interval) = req.billing_interval {
            let valid = ["monthly", "quarterly", "annual", "yearly", "weekly"];
            if !valid.contains(&interval.to_lowercase().as_str()) {
                return Err("Invalid billing interval");
            }
        }
        Ok(())
    }

    fn check_create_form_invariants(req: &CreateFormRequest) -> Result<(), &'static str> {
        if req.title.trim().is_empty() {
            return Err("Form title cannot be empty");
        }
        Ok(())
    }

    fn check_create_survey_invariants(req: &CreateSurveyRequest) -> Result<(), &'static str> {
        if req.title.trim().is_empty() {
            return Err("Survey title cannot be empty");
        }
        Ok(())
    }

    fn check_submit_survey_response_invariants(req: &SubmitSurveyResponseRequest) -> Result<(), &'static str> {
        if req.survey_id.trim().is_empty() {
            return Err("Survey ID cannot be empty");
        }
        if let Some(score) = req.score {
            if !(1..=10).contains(&score) {
                return Err("Survey score must be between 1 and 10");
            }
        }
        Ok(())
    }

    fn check_create_referral_invariants(req: &CreateReferralRequest) -> Result<(), &'static str> {
        if req.referrer_id.trim().is_empty() {
            return Err("Referrer ID cannot be empty");
        }
        if let Some(ref email) = req.referred_email {
            validate_email(email)?;
        }
        if let Some(amount) = req.reward_amount {
            if amount < 0.0 {
                return Err("Reward amount must be non-negative");
            }
        }
        Ok(())
    }

    fn check_distribute_ticket_invariants(req: &DistributeTicketRequest) -> Result<(), &'static str> {
        if req.event_name.trim().is_empty() {
            return Err("Event name cannot be empty");
        }
        if req.attendee_name.trim().is_empty() {
            return Err("Attendee name cannot be empty");
        }
        validate_email(&req.attendee_email)?;
        Ok(())
    }

    fn check_schedule_review_invariants(req: &ScheduleReviewRequest) -> Result<(), &'static str> {
        if req.customer_id.trim().is_empty() {
            return Err("Customer ID cannot be empty");
        }
        if req.order_id.trim().is_empty() {
            return Err("Order ID cannot be empty");
        }
        Ok(())
    }

    fn check_create_affiliate_invariants(req: &CreateAffiliateRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Affiliate name cannot be empty");
        }
        validate_email(&req.contact_email)?;
        if let Some(rate) = req.commission_rate_pct {
            if !(0.0..=100.0).contains(&rate) {
                return Err("Commission rate percentage must be between 0.0 and 100.0");
            }
        }
        Ok(())
    }

    fn check_track_affiliate_visit_invariants(req: &TrackAffiliateVisitRequest) -> Result<(), &'static str> {
        if req.affiliate_code.trim().is_empty() {
            return Err("Affiliate code cannot be empty");
        }
        if req.session_id.trim().is_empty() {
            return Err("Session ID cannot be empty");
        }
        Ok(())
    }

    fn check_create_churn_score_invariants(req: &CreateChurnScoreRequest) -> Result<(), &'static str> {
        if req.account_id.trim().is_empty() {
            return Err("Account ID cannot be empty");
        }
        if !(0.0..=1.0).contains(&req.churn_score) {
            return Err("Churn score must be between 0.0 and 1.0");
        }
        Ok(())
    }

    fn check_create_commission_rule_invariants(req: &CreateCommissionRuleRequest) -> Result<(), &'static str> {
        if req.role.trim().is_empty() {
            return Err("Role cannot be empty");
        }
        if !(0.0..=100.0).contains(&req.base_rate_pct) {
            return Err("Base rate percentage must be between 0.0 and 100.0");
        }
        if let Some(acc) = req.accelerator_rate_pct {
            if !(0.0..=100.0).contains(&acc) {
                return Err("Accelerator rate percentage must be between 0.0 and 100.0");
            }
        }
        Ok(())
    }

    fn check_cart_item_pricing_invariants(item: &CartItemPricingReq) -> Result<(), &'static str> {
        if item.sku.trim().is_empty() {
            return Err("SKU cannot be empty");
        }
        if item.quantity <= 0 {
            return Err("Quantity must be positive");
        }
        if item.unit_price < 0.0 {
            return Err("Unit price cannot be negative");
        }
        Ok(())
    }

    fn check_evaluate_pricing_invariants(req: &EvaluatePricingRequest) -> Result<(), &'static str> {
        if req.cart_items.is_empty() {
            return Err("Cart items cannot be empty");
        }
        for item in &req.cart_items {
            check_cart_item_pricing_invariants(item)?;
        }
        Ok(())
    }

    fn check_create_pricing_rule_invariants(req: &CreatePricingRuleRequest) -> Result<(), &'static str> {
        if req.name.trim().is_empty() {
            return Err("Pricing rule name cannot be empty");
        }
        if !(0.0..=100.0).contains(&req.discount_pct) {
            return Err("Discount percentage must be between 0.0 and 100.0");
        }
        if let Some(min_q) = req.min_quantity {
            if min_q < 1 {
                return Err("Min quantity must be at least 1");
            }
        }
        Ok(())
    }

    fn check_cross_sell_recommend_invariants(req: &CrossSellRecommendRequest) -> Result<(), &'static str> {
        if req.cart_skus.is_empty() {
            return Err("Cart SKUs cannot be empty");
        }
        if let Some(lim) = req.limit {
            if lim <= 0 {
                return Err("Limit must be positive");
            }
        }
        Ok(())
    }

    fn check_create_cross_sell_rule_invariants(req: &CreateCrossSellRuleRequest) -> Result<(), &'static str> {
        if req.primary_sku.trim().is_empty() {
            return Err("Primary SKU cannot be empty");
        }
        if req.recommended_sku.trim().is_empty() {
            return Err("Recommended SKU cannot be empty");
        }
        if req.primary_sku == req.recommended_sku {
            return Err("Primary SKU and Recommended SKU cannot be identical");
        }
        if let Some(affinity) = req.affinity_score {
            if !(0.0..=1.0).contains(&affinity) {
                return Err("Affinity score must be between 0.0 and 1.0");
            }
        }
        Ok(())
    }

    // ========================================================================
    // 1. CAMPAIGNS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_campaign_request_full_deserialization() {
        let raw = json!({
            "name": "Q4 Enterprise Procurement Expansion",
            "type": "abm_multichannel",
            "target_segment_id": "seg_ent_999",
            "budget": 50000.75,
            "scheduled_start": "2026-11-01T09:00:00Z"
        });

        let req: CreateCampaignRequest = serde_json::from_value(raw).expect("Failed to deserialize full CreateCampaignRequest");
        assert_eq!(req.name, "Q4 Enterprise Procurement Expansion");
        assert_eq!(req.campaign_type, "abm_multichannel");
        assert_eq!(req.target_segment_id, Some("seg_ent_999".to_string()));
        assert!((req.budget - 50000.75).abs() < f64::EPSILON);
        assert_eq!(req.scheduled_start, Some(Utc.with_ymd_and_hms(2026, 11, 1, 9, 0, 0).unwrap()));
    }

    #[test]
    fn test_create_campaign_request_minimal_deserialization() {
        let raw = json!({
            "name": "Quick Email Promo",
            "type": "email_blast",
            "budget": 1200.0
        });

        let req: CreateCampaignRequest = serde_json::from_value(raw).expect("Failed to deserialize minimal CreateCampaignRequest");
        assert_eq!(req.name, "Quick Email Promo");
        assert_eq!(req.campaign_type, "email_blast");
        assert_eq!(req.target_segment_id, None);
        assert!((req.budget - 1200.0).abs() < f64::EPSILON);
        assert_eq!(req.scheduled_start, None);
    }

    #[test]
    fn test_create_campaign_request_serialization_preserves_type_rename() {
        let req = CreateCampaignRequest {
            name: "Direct Mail Blitz".to_string(),
            campaign_type: "direct_mail".to_string(),
            target_segment_id: None,
            budget: 3500.0,
            scheduled_start: None,
        };

        let val = serde_json::to_value(&req).expect("Failed to serialize CreateCampaignRequest");
        assert_eq!(val["type"], "direct_mail");
        assert!(val.get("campaign_type").is_none());
        assert_eq!(val["budget"], 3500.0);
    }

    #[test]
    fn test_create_campaign_request_missing_required_fields_fails() {
        // Missing name
        let json_no_name = json!({
            "type": "email",
            "budget": 500.0
        });
        assert!(serde_json::from_value::<CreateCampaignRequest>(json_no_name).is_err());

        // Missing type
        let json_no_type = json!({
            "name": "My Campaign",
            "budget": 500.0
        });
        assert!(serde_json::from_value::<CreateCampaignRequest>(json_no_type).is_err());

        // Missing budget
        let json_no_budget = json!({
            "name": "My Campaign",
            "type": "email"
        });
        assert!(serde_json::from_value::<CreateCampaignRequest>(json_no_budget).is_err());
    }

    #[test]
    fn test_campaign_response_serialization_with_metrics() {
        let created_at = Utc.with_ymd_and_hms(2026, 9, 15, 12, 0, 0).unwrap();
        let res = CampaignResponse {
            id: "cmp_1001".to_string(),
            name: "Aerospace Retargeting".to_string(),
            campaign_type: "digital_ad".to_string(),
            target_segment_id: Some("seg_aero".to_string()),
            budget: 25000.0,
            status: "active".to_string(),
            metrics: Some(CampaignMetrics {
                impressions: 154000,
                conversions: 240,
                revenue_generated: 120500.50,
            }),
            created_at,
        };

        let val = serde_json::to_value(&res).expect("Failed to serialize CampaignResponse");
        assert_eq!(val["id"], "cmp_1001");
        assert_eq!(val["type"], "digital_ad");
        assert_eq!(val["metrics"]["impressions"], 154000);
        assert_eq!(val["metrics"]["conversions"], 240);
        assert_eq!(val["metrics"]["revenue_generated"], 120500.50);

        // Deserialization roundtrip
        let roundtrip: CampaignResponse = serde_json::from_value(val).expect("Roundtrip deserialization failed");
        assert_eq!(roundtrip.id, res.id);
        assert_eq!(roundtrip.campaign_type, res.campaign_type);
        assert!(roundtrip.metrics.is_some());
    }

    #[test]
    fn test_campaign_response_skips_metrics_when_none() {
        let res = CampaignResponse {
            id: "cmp_draft_1".to_string(),
            name: "Draft Campaign".to_string(),
            campaign_type: "sms".to_string(),
            target_segment_id: None,
            budget: 1000.0,
            status: "draft".to_string(),
            metrics: None,
            created_at: Utc::now(),
        };

        let val = serde_json::to_value(&res).expect("Failed to serialize CampaignResponse");
        assert!(val.get("metrics").is_none());
    }

    #[test]
    fn test_update_campaign_request_partial_updates() {
        let empty_payload = json!({});
        let update_empty: UpdateCampaignRequest = serde_json::from_value(empty_payload).expect("Empty update should deserialize");
        assert_eq!(update_empty.name, None);
        assert_eq!(update_empty.budget, None);
        assert_eq!(update_empty.status, None);

        let partial_payload = json!({
            "budget": 35000.0,
            "status": "paused"
        });
        let update_partial: UpdateCampaignRequest = serde_json::from_value(partial_payload).expect("Partial update should deserialize");
        assert_eq!(update_partial.budget, Some(35000.0));
        assert_eq!(update_partial.status, Some("paused".to_string()));
        assert_eq!(update_partial.name, None);
    }

    #[test]
    fn test_launch_campaign_action_request() {
        let payload = json!({
            "dry_run": true,
            "throttle_rate_per_sec": 100
        });
        let req: LaunchCampaignActionRequest = serde_json::from_value(payload).expect("Launch action should deserialize");
        assert_eq!(req.dry_run, Some(true));
        assert_eq!(req.throttle_rate_per_sec, Some(100));

        let empty = json!({});
        let empty_req: LaunchCampaignActionRequest = serde_json::from_value(empty).expect("Empty launch action should deserialize");
        assert_eq!(empty_req.dry_run, None);
        assert_eq!(empty_req.throttle_rate_per_sec, None);
    }

    #[test]
    fn test_abandoned_cart_action_request() {
        let payload = json!({
            "cart_id": "cart_8831",
            "customer_email": "procurement@supplier.de",
            "buyer_id": "usr_772",
            "discount_code": "SAVE15"
        });
        let req: AbandonedCartActionRequest = serde_json::from_value(payload).expect("Cart action should deserialize");
        assert_eq!(req.cart_id, "cart_8831");
        assert_eq!(req.customer_email, Some("procurement@supplier.de".to_string()));
        assert_eq!(req.buyer_id, Some("usr_772".to_string()));
        assert_eq!(req.discount_code, Some("SAVE15".to_string()));

        // Missing cart_id must fail
        let invalid = json!({
            "customer_email": "test@test.com"
        });
        assert!(serde_json::from_value::<AbandonedCartActionRequest>(invalid).is_err());
    }

    #[test]
    fn test_generate_copy_action_request() {
        let payload = json!({
            "prompt": "Highlight our ISO-9001 certified CNC components",
            "topic": "Industrial Automation",
            "tone": "Authoritative & B2B Executive"
        });
        let req: GenerateCopyActionRequest = serde_json::from_value(payload).expect("Generate copy action should deserialize");
        assert_eq!(req.prompt, Some("Highlight our ISO-9001 certified CNC components".to_string()));
        assert_eq!(req.topic, Some("Industrial Automation".to_string()));
        assert_eq!(req.tone, Some("Authoritative & B2B Executive".to_string()));
    }

    // ========================================================================
    // 2. LOYALTY TIERS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_loyalty_tier_request_full_and_minimal() {
        // Full payload
        let full = json!({
            "name": "Diamond Enterprise",
            "min_points": 100000,
            "multiplier": 3.0,
            "benefits": ["net_60_terms", "dedicated_account_mgr", "custom_catalog"],
            "perks": ["annual_exec_summit", "zero_freight_surcharge"]
        });
        let req: CreateLoyaltyTierRequest = serde_json::from_value(full).expect("Full CreateLoyaltyTierRequest should deserialize");
        assert_eq!(req.name, "Diamond Enterprise");
        assert_eq!(req.min_points, 100000);
        assert!((req.multiplier - 3.0).abs() < f64::EPSILON);
        assert_eq!(req.benefits.as_ref().unwrap().len(), 3);
        assert_eq!(req.perks.as_ref().unwrap().len(), 2);

        // Minimal payload
        let minimal = json!({
            "name": "Silver Standard",
            "min_points": 5000,
            "multiplier": 1.25
        });
        let req_min: CreateLoyaltyTierRequest = serde_json::from_value(minimal).expect("Minimal CreateLoyaltyTierRequest should deserialize");
        assert_eq!(req_min.name, "Silver Standard");
        assert_eq!(req_min.benefits, None);
        assert_eq!(req_min.perks, None);
    }

    #[test]
    fn test_loyalty_tier_response_roundtrip() {
        let now = Utc::now();
        let resp = LoyaltyTierResponse {
            id: "tier_gold_01".to_string(),
            name: "Gold Commercial".to_string(),
            min_points: 25000,
            multiplier: 1.75,
            benefits: vec!["free_shipping".to_string(), "priority_rma".to_string()],
            created_at: now,
        };

        let val = serde_json::to_value(&resp).expect("Serialize LoyaltyTierResponse failed");
        assert_eq!(val["id"], "tier_gold_01");
        assert_eq!(val["name"], "Gold Commercial");
        assert_eq!(val["min_points"], 25000);
        assert_eq!(val["multiplier"], 1.75);

        let decoded: LoyaltyTierResponse = serde_json::from_value(val).expect("Deserialize LoyaltyTierResponse failed");
        assert_eq!(decoded.id, resp.id);
        assert_eq!(decoded.benefits.len(), 2);
    }

    #[test]
    fn test_update_loyalty_tier_request_partial() {
        let payload = json!({
            "multiplier": 2.2,
            "benefits": ["expedited_delivery"]
        });
        let req: UpdateLoyaltyTierRequest = serde_json::from_value(payload).expect("UpdateLoyaltyTierRequest should deserialize");
        assert_eq!(req.name, None);
        assert_eq!(req.min_points, None);
        assert_eq!(req.multiplier, Some(2.2));
        assert_eq!(req.benefits, Some(vec!["expedited_delivery".to_string()]));
    }

    // ========================================================================
    // 3. PROMOTIONS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_promotion_request_full_and_minimal() {
        let full = json!({
            "code": "CYBER_MONDAY_2026",
            "discount_type": "percentage",
            "value": 20.0,
            "budget_cap": 25000.0
        });
        let req: CreatePromotionRequest = serde_json::from_value(full).expect("Full CreatePromotionRequest should deserialize");
        assert_eq!(req.code, "CYBER_MONDAY_2026");
        assert_eq!(req.discount_type, "percentage");
        assert!((req.value - 20.0).abs() < f64::EPSILON);
        assert_eq!(req.budget_cap, Some(25000.0));

        let minimal = json!({
            "code": "FLAT_100",
            "discount_type": "fixed_amount",
            "value": 100.0
        });
        let req_min: CreatePromotionRequest = serde_json::from_value(minimal).expect("Minimal CreatePromotionRequest should deserialize");
        assert_eq!(req_min.budget_cap, None);
    }

    #[test]
    fn test_update_promotion_request() {
        let payload = json!({
            "budget_cap": 50000.0,
            "is_active": false
        });
        let req: UpdatePromotionRequest = serde_json::from_value(payload).expect("UpdatePromotionRequest should deserialize");
        assert_eq!(req.budget_cap, Some(50000.0));
        assert_eq!(req.is_active, Some(false));
    }

    #[test]
    fn test_geo_validate_request() {
        let payload = json!({
            "promo_code": "EU_SPECIAL",
            "country_code": "FRA",
            "postal_code": "75001"
        });
        let req: GeoValidateRequest = serde_json::from_value(payload).expect("GeoValidateRequest should deserialize");
        assert_eq!(req.promo_code, "EU_SPECIAL");
        assert_eq!(req.country_code, "FRA");
        assert_eq!(req.postal_code, Some("75001".to_string()));

        let minimal = json!({
            "promo_code": "GLOBAL",
            "country_code": "US"
        });
        let req_min: GeoValidateRequest = serde_json::from_value(minimal).expect("Minimal GeoValidateRequest should deserialize");
        assert_eq!(req_min.postal_code, None);
    }

    #[test]
    fn test_set_budget_caps_request() {
        let payload = json!({
            "max_budget": 100000.0,
            "alert_threshold_pct": 85.0
        });
        let req: SetBudgetCapsRequest = serde_json::from_value(payload).expect("SetBudgetCapsRequest should deserialize");
        assert!((req.max_budget - 100000.0).abs() < f64::EPSILON);
        assert_eq!(req.alert_threshold_pct, Some(85.0));
    }

    // ========================================================================
    // 4. SUBSCRIPTIONS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_subscription_request() {
        let payload = json!({
            "account_id": "acc_client_101",
            "plan_id": "plan_enterprise_annual",
            "billing_interval": "annual"
        });
        let req: CreateSubscriptionRequest = serde_json::from_value(payload).expect("CreateSubscriptionRequest should deserialize");
        assert_eq!(req.account_id, "acc_client_101");
        assert_eq!(req.plan_id, "plan_enterprise_annual");
        assert_eq!(req.billing_interval, Some("annual".to_string()));

        let minimal = json!({
            "account_id": "acc_client_102",
            "plan_id": "plan_starter"
        });
        let req_min: CreateSubscriptionRequest = serde_json::from_value(minimal).expect("Minimal CreateSubscriptionRequest should deserialize");
        assert_eq!(req_min.billing_interval, None);
    }

    #[test]
    fn test_update_subscription_request() {
        let payload = json!({
            "plan_id": "plan_scale",
            "status": "active"
        });
        let req: UpdateSubscriptionRequest = serde_json::from_value(payload).expect("UpdateSubscriptionRequest should deserialize");
        assert_eq!(req.plan_id, Some("plan_scale".to_string()));
        assert_eq!(req.status, Some("active".to_string()));
    }

    // ========================================================================
    // 5. FORMS & SURVEYS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_form_request_with_dynamic_json_fields() {
        let payload = json!({
            "title": "Vendor Qualification Questionnaire",
            "description": "Annual compliance and ESG verification",
            "fields": [
                {
                    "name": "company_reg_number",
                    "type": "string",
                    "required": true
                },
                {
                    "name": "annual_revenue_usd",
                    "type": "number",
                    "required": false
                }
            ]
        });
        let req: CreateFormRequest = serde_json::from_value(payload).expect("CreateFormRequest should deserialize");
        assert_eq!(req.title, "Vendor Qualification Questionnaire");
        assert_eq!(req.description, Some("Annual compliance and ESG verification".to_string()));
        assert!(req.fields.is_some());
        assert_eq!(req.fields.unwrap().len(), 2);
    }

    #[test]
    fn test_create_survey_request() {
        let payload = json!({
            "title": "Post-Procurement NPS Survey",
            "survey_type": "nps",
            "questions": [
                {
                    "id": "q1",
                    "text": "How likely are you to recommend our supply chain portal?",
                    "scale": 10
                }
            ]
        });
        let req: CreateSurveyRequest = serde_json::from_value(payload).expect("CreateSurveyRequest should deserialize");
        assert_eq!(req.title, "Post-Procurement NPS Survey");
        assert_eq!(req.survey_type, Some("nps".to_string()));
        assert!(req.questions.is_some());
    }

    #[test]
    fn test_submit_survey_response_request() {
        let payload = json!({
            "survey_id": "srv_nps_2026",
            "respondent_id": "usr_procurement_lead",
            "score": 9,
            "feedback": "Flawless API integration and exceptional response times."
        });
        let req: SubmitSurveyResponseRequest = serde_json::from_value(payload).expect("SubmitSurveyResponseRequest should deserialize");
        assert_eq!(req.survey_id, "srv_nps_2026");
        assert_eq!(req.respondent_id, Some("usr_procurement_lead".to_string()));
        assert_eq!(req.score, Some(9));
        assert_eq!(req.feedback, Some("Flawless API integration and exceptional response times.".to_string()));
    }

    // ========================================================================
    // 6. REFERRALS, TICKETS & REVIEWS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_referral_request() {
        let payload = json!({
            "referrer_id": "usr_corp_lead",
            "referred_email": "partner_procurement@conglom.com",
            "referral_code": "REF-PARTNER-77",
            "reward_amount": 250.0
        });
        let req: CreateReferralRequest = serde_json::from_value(payload).expect("CreateReferralRequest should deserialize");
        assert_eq!(req.referrer_id, "usr_corp_lead");
        assert_eq!(req.referred_email, Some("partner_procurement@conglom.com".to_string()));
        assert_eq!(req.referral_code, Some("REF-PARTNER-77".to_string()));
        assert_eq!(req.reward_amount, Some(250.0));
    }

    #[test]
    fn test_distribute_ticket_request() {
        let payload = json!({
            "event_name": "Global Supply Chain Expo 2026",
            "attendee_name": "Marcus Vance",
            "attendee_email": "m.vance@logistics-intl.org",
            "tier": "executive_pass"
        });
        let req: DistributeTicketRequest = serde_json::from_value(payload).expect("DistributeTicketRequest should deserialize");
        assert_eq!(req.event_name, "Global Supply Chain Expo 2026");
        assert_eq!(req.attendee_name, "Marcus Vance");
        assert_eq!(req.attendee_email, "m.vance@logistics-intl.org");
        assert_eq!(req.tier, Some("executive_pass".to_string()));
    }

    #[test]
    fn test_schedule_review_request() {
        let scheduled_time = Utc.with_ymd_and_hms(2026, 12, 10, 14, 30, 0).unwrap();
        let payload = json!({
            "customer_id": "cust_bmw_supply",
            "order_id": "ord_gearbox_batch_44",
            "scheduled_at": "2026-12-10T14:30:00Z"
        });
        let req: ScheduleReviewRequest = serde_json::from_value(payload).expect("ScheduleReviewRequest should deserialize");
        assert_eq!(req.customer_id, "cust_bmw_supply");
        assert_eq!(req.order_id, "ord_gearbox_batch_44");
        assert_eq!(req.scheduled_at, Some(scheduled_time));
    }

    // ========================================================================
    // 7. AFFILIATES, CHURN, COMMISSIONS, PRICING & RECOMMENDATIONS CONTRACT TESTS
    // ========================================================================

    #[test]
    fn test_create_affiliate_request() {
        let payload = json!({
            "name": "AeroTech Procurement Network",
            "contact_email": "partners@aerotech-network.io",
            "commission_rate_pct": 12.5
        });
        let req: CreateAffiliateRequest = serde_json::from_value(payload).expect("CreateAffiliateRequest should deserialize");
        assert_eq!(req.name, "AeroTech Procurement Network");
        assert_eq!(req.contact_email, "partners@aerotech-network.io");
        assert_eq!(req.commission_rate_pct, Some(12.5));
    }

    #[test]
    fn test_track_affiliate_visit_request() {
        let payload = json!({
            "affiliate_code": "AFF-AEROTECH-2026",
            "session_id": "sess_tok_99182a"
        });
        let req: TrackAffiliateVisitRequest = serde_json::from_value(payload).expect("TrackAffiliateVisitRequest should deserialize");
        assert_eq!(req.affiliate_code, "AFF-AEROTECH-2026");
        assert_eq!(req.session_id, "sess_tok_99182a");
    }

    #[test]
    fn test_create_churn_score_request() {
        let payload = json!({
            "account_id": "acc_semiconductor_corp",
            "churn_score": 0.68,
            "risk_factors": [
                "declining_order_frequency",
                "delayed_invoice_payments",
                "support_ticket_escalations"
            ]
        });
        let req: CreateChurnScoreRequest = serde_json::from_value(payload).expect("CreateChurnScoreRequest should deserialize");
        assert_eq!(req.account_id, "acc_semiconductor_corp");
        assert!((req.churn_score - 0.68).abs() < f64::EPSILON);
        assert_eq!(req.risk_factors.as_ref().unwrap().len(), 3);
    }

    #[test]
    fn test_create_commission_rule_request() {
        let payload = json!({
            "role": "Strategic Account Director",
            "base_rate_pct": 6.5,
            "accelerator_rate_pct": 10.0
        });
        let req: CreateCommissionRuleRequest = serde_json::from_value(payload).expect("CreateCommissionRuleRequest should deserialize");
        assert_eq!(req.role, "Strategic Account Director");
        assert!((req.base_rate_pct - 6.5).abs() < f64::EPSILON);
        assert_eq!(req.accelerator_rate_pct, Some(10.0));
    }

    #[test]
    fn test_evaluate_pricing_request() {
        let payload = json!({
            "cart_items": [
                {
                    "sku": "SKU-VALVE-HYDRAULIC-DN50",
                    "quantity": 10,
                    "unit_price": 145.50
                },
                {
                    "sku": "SKU-SEAL-EPDM-O-RING",
                    "quantity": 100,
                    "unit_price": 2.25
                }
            ],
            "buyer_id": "buyer_tier1_auto"
        });
        let req: EvaluatePricingRequest = serde_json::from_value(payload).expect("EvaluatePricingRequest should deserialize");
        assert_eq!(req.cart_items.len(), 2);
        assert_eq!(req.cart_items[0].sku, "SKU-VALVE-HYDRAULIC-DN50");
        assert_eq!(req.cart_items[0].quantity, 10);
        assert!((req.cart_items[0].unit_price - 145.50).abs() < f64::EPSILON);
        assert_eq!(req.buyer_id, Some("buyer_tier1_auto".to_string()));
    }

    #[test]
    fn test_create_pricing_rule_request() {
        let payload = json!({
            "name": "High-Volume Hydraulics Tier",
            "discount_pct": 15.0,
            "min_quantity": 25,
            "target_skus": ["SKU-VALVE-HYDRAULIC-DN50", "SKU-VALVE-HYDRAULIC-DN80"]
        });
        let req: CreatePricingRuleRequest = serde_json::from_value(payload).expect("CreatePricingRuleRequest should deserialize");
        assert_eq!(req.name, "High-Volume Hydraulics Tier");
        assert!((req.discount_pct - 15.0).abs() < f64::EPSILON);
        assert_eq!(req.min_quantity, Some(25));
        assert_eq!(req.target_skus.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn test_cross_sell_recommend_request() {
        let payload = json!({
            "cart_skus": ["SKU-SERVO-MOTOR-2KW", "SKU-INVERTER-DRIVE"],
            "limit": 8
        });
        let req: CrossSellRecommendRequest = serde_json::from_value(payload).expect("CrossSellRecommendRequest should deserialize");
        assert_eq!(req.cart_skus.len(), 2);
        assert_eq!(req.limit, Some(8));
    }

    #[test]
    fn test_create_cross_sell_rule_request() {
        let payload = json!({
            "primary_sku": "SKU-ROBOTIC-ARM-6AXIS",
            "recommended_sku": "SKU-SAFETY-LIGHT-CURTAIN",
            "affinity_score": 0.92
        });
        let req: CreateCrossSellRuleRequest = serde_json::from_value(payload).expect("CreateCrossSellRuleRequest should deserialize");
        assert_eq!(req.primary_sku, "SKU-ROBOTIC-ARM-6AXIS");
        assert_eq!(req.recommended_sku, "SKU-SAFETY-LIGHT-CURTAIN");
        assert_eq!(req.affinity_score, Some(0.92));
    }

    // ========================================================================
    // 8. BUSINESS LOGIC INVARIANTS VALIDATION SUITE
    // ========================================================================

    #[test]
    fn test_invariant_campaign_budget_non_negative() {
        let valid = CreateCampaignRequest {
            name: "Summer Campaign".to_string(),
            campaign_type: "email".to_string(),
            target_segment_id: None,
            budget: 10000.0,
            scheduled_start: None,
        };
        assert!(check_create_campaign_invariants(&valid).is_ok());

        let zero_budget = CreateCampaignRequest {
            name: "Zero Budget Organic".to_string(),
            campaign_type: "organic_social".to_string(),
            target_segment_id: None,
            budget: 0.0,
            scheduled_start: None,
        };
        assert!(check_create_campaign_invariants(&zero_budget).is_ok());

        let negative_budget = CreateCampaignRequest {
            name: "Invalid Campaign".to_string(),
            campaign_type: "email".to_string(),
            target_segment_id: None,
            budget: -50.0,
            scheduled_start: None,
        };
        assert!(check_create_campaign_invariants(&negative_budget).is_err());
    }

    #[test]
    fn test_invariant_campaign_metrics_bounds() {
        let valid_metrics = CampaignMetrics {
            impressions: 1000,
            conversions: 50,
            revenue_generated: 4500.0,
        };
        assert!(check_campaign_metrics_invariants(&valid_metrics).is_ok());

        let invalid_conversions_exceeding_impressions = CampaignMetrics {
            impressions: 100,
            conversions: 150,
            revenue_generated: 500.0,
        };
        assert!(check_campaign_metrics_invariants(&invalid_conversions_exceeding_impressions).is_err());

        let negative_revenue = CampaignMetrics {
            impressions: 100,
            conversions: 10,
            revenue_generated: -100.0,
        };
        assert!(check_campaign_metrics_invariants(&negative_revenue).is_err());
    }

    #[test]
    fn test_invariant_pricing_discount_bounds() {
        // Valid 0% to 100%
        let valid_rule = CreatePricingRuleRequest {
            name: "Bulk Order Tier".to_string(),
            discount_pct: 25.0,
            min_quantity: Some(5),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&valid_rule).is_ok());

        let border_zero = CreatePricingRuleRequest {
            name: "No Discount".to_string(),
            discount_pct: 0.0,
            min_quantity: Some(1),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&border_zero).is_ok());

        let border_hundred = CreatePricingRuleRequest {
            name: "Full 100% Promo".to_string(),
            discount_pct: 100.0,
            min_quantity: Some(1),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&border_hundred).is_ok());

        // Negative discount
        let invalid_neg = CreatePricingRuleRequest {
            name: "Negative Discount".to_string(),
            discount_pct: -5.0,
            min_quantity: Some(1),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&invalid_neg).is_err());

        // Above 100%
        let invalid_over = CreatePricingRuleRequest {
            name: "Excessive Discount".to_string(),
            discount_pct: 120.0,
            min_quantity: Some(1),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&invalid_over).is_err());

        // Min quantity < 1
        let invalid_min_q = CreatePricingRuleRequest {
            name: "Zero Quantity".to_string(),
            discount_pct: 10.0,
            min_quantity: Some(0),
            target_skus: None,
        };
        assert!(check_create_pricing_rule_invariants(&invalid_min_q).is_err());
    }

    #[test]
    fn test_invariant_churn_score_bounds() {
        let valid_low = CreateChurnScoreRequest {
            account_id: "acc_healthy".to_string(),
            churn_score: 0.0,
            risk_factors: None,
        };
        assert!(check_create_churn_score_invariants(&valid_low).is_ok());

        let valid_mid = CreateChurnScoreRequest {
            account_id: "acc_medium_risk".to_string(),
            churn_score: 0.55,
            risk_factors: Some(vec!["payment_delay".to_string()]),
        };
        assert!(check_create_churn_score_invariants(&valid_mid).is_ok());

        let valid_high = CreateChurnScoreRequest {
            account_id: "acc_critical_risk".to_string(),
            churn_score: 1.0,
            risk_factors: None,
        };
        assert!(check_create_churn_score_invariants(&valid_high).is_ok());

        // Out of bounds: < 0.0
        let negative = CreateChurnScoreRequest {
            account_id: "acc_bad".to_string(),
            churn_score: -0.1,
            risk_factors: None,
        };
        assert!(check_create_churn_score_invariants(&negative).is_err());

        // Out of bounds: > 1.0
        let over_one = CreateChurnScoreRequest {
            account_id: "acc_bad".to_string(),
            churn_score: 1.05,
            risk_factors: None,
        };
        assert!(check_create_churn_score_invariants(&over_one).is_err());
    }

    #[test]
    fn test_invariant_loyalty_tier_points_and_multiplier() {
        let valid = CreateLoyaltyTierRequest {
            name: "Gold".to_string(),
            min_points: 1000,
            multiplier: 1.5,
            benefits: None,
            perks: None,
        };
        assert!(check_create_loyalty_tier_invariants(&valid).is_ok());

        let negative_points = CreateLoyaltyTierRequest {
            name: "Invalid Points".to_string(),
            min_points: -100,
            multiplier: 1.5,
            benefits: None,
            perks: None,
        };
        assert!(check_create_loyalty_tier_invariants(&negative_points).is_err());

        let zero_multiplier = CreateLoyaltyTierRequest {
            name: "Zero Multiplier".to_string(),
            min_points: 0,
            multiplier: 0.0,
            benefits: None,
            perks: None,
        };
        assert!(check_create_loyalty_tier_invariants(&zero_multiplier).is_err());
    }

    #[test]
    fn test_invariant_cart_item_pricing() {
        let valid = CartItemPricingReq {
            sku: "SKU-ROD-TITANIUM-01".to_string(),
            quantity: 5,
            unit_price: 320.0,
        };
        assert!(check_cart_item_pricing_invariants(&valid).is_ok());

        let zero_quantity = CartItemPricingReq {
            sku: "SKU-ROD-TITANIUM-01".to_string(),
            quantity: 0,
            unit_price: 320.0,
        };
        assert!(check_cart_item_pricing_invariants(&zero_quantity).is_err());

        let negative_price = CartItemPricingReq {
            sku: "SKU-ROD-TITANIUM-01".to_string(),
            quantity: 1,
            unit_price: -10.0,
        };
        assert!(check_cart_item_pricing_invariants(&negative_price).is_err());
    }

    #[test]
    fn test_invariant_cross_sell_rules() {
        let valid = CreateCrossSellRuleRequest {
            primary_sku: "SKU-PRINTER-INDUSTRIAL".to_string(),
            recommended_sku: "SKU-TONER-CARTRIDGE-BLK".to_string(),
            affinity_score: Some(0.85),
        };
        assert!(check_create_cross_sell_rule_invariants(&valid).is_ok());

        // Self-referencing recommendation
        let self_recommend = CreateCrossSellRuleRequest {
            primary_sku: "SKU-SAME".to_string(),
            recommended_sku: "SKU-SAME".to_string(),
            affinity_score: Some(0.5),
        };
        assert!(check_create_cross_sell_rule_invariants(&self_recommend).is_err());

        // Affinity score > 1.0
        let invalid_affinity = CreateCrossSellRuleRequest {
            primary_sku: "SKU-A".to_string(),
            recommended_sku: "SKU-B".to_string(),
            affinity_score: Some(1.2),
        };
        assert!(check_create_cross_sell_rule_invariants(&invalid_affinity).is_err());
    }

    #[test]
    fn test_invariant_email_formats() {
        assert!(validate_email("user@example.com").is_ok());
        assert!(validate_email("procurement.dept@megacorp.co.uk").is_ok());

        assert!(validate_email("invalid-email").is_err());
        assert!(validate_email("@missing-user.com").is_err());
        assert!(validate_email("missing-domain@").is_err());
    }

    #[test]
    fn test_invariant_survey_score_bounds() {
        let valid_response = SubmitSurveyResponseRequest {
            survey_id: "survey_01".to_string(),
            respondent_id: None,
            score: Some(8),
            feedback: None,
        };
        assert!(check_submit_survey_response_invariants(&valid_response).is_ok());

        let zero_score = SubmitSurveyResponseRequest {
            survey_id: "survey_01".to_string(),
            respondent_id: None,
            score: Some(0),
            feedback: None,
        };
        assert!(check_submit_survey_response_invariants(&zero_score).is_err());

        let eleven_score = SubmitSurveyResponseRequest {
            survey_id: "survey_01".to_string(),
            respondent_id: None,
            score: Some(11),
            feedback: None,
        };
        assert!(check_submit_survey_response_invariants(&eleven_score).is_err());
    }

    #[test]
    fn test_invariant_commission_rates() {
        let valid = CreateCommissionRuleRequest {
            role: "Partner Specialist".to_string(),
            base_rate_pct: 10.0,
            accelerator_rate_pct: Some(15.0),
        };
        assert!(check_create_commission_rule_invariants(&valid).is_ok());

        let negative_base = CreateCommissionRuleRequest {
            role: "Specialist".to_string(),
            base_rate_pct: -2.0,
            accelerator_rate_pct: None,
        };
        assert!(check_create_commission_rule_invariants(&negative_base).is_err());

        let excessive_accel = CreateCommissionRuleRequest {
            role: "Specialist".to_string(),
            base_rate_pct: 5.0,
            accelerator_rate_pct: Some(110.0),
        };
        assert!(check_create_commission_rule_invariants(&excessive_accel).is_err());
    }

    #[test]
    fn test_invariant_throttle_rate() {
        let valid = LaunchCampaignActionRequest {
            dry_run: Some(false),
            throttle_rate_per_sec: Some(50),
        };
        assert!(check_launch_campaign_action_invariants(&valid).is_ok());

        let zero_rate = LaunchCampaignActionRequest {
            dry_run: Some(false),
            throttle_rate_per_sec: Some(0),
        };
        assert!(check_launch_campaign_action_invariants(&zero_rate).is_err());

        let negative_rate = LaunchCampaignActionRequest {
            dry_run: Some(false),
            throttle_rate_per_sec: Some(-10),
        };
        assert!(check_launch_campaign_action_invariants(&negative_rate).is_err());
    }

    #[test]
    fn test_invariant_update_campaign_budget() {
        let valid = UpdateCampaignRequest {
            name: Some("Valid Name".to_string()),
            budget: Some(15000.0),
            status: Some("active".to_string()),
        };
        assert!(check_update_campaign_invariants(&valid).is_ok());

        let invalid_budget = UpdateCampaignRequest {
            name: None,
            budget: Some(-10.0),
            status: None,
        };
        assert!(check_update_campaign_invariants(&invalid_budget).is_err());

        let invalid_empty_name = UpdateCampaignRequest {
            name: Some("  ".to_string()),
            budget: None,
            status: None,
        };
        assert!(check_update_campaign_invariants(&invalid_empty_name).is_err());
    }

    #[test]
    fn test_invariant_abandoned_cart_action() {
        let valid = AbandonedCartActionRequest {
            cart_id: "cart_99".to_string(),
            customer_email: Some("valid@company.com".to_string()),
            buyer_id: None,
            discount_code: None,
        };
        assert!(check_abandoned_cart_action_invariants(&valid).is_ok());

        let empty_cart = AbandonedCartActionRequest {
            cart_id: "".to_string(),
            customer_email: None,
            buyer_id: None,
            discount_code: None,
        };
        assert!(check_abandoned_cart_action_invariants(&empty_cart).is_err());

        let bad_email = AbandonedCartActionRequest {
            cart_id: "cart_1".to_string(),
            customer_email: Some("invalid_email".to_string()),
            buyer_id: None,
            discount_code: None,
        };
        assert!(check_abandoned_cart_action_invariants(&bad_email).is_err());
    }

    #[test]
    fn test_invariant_update_loyalty_tier() {
        let valid = UpdateLoyaltyTierRequest {
            name: Some("Gold Plus".to_string()),
            min_points: Some(20000),
            multiplier: Some(2.0),
            benefits: None,
        };
        assert!(check_update_loyalty_tier_invariants(&valid).is_ok());

        let invalid_points = UpdateLoyaltyTierRequest {
            name: None,
            min_points: Some(-5),
            multiplier: None,
            benefits: None,
        };
        assert!(check_update_loyalty_tier_invariants(&invalid_points).is_err());

        let invalid_multiplier = UpdateLoyaltyTierRequest {
            name: None,
            min_points: None,
            multiplier: Some(0.0),
            benefits: None,
        };
        assert!(check_update_loyalty_tier_invariants(&invalid_multiplier).is_err());
    }

    #[test]
    fn test_invariant_promotion_rules() {
        let valid_pct = CreatePromotionRequest {
            code: "PROMO20".to_string(),
            discount_type: "percentage".to_string(),
            value: 20.0,
            budget_cap: Some(5000.0),
        };
        assert!(check_create_promotion_invariants(&valid_pct).is_ok());

        let invalid_pct_over = CreatePromotionRequest {
            code: "PROMO150".to_string(),
            discount_type: "percentage".to_string(),
            value: 150.0,
            budget_cap: None,
        };
        assert!(check_create_promotion_invariants(&invalid_pct_over).is_err());

        let invalid_code = CreatePromotionRequest {
            code: "".to_string(),
            discount_type: "fixed_amount".to_string(),
            value: 25.0,
            budget_cap: None,
        };
        assert!(check_create_promotion_invariants(&invalid_code).is_err());

        let valid_update = UpdatePromotionRequest {
            budget_cap: Some(10000.0),
            is_active: Some(true),
        };
        assert!(check_update_promotion_invariants(&valid_update).is_ok());

        let invalid_update_cap = UpdatePromotionRequest {
            budget_cap: Some(-500.0),
            is_active: None,
        };
        assert!(check_update_promotion_invariants(&invalid_update_cap).is_err());
    }

    #[test]
    fn test_invariant_geo_validate_and_budget_caps() {
        let valid_geo = GeoValidateRequest {
            promo_code: "SUMMER_DE".to_string(),
            country_code: "DE".to_string(),
            postal_code: Some("80331".to_string()),
        };
        assert!(check_geo_validate_invariants(&valid_geo).is_ok());

        let invalid_country = GeoValidateRequest {
            promo_code: "PROMO".to_string(),
            country_code: "GERMANY_LONG".to_string(),
            postal_code: None,
        };
        assert!(check_geo_validate_invariants(&invalid_country).is_err());

        let valid_cap = SetBudgetCapsRequest {
            max_budget: 25000.0,
            alert_threshold_pct: Some(75.0),
        };
        assert!(check_set_budget_caps_invariants(&valid_cap).is_ok());

        let invalid_cap = SetBudgetCapsRequest {
            max_budget: -100.0,
            alert_threshold_pct: None,
        };
        assert!(check_set_budget_caps_invariants(&invalid_cap).is_err());

        let invalid_threshold = SetBudgetCapsRequest {
            max_budget: 1000.0,
            alert_threshold_pct: Some(125.0),
        };
        assert!(check_set_budget_caps_invariants(&invalid_threshold).is_err());
    }

    #[test]
    fn test_invariant_subscription_rules() {
        let valid = CreateSubscriptionRequest {
            account_id: "acc_1".to_string(),
            plan_id: "plan_scale".to_string(),
            billing_interval: Some("monthly".to_string()),
        };
        assert!(check_create_subscription_invariants(&valid).is_ok());

        let invalid_interval = CreateSubscriptionRequest {
            account_id: "acc_1".to_string(),
            plan_id: "plan_scale".to_string(),
            billing_interval: Some("bi_weekly_nonexistent".to_string()),
        };
        assert!(check_create_subscription_invariants(&invalid_interval).is_err());

        let empty_account = CreateSubscriptionRequest {
            account_id: " ".to_string(),
            plan_id: "plan_scale".to_string(),
            billing_interval: None,
        };
        assert!(check_create_subscription_invariants(&empty_account).is_err());
    }

    #[test]
    fn test_invariant_forms_and_surveys() {
        let valid_form = CreateFormRequest {
            title: "Vendor Form".to_string(),
            description: None,
            fields: None,
        };
        assert!(check_create_form_invariants(&valid_form).is_ok());

        let empty_form = CreateFormRequest {
            title: "".to_string(),
            description: None,
            fields: None,
        };
        assert!(check_create_form_invariants(&empty_form).is_err());

        let valid_survey = CreateSurveyRequest {
            title: "Client Feedback".to_string(),
            survey_type: Some("csat".to_string()),
            questions: None,
        };
        assert!(check_create_survey_invariants(&valid_survey).is_ok());

        let empty_survey = CreateSurveyRequest {
            title: "  ".to_string(),
            survey_type: None,
            questions: None,
        };
        assert!(check_create_survey_invariants(&empty_survey).is_err());
    }

    #[test]
    fn test_invariant_referrals_tickets_and_reviews() {
        let valid_referral = CreateReferralRequest {
            referrer_id: "usr_ref".to_string(),
            referred_email: Some("partner@vendor.org".to_string()),
            referral_code: None,
            reward_amount: Some(50.0),
        };
        assert!(check_create_referral_invariants(&valid_referral).is_ok());

        let invalid_referral_amount = CreateReferralRequest {
            referrer_id: "usr_ref".to_string(),
            referred_email: None,
            referral_code: None,
            reward_amount: Some(-10.0),
        };
        assert!(check_create_referral_invariants(&invalid_referral_amount).is_err());

        let valid_ticket = DistributeTicketRequest {
            event_name: "Annual Expo".to_string(),
            attendee_name: "Jane Doe".to_string(),
            attendee_email: "jane@corp.com".to_string(),
            tier: None,
        };
        assert!(check_distribute_ticket_invariants(&valid_ticket).is_ok());

        let invalid_ticket_email = DistributeTicketRequest {
            event_name: "Annual Expo".to_string(),
            attendee_name: "Jane Doe".to_string(),
            attendee_email: "bad_email_format".to_string(),
            tier: None,
        };
        assert!(check_distribute_ticket_invariants(&invalid_ticket_email).is_err());

        let valid_review = ScheduleReviewRequest {
            customer_id: "cust_1".to_string(),
            order_id: "ord_1".to_string(),
            scheduled_at: None,
        };
        assert!(check_schedule_review_invariants(&valid_review).is_ok());

        let empty_order = ScheduleReviewRequest {
            customer_id: "cust_1".to_string(),
            order_id: "  ".to_string(),
            scheduled_at: None,
        };
        assert!(check_schedule_review_invariants(&empty_order).is_err());
    }

    #[test]
    fn test_invariant_affiliates_and_visits() {
        let valid_affiliate = CreateAffiliateRequest {
            name: "Affiliate Pro".to_string(),
            contact_email: "aff@pro.io".to_string(),
            commission_rate_pct: Some(15.0),
        };
        assert!(check_create_affiliate_invariants(&valid_affiliate).is_ok());

        let invalid_affiliate_rate = CreateAffiliateRequest {
            name: "Affiliate Pro".to_string(),
            contact_email: "aff@pro.io".to_string(),
            commission_rate_pct: Some(120.0),
        };
        assert!(check_create_affiliate_invariants(&invalid_affiliate_rate).is_err());

        let valid_visit = TrackAffiliateVisitRequest {
            affiliate_code: "AFF-001".to_string(),
            session_id: "sess_123".to_string(),
        };
        assert!(check_track_affiliate_visit_invariants(&valid_visit).is_ok());

        let empty_visit_session = TrackAffiliateVisitRequest {
            affiliate_code: "AFF-001".to_string(),
            session_id: "".to_string(),
        };
        assert!(check_track_affiliate_visit_invariants(&empty_visit_session).is_err());
    }

    #[test]
    fn test_invariant_pricing_evaluation_and_recommendations() {
        let valid_eval = EvaluatePricingRequest {
            cart_items: vec![CartItemPricingReq {
                sku: "SKU-PUMP-01".to_string(),
                quantity: 2,
                unit_price: 199.99,
            }],
            buyer_id: Some("buyer_7".to_string()),
        };
        assert!(check_evaluate_pricing_invariants(&valid_eval).is_ok());

        let empty_cart = EvaluatePricingRequest {
            cart_items: vec![],
            buyer_id: None,
        };
        assert!(check_evaluate_pricing_invariants(&empty_cart).is_err());

        let valid_rec = CrossSellRecommendRequest {
            cart_skus: vec!["SKU-A".to_string()],
            limit: Some(10),
        };
        assert!(check_cross_sell_recommend_invariants(&valid_rec).is_ok());

        let invalid_rec_limit = CrossSellRecommendRequest {
            cart_skus: vec!["SKU-A".to_string()],
            limit: Some(0),
        };
        assert!(check_cross_sell_recommend_invariants(&invalid_rec_limit).is_err());
    }

}
