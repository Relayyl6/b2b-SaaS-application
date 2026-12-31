"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.GrowthClient = void 0;
class GrowthClient {
    constructor(client) {
        this.client = client;
    }
    // ── Campaigns ──────────────────────────────────────────────────────────
    async createCampaign(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns', req);
    }
    async listCampaigns(query) {
        const q = new URLSearchParams();
        if (query?.status)
            q.set('status', query.status);
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/growth/campaigns${qs}`);
    }
    async getCampaign(id) {
        return this.client.request('GET', `/api/v1/growth/campaigns/${id}`);
    }
    async updateCampaign(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/campaigns/${id}`, req);
    }
    async deleteCampaign(id) {
        return this.client.request('DELETE', `/api/v1/growth/campaigns/${id}`);
    }
    async launchCampaign(id, req) {
        return this.client.request('POST', `/api/v1/growth/campaigns/${id}/launch`, req || {});
    }
    async triggerCartRecovery(id, req) {
        return this.client.request('POST', `/api/v1/growth/campaigns/${id}/abandoned-cart`, req);
    }
    async generateCampaignCopy(id, req) {
        return this.client.request('POST', `/api/v1/growth/campaigns/${id}/generate-copy`, req);
    }
    async launchCampaignLegacy(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns/launch', req);
    }
    async triggerCartRecoveryLegacy(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns/abandoned-cart', req);
    }
    async generateCampaignCopyLegacy(req) {
        return this.client.request('POST', '/api/v1/growth/campaigns/generate-copy', req);
    }
    // ── Loyalty Tiers ──────────────────────────────────────────────────────
    async createLoyaltyTier(req) {
        return this.client.request('POST', '/api/v1/growth/loyalty/tiers', req);
    }
    async listLoyaltyTiers() {
        return this.client.request('GET', '/api/v1/growth/loyalty/tiers');
    }
    async getLoyaltyTier(id) {
        return this.client.request('GET', `/api/v1/growth/loyalty/tiers/${id}`);
    }
    async updateLoyaltyTier(id, req) {
        return this.client.request('PUT', `/api/v1/growth/loyalty/tiers/${id}`, req);
    }
    async deleteLoyaltyTier(id) {
        return this.client.request('DELETE', `/api/v1/growth/loyalty/tiers/${id}`);
    }
    // ── Promotions ─────────────────────────────────────────────────────────
    async createPromotion(req) {
        return this.client.request('POST', '/api/v1/growth/promotions', req);
    }
    async listPromotions(query) {
        return this.client.request('GET', '/api/v1/growth/promotions');
    }
    async getPromotion(id) {
        return this.client.request('GET', `/api/v1/growth/promotions/${id}`);
    }
    async updatePromotion(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/promotions/${id}`, req);
    }
    async deletePromotion(id) {
        return this.client.request('DELETE', `/api/v1/growth/promotions/${id}`);
    }
    async validateGeoPromotion(req) {
        return this.client.request('POST', '/api/v1/growth/promotions/geo-validate', req);
    }
    async setPromotionBudgetCaps(id, req) {
        return this.client.request('POST', `/api/v1/growth/promotions/${id}/budget-caps`, req);
    }
    async setPromotionBudgetCapsLegacy(req) {
        return this.client.request('POST', '/api/v1/growth/promotions/budget-caps', req);
    }
    // ── Subscriptions ──────────────────────────────────────────────────────
    async createSubscription(req) {
        return this.client.request('POST', '/api/v1/growth/subscriptions', req);
    }
    async listSubscriptions(query) {
        return this.client.request('GET', '/api/v1/growth/subscriptions');
    }
    async getSubscription(id) {
        return this.client.request('GET', `/api/v1/growth/subscriptions/${id}`);
    }
    async updateSubscription(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/subscriptions/${id}`, req);
    }
    async deleteSubscription(id) {
        return this.client.request('DELETE', `/api/v1/growth/subscriptions/${id}`);
    }
    // ── Forms & Surveys ────────────────────────────────────────────────────
    async createForm(req) {
        return this.client.request('POST', '/api/v1/growth/forms', req);
    }
    async listForms() {
        return this.client.request('GET', '/api/v1/growth/forms');
    }
    async getForm(id) {
        return this.client.request('GET', `/api/v1/growth/forms/${id}`);
    }
    async updateForm(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/forms/${id}`, req);
    }
    async deleteForm(id) {
        return this.client.request('DELETE', `/api/v1/growth/forms/${id}`);
    }
    async createSurvey(req) {
        return this.client.request('POST', '/api/v1/growth/surveys', req);
    }
    async listSurveys() {
        return this.client.request('GET', '/api/v1/growth/surveys');
    }
    async getSurvey(id) {
        return this.client.request('GET', `/api/v1/growth/surveys/${id}`);
    }
    async updateSurvey(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/surveys/${id}`, req);
    }
    async deleteSurvey(id) {
        return this.client.request('DELETE', `/api/v1/growth/surveys/${id}`);
    }
    async submitSurveyResponse(req) {
        return this.client.request('POST', '/api/v1/growth/surveys/submit', req);
    }
    // ── Referrals & Tickets & Reviews ──────────────────────────────────────
    async createReferral(req) {
        return this.client.request('POST', '/api/v1/growth/referrals', req);
    }
    async listReferrals() {
        return this.client.request('GET', '/api/v1/growth/referrals');
    }
    async getReferral(id) {
        return this.client.request('GET', `/api/v1/growth/referrals/${id}`);
    }
    async updateReferral(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/referrals/${id}`, req);
    }
    async deleteReferral(id) {
        return this.client.request('DELETE', `/api/v1/growth/referrals/${id}`);
    }
    async distributeEventTicket(req) {
        return this.client.request('POST', '/api/v1/growth/event-tickets', req);
    }
    async listEventTickets() {
        return this.client.request('GET', '/api/v1/growth/event-tickets');
    }
    async getEventTicket(id) {
        return this.client.request('GET', `/api/v1/growth/event-tickets/${id}`);
    }
    async updateEventTicket(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/event-tickets/${id}`, req);
    }
    async deleteEventTicket(id) {
        return this.client.request('DELETE', `/api/v1/growth/event-tickets/${id}`);
    }
    async scheduleReviewSolicitation(req) {
        return this.client.request('POST', '/api/v1/growth/review-solicitations', req);
    }
    async listReviewSolicitations() {
        return this.client.request('GET', '/api/v1/growth/review-solicitations');
    }
    async getReviewSolicitation(id) {
        return this.client.request('GET', `/api/v1/growth/review-solicitations/${id}`);
    }
    async updateReviewSolicitation(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/review-solicitations/${id}`, req);
    }
    async deleteReviewSolicitation(id) {
        return this.client.request('DELETE', `/api/v1/growth/review-solicitations/${id}`);
    }
    // ── Affiliates & Ledger ────────────────────────────────────────────────
    async createAffiliate(req) {
        return this.client.request('POST', '/api/v1/growth/affiliates', req);
    }
    async listAffiliates(query) {
        return this.client.request('GET', '/api/v1/growth/affiliates');
    }
    async getAffiliate(id) {
        return this.client.request('GET', `/api/v1/growth/affiliates/${id}`);
    }
    async updateAffiliate(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/affiliates/${id}`, req);
    }
    async deleteAffiliate(id) {
        return this.client.request('DELETE', `/api/v1/growth/affiliates/${id}`);
    }
    async trackAffiliateVisit(req) {
        return this.client.request('POST', '/api/v1/growth/affiliates/track', req);
    }
    async getAffiliatesLedger(query) {
        return this.client.request('GET', '/api/v1/growth/affiliates/ledger');
    }
    async getAffiliateLedger(id) {
        return this.client.request('GET', `/api/v1/growth/affiliates/${id}/ledger`);
    }
    async updateAffiliateLedgerLegacy(req) {
        return this.client.request('POST', '/api/v1/growth/affiliate-ledger', req);
    }
    // ── Churn Scores ───────────────────────────────────────────────────────
    async createChurnScore(req) {
        return this.client.request('POST', '/api/v1/growth/churn-scores', req);
    }
    async listChurnScores(query) {
        return this.client.request('GET', '/api/v1/growth/churn-scores');
    }
    async getChurnScore(id) {
        return this.client.request('GET', `/api/v1/growth/churn-scores/${id}`);
    }
    async updateChurnScore(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/churn-scores/${id}`, req);
    }
    async deleteChurnScore(id) {
        return this.client.request('DELETE', `/api/v1/growth/churn-scores/${id}`);
    }
    // ── Commissions ────────────────────────────────────────────────────────
    async createCommissionRule(req) {
        return this.client.request('POST', '/api/v1/growth/commissions', req);
    }
    async listCommissions() {
        return this.client.request('GET', '/api/v1/growth/commissions');
    }
    async getCommissionRule(id) {
        return this.client.request('GET', `/api/v1/growth/commissions/${id}`);
    }
    async updateCommissionRule(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/commissions/${id}`, req);
    }
    async deleteCommissionRule(id) {
        return this.client.request('DELETE', `/api/v1/growth/commissions/${id}`);
    }
    // ── Pricing Rules & Evaluation ─────────────────────────────────────────
    async evaluateCartPricing(req) {
        return this.client.request('POST', '/api/v1/growth/pricing/evaluate', req);
    }
    async listPricingRules() {
        return this.client.request('GET', '/api/v1/growth/pricing/rules');
    }
    async createPricingRule(req) {
        return this.client.request('POST', '/api/v1/growth/pricing/rules', req);
    }
    async getPricingRule(id) {
        return this.client.request('GET', `/api/v1/growth/pricing/rules/${id}`);
    }
    async updatePricingRule(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/pricing/rules/${id}`, req);
    }
    async deletePricingRule(id) {
        return this.client.request('DELETE', `/api/v1/growth/pricing/rules/${id}`);
    }
    async getDynamicPriceLegacy(query) {
        return this.client.request('GET', `/api/v1/growth/pricing/dynamic?sku=${encodeURIComponent(query.sku)}`);
    }
    // ── Recommendations (Cross-Sell) ───────────────────────────────────────
    async getCrossSellRecommendations(req) {
        return this.client.request('POST', '/api/v1/growth/recommendations/cross-sell', req);
    }
    async listCrossSellRules() {
        return this.client.request('GET', '/api/v1/growth/recommendations/cross-sell');
    }
    async createCrossSellRule(req) {
        return this.client.request('POST', '/api/v1/growth/recommendations/cross-sell/rules', req);
    }
    async getCrossSellRule(id) {
        return this.client.request('GET', `/api/v1/growth/recommendations/cross-sell/${id}`);
    }
    async updateCrossSellRule(id, req) {
        return this.client.request('PATCH', `/api/v1/growth/recommendations/cross-sell/${id}`, req);
    }
    async deleteCrossSellRule(id) {
        return this.client.request('DELETE', `/api/v1/growth/recommendations/cross-sell/${id}`);
    }
}
exports.GrowthClient = GrowthClient;
