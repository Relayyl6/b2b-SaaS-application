use actix_web::web;
use platform::middleware::RequirePermission;
use crate::handlers::growth_handlers::*;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/growth")
            // ── Campaigns (literal legacy actions BEFORE /{id}) ────────────
            .service(
                web::scope("/campaigns")
                    .route("", web::post().to(growth_create_campaign).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_campaigns).wrap(RequirePermission::new("growth:read")))
                    .route("/launch", web::post().to(growth_campaign_launch_legacy).wrap(RequirePermission::new("growth:write")))
                    .route("/abandoned-cart", web::post().to(growth_campaign_abandoned_cart_legacy).wrap(RequirePermission::new("growth:write")))
                    .route("/generate-copy", web::post().to(growth_campaign_generate_copy_legacy).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::get().to(growth_get_campaign).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_campaign).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_campaign).wrap(RequirePermission::new("growth:admin")))
                    .route("/{id}/launch", web::post().to(growth_launch_campaign_by_id).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}/reach", web::post().to(growth_get_campaign_reach).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}/abandoned-cart", web::post().to(growth_campaign_abandoned_cart).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}/generate-copy", web::post().to(growth_campaign_generate_copy).wrap(RequirePermission::new("growth:write"))),
            )

            // ── Loyalty Tiers ───────────────────────────────────────────────
            .service(
                web::scope("/loyalty/tiers")
                    .route("", web::post().to(growth_create_loyalty_tier).wrap(RequirePermission::new("growth:admin")))
                    .route("", web::get().to(growth_list_loyalty_tiers).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_loyalty_tier).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::put().to(growth_update_loyalty_tier).wrap(RequirePermission::new("growth:admin")))
                    .route("/{id}", web::delete().to(growth_delete_loyalty_tier).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Promotions (literal paths BEFORE /{id}) ─────────────────────
            .service(
                web::scope("/promotions")
                    .route("", web::post().to(growth_create_promotion).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_promotions).wrap(RequirePermission::new("growth:read")))
                    .route("/geo-validate", web::post().to(growth_validate_geo_promotion).wrap(RequirePermission::new("growth:read")))
                    .route("/budget-caps", web::post().to(growth_set_promotion_budget_caps_legacy).wrap(RequirePermission::new("growth:admin")))
                    .route("/{id}", web::get().to(growth_get_promotion).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_promotion).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_promotion).wrap(RequirePermission::new("growth:admin")))
                    .route("/{id}/budget-caps", web::post().to(growth_set_promotion_budget_caps).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Subscriptions ───────────────────────────────────────────────
            .service(
                web::scope("/subscriptions")
                    .route("", web::post().to(growth_create_subscription).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_subscriptions).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_subscription).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_subscription).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_subscription).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Forms ───────────────────────────────────────────────────────
            .service(
                web::scope("/forms")
                    .route("", web::post().to(growth_create_form).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_forms).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_form).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_form).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_form).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Surveys (literal /submit BEFORE /{id}) ─────────────────────
            .service(
                web::scope("/surveys")
                    .route("", web::post().to(growth_create_survey).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_surveys).wrap(RequirePermission::new("growth:read")))
                    .route("/submit", web::post().to(growth_submit_survey_response).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::get().to(growth_get_survey).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_survey).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_survey).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Referrals ───────────────────────────────────────────────────
            .service(
                web::scope("/referrals")
                    .route("", web::post().to(growth_create_referral).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_referrals).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_referral).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_referral).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_referral).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Event Tickets ───────────────────────────────────────────────
            .service(
                web::scope("/event-tickets")
                    .route("", web::post().to(growth_distribute_event_ticket).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_event_tickets).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_event_ticket).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_event_ticket).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_event_ticket).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Review Solicitations ────────────────────────────────────────
            .service(
                web::scope("/review-solicitations")
                    .route("", web::post().to(growth_schedule_review_solicitation).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_review_solicitations).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_review_solicitation).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_review_solicitation).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_review_solicitation).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Affiliates ──────────────────────────────────────────────────
            .service(
                web::scope("/affiliates")
                    .route("", web::post().to(growth_create_affiliate).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_affiliates).wrap(RequirePermission::new("growth:read")))
                    .route("/track", web::post().to(growth_track_affiliate_visit).wrap(RequirePermission::new("growth:write")))
                    .route("/ledger", web::get().to(growth_get_affiliates_ledger).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_affiliate).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_affiliate).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_affiliate).wrap(RequirePermission::new("growth:admin")))
                    .route("/{id}/ledger", web::get().to(growth_get_affiliate_ledger).wrap(RequirePermission::new("growth:read"))),
            )
            .route("/affiliate-ledger", web::post().to(growth_update_affiliate_ledger_legacy).wrap(RequirePermission::new("growth:admin")))

            // ── Churn Scores ────────────────────────────────────────────────
            .service(
                web::scope("/churn-scores")
                    .route("", web::post().to(growth_create_churn_score).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_churn_scores).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_churn_score).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_churn_score).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_churn_score).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Commissions ─────────────────────────────────────────────────
            .service(
                web::scope("/commissions")
                    .route("", web::post().to(growth_create_commission_rule).wrap(RequirePermission::new("growth:write")))
                    .route("", web::get().to(growth_list_commission_rules).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_commission_rule).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_commission_rule).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_commission_rule).wrap(RequirePermission::new("growth:admin"))),
            )

            // ── Pricing ─────────────────────────────────────────────────────
            .service(
                web::scope("/pricing")
                    .route("/evaluate", web::post().to(growth_evaluate_cart_pricing).wrap(RequirePermission::new("growth:read")))
                    .route("/rules", web::get().to(growth_list_pricing_rules).wrap(RequirePermission::new("growth:read")))
                    .route("/rules", web::post().to(growth_create_pricing_rule).wrap(RequirePermission::new("growth:write")))
                    .route("/rules/{id}", web::get().to(growth_get_pricing_rule).wrap(RequirePermission::new("growth:read")))
                    .route("/rules/{id}", web::patch().to(growth_update_pricing_rule).wrap(RequirePermission::new("growth:write")))
                    .route("/rules/{id}", web::delete().to(growth_delete_pricing_rule).wrap(RequirePermission::new("growth:admin")))
                    .route("/dynamic", web::get().to(growth_get_dynamic_price_legacy).wrap(RequirePermission::new("growth:read"))),
            )

            // ── Recommendations (Cross-Sell — distinct /evaluate vs POST "") ──
            .service(
                web::scope("/recommendations/cross-sell")
                    .route("", web::get().to(growth_list_cross_sell_rules).wrap(RequirePermission::new("growth:read")))
                    .route("", web::post().to(growth_create_cross_sell_rule).wrap(RequirePermission::new("growth:write")))
                    .route("/evaluate", web::post().to(growth_get_cross_sell_recommendations).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::get().to(growth_get_cross_sell_rule).wrap(RequirePermission::new("growth:read")))
                    .route("/{id}", web::patch().to(growth_update_cross_sell_rule).wrap(RequirePermission::new("growth:write")))
                    .route("/{id}", web::delete().to(growth_delete_cross_sell_rule).wrap(RequirePermission::new("growth:admin"))),
            ),
    );
}
