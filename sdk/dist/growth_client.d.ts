import { FabricApiClient } from './api';
export interface Campaign {
    id: string;
    name: string;
    type: string;
    target_segment_id?: string;
    budget: number;
    status: string;
    metrics?: {
        impressions: number;
        conversions: number;
        revenue_generated: number;
    };
    created_at: string;
}
export declare class GrowthClient {
    private client;
    constructor(client: FabricApiClient);
    createCampaign(req: {
        name: string;
        type: string;
        target_segment_id?: string;
        budget: number;
        scheduled_start?: string;
    }): Promise<Campaign>;
    listCampaigns(query?: {
        status?: string;
        page?: number;
        limit?: number;
    }): Promise<{
        items: Campaign[];
        total: number;
        page: number;
        limit: number;
    }>;
    getCampaign(id: string): Promise<Campaign>;
    updateCampaign(id: string, req: {
        name?: string;
        budget?: number;
        status?: string;
    }): Promise<any>;
    deleteCampaign(id: string): Promise<void>;
    launchCampaign(id: string, req?: {
        dry_run?: boolean;
        throttle_rate_per_sec?: number;
    }): Promise<any>;
    triggerCartRecovery(id: string, req: {
        cart_id: string;
        customer_email?: string;
        buyer_id?: string;
        discount_code?: string;
    }): Promise<any>;
    generateCampaignCopy(id: string, req: {
        prompt?: string;
        topic?: string;
        tone?: string;
    }): Promise<any>;
    launchCampaignLegacy(req: {
        campaign_id: string;
        dry_run?: boolean;
    }): Promise<any>;
    triggerCartRecoveryLegacy(req: {
        cart_id: string;
        buyer_id?: string;
    }): Promise<any>;
    generateCampaignCopyLegacy(req: {
        topic: string;
    }): Promise<any>;
    createLoyaltyTier(req: {
        name: string;
        min_points: number;
        multiplier: number;
        benefits?: string[];
        perks?: string[];
    }): Promise<any>;
    listLoyaltyTiers(): Promise<{
        items: any[];
        total: number;
    }>;
    getLoyaltyTier(id: string): Promise<any>;
    updateLoyaltyTier(id: string, req: {
        name?: string;
        min_points?: number;
        multiplier?: number;
        benefits?: string[];
    }): Promise<any>;
    deleteLoyaltyTier(id: string): Promise<void>;
    createPromotion(req: {
        code: string;
        discount_type: string;
        value: number;
        budget_cap?: number;
    }): Promise<any>;
    listPromotions(query?: {
        active_only?: boolean;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    getPromotion(id: string): Promise<any>;
    updatePromotion(id: string, req: {
        budget_cap?: number;
        is_active?: boolean;
    }): Promise<any>;
    deletePromotion(id: string): Promise<void>;
    validateGeoPromotion(req: {
        promo_code: string;
        country_code: string;
        postal_code?: string;
    }): Promise<any>;
    setPromotionBudgetCaps(id: string, req: {
        max_budget: number;
        alert_threshold_pct?: number;
    }): Promise<any>;
    setPromotionBudgetCapsLegacy(req: {
        promotion_id: string;
        max_budget: number;
    }): Promise<any>;
    createSubscription(req: {
        account_id: string;
        plan_id: string;
        billing_interval?: string;
    }): Promise<any>;
    listSubscriptions(query?: {
        status?: string;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    getSubscription(id: string): Promise<any>;
    updateSubscription(id: string, req: {
        plan_id?: string;
        status?: string;
    }): Promise<any>;
    deleteSubscription(id: string): Promise<void>;
    createForm(req: {
        title: string;
        description?: string;
        fields?: any[];
    }): Promise<any>;
    listForms(): Promise<{
        items: any[];
        total: number;
    }>;
    getForm(id: string): Promise<any>;
    updateForm(id: string, req: {
        title?: string;
        description?: string;
        fields?: any[];
    }): Promise<any>;
    deleteForm(id: string): Promise<void>;
    createSurvey(req: {
        title: string;
        survey_type?: string;
        questions?: any[];
    }): Promise<any>;
    listSurveys(): Promise<{
        items: any[];
        total: number;
    }>;
    getSurvey(id: string): Promise<any>;
    updateSurvey(id: string, req: {
        title?: string;
        status?: string;
    }): Promise<any>;
    deleteSurvey(id: string): Promise<void>;
    submitSurveyResponse(req: {
        survey_id: string;
        respondent_id?: string;
        score?: number;
        feedback?: string;
    }): Promise<any>;
    createReferral(req: {
        referrer_id: string;
        referred_email?: string;
        referral_code?: string;
        reward_amount?: number;
    }): Promise<any>;
    listReferrals(): Promise<{
        items: any[];
        total: number;
    }>;
    getReferral(id: string): Promise<any>;
    updateReferral(id: string, req: {
        status?: string;
        reward_amount?: number;
    }): Promise<any>;
    deleteReferral(id: string): Promise<void>;
    distributeEventTicket(req: {
        event_name: string;
        attendee_name: string;
        attendee_email: string;
        tier?: string;
    }): Promise<any>;
    listEventTickets(): Promise<{
        items: any[];
        total: number;
    }>;
    getEventTicket(id: string): Promise<any>;
    updateEventTicket(id: string, req: {
        status?: string;
    }): Promise<any>;
    deleteEventTicket(id: string): Promise<void>;
    scheduleReviewSolicitation(req: {
        customer_id: string;
        order_id: string;
        scheduled_at?: string;
    }): Promise<any>;
    listReviewSolicitations(): Promise<{
        items: any[];
        total: number;
    }>;
    getReviewSolicitation(id: string): Promise<any>;
    updateReviewSolicitation(id: string, req: {
        status?: string;
    }): Promise<any>;
    deleteReviewSolicitation(id: string): Promise<void>;
    createAffiliate(req: {
        name: string;
        contact_email: string;
        commission_rate_pct?: number;
    }): Promise<any>;
    listAffiliates(query?: {
        status?: string;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    getAffiliate(id: string): Promise<any>;
    updateAffiliate(id: string, req: {
        commission_rate_pct?: number;
        status?: string;
    }): Promise<any>;
    deleteAffiliate(id: string): Promise<void>;
    trackAffiliateVisit(req: {
        affiliate_code: string;
        session_id: string;
    }): Promise<any>;
    getAffiliatesLedger(query?: {
        status?: string;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    getAffiliateLedger(id: string): Promise<any>;
    updateAffiliateLedgerLegacy(req: {
        affiliate_id: string;
        amount: number;
        type: string;
    }): Promise<any>;
    createChurnScore(req: {
        account_id: string;
        churn_score: number;
        risk_factors?: string[];
    }): Promise<any>;
    listChurnScores(query?: {
        threshold?: number;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    getChurnScore(id: string): Promise<any>;
    updateChurnScore(id: string, req: {
        churn_score?: number;
        intervention_status?: string;
    }): Promise<any>;
    deleteChurnScore(id: string): Promise<void>;
    createCommissionRule(req: {
        role: string;
        base_rate_pct: number;
        accelerator_rate_pct?: number;
    }): Promise<any>;
    listCommissions(): Promise<{
        items: any[];
        total: number;
    }>;
    getCommissionRule(id: string): Promise<any>;
    updateCommissionRule(id: string, req: {
        base_rate_pct?: number;
        accelerator_rate_pct?: number;
    }): Promise<any>;
    deleteCommissionRule(id: string): Promise<void>;
    evaluateCartPricing(req: {
        cart_items: Array<{
            sku: string;
            quantity: number;
            unit_price: number;
        }>;
        buyer_id?: string;
    }): Promise<any>;
    listPricingRules(): Promise<{
        items: any[];
        total: number;
    }>;
    createPricingRule(req: {
        name: string;
        discount_pct: number;
        min_quantity?: number;
        target_skus?: string[];
    }): Promise<any>;
    getPricingRule(id: string): Promise<any>;
    updatePricingRule(id: string, req: {
        discount_pct?: number;
        min_quantity?: number;
        is_active?: boolean;
    }): Promise<any>;
    deletePricingRule(id: string): Promise<void>;
    getDynamicPriceLegacy(query: {
        sku: string;
    }): Promise<any>;
    getCrossSellRecommendations(req: {
        cart_skus: string[];
        limit?: number;
    }): Promise<any>;
    listCrossSellRules(): Promise<{
        items: any[];
        total: number;
    }>;
    createCrossSellRule(req: {
        primary_sku: string;
        recommended_sku: string;
        affinity_score?: number;
    }): Promise<any>;
    getCrossSellRule(id: string): Promise<any>;
    updateCrossSellRule(id: string, req: {
        affinity_score?: number;
        is_active?: boolean;
    }): Promise<any>;
    deleteCrossSellRule(id: string): Promise<void>;
}
