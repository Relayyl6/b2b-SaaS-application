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

export class GrowthClient {
  constructor(private client: FabricApiClient) {}

  // ── Campaigns ──────────────────────────────────────────────────────────
  async createCampaign(req: { name: string; type: string; target_segment_id?: string; budget: number; scheduled_start?: string }): Promise<Campaign> {
    return this.client.request('POST', '/api/v1/growth/campaigns', req);
  }

  async listCampaigns(query?: { status?: string; page?: number; limit?: number }): Promise<{ items: Campaign[]; total: number; page: number; limit: number }> {
    const q = new URLSearchParams();
    if (query?.status) q.set('status', query.status);
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/growth/campaigns${qs}`);
  }

  async getCampaign(id: string): Promise<Campaign> {
    return this.client.request('GET', `/api/v1/growth/campaigns/${id}`);
  }

  async updateCampaign(id: string, req: { name?: string; budget?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/campaigns/${id}`, req);
  }

  async deleteCampaign(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/campaigns/${id}`);
  }

  async launchCampaign(id: string, req?: { dry_run?: boolean; throttle_rate_per_sec?: number }): Promise<any> {
    return this.client.request('POST', `/api/v1/growth/campaigns/${id}/launch`, req || {});
  }

  async triggerCartRecovery(id: string, req: { cart_id: string; customer_email?: string; buyer_id?: string; discount_code?: string }): Promise<any> {
    return this.client.request('POST', `/api/v1/growth/campaigns/${id}/abandoned-cart`, req);
  }

  async generateCampaignCopy(id: string, req: { prompt?: string; topic?: string; tone?: string }): Promise<any> {
    return this.client.request('POST', `/api/v1/growth/campaigns/${id}/generate-copy`, req);
  }

  async launchCampaignLegacy(req: { campaign_id: string; dry_run?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/campaigns/launch', req);
  }

  async triggerCartRecoveryLegacy(req: { cart_id: string; buyer_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/campaigns/abandoned-cart', req);
  }

  async generateCampaignCopyLegacy(req: { topic: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/campaigns/generate-copy', req);
  }

  // ── Loyalty Tiers ──────────────────────────────────────────────────────
  async createLoyaltyTier(req: { name: string; min_points: number; multiplier: number; benefits?: string[]; perks?: string[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/loyalty/tiers', req);
  }

  async listLoyaltyTiers(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/loyalty/tiers');
  }

  async getLoyaltyTier(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/loyalty/tiers/${id}`);
  }

  async updateLoyaltyTier(id: string, req: { name?: string; min_points?: number; multiplier?: number; benefits?: string[] }): Promise<any> {
    return this.client.request('PUT', `/api/v1/growth/loyalty/tiers/${id}`, req);
  }

  async deleteLoyaltyTier(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/loyalty/tiers/${id}`);
  }

  // ── Promotions ─────────────────────────────────────────────────────────
  async createPromotion(req: { code: string; discount_type: string; value: number; budget_cap?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/promotions', req);
  }

  async listPromotions(query?: { active_only?: boolean }): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/promotions');
  }

  async getPromotion(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/promotions/${id}`);
  }

  async updatePromotion(id: string, req: { budget_cap?: number; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/promotions/${id}`, req);
  }

  async deletePromotion(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/promotions/${id}`);
  }

  async validateGeoPromotion(req: { promo_code: string; country_code: string; postal_code?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/promotions/geo-validate', req);
  }

  async setPromotionBudgetCaps(id: string, req: { max_budget: number; alert_threshold_pct?: number }): Promise<any> {
    return this.client.request('POST', `/api/v1/growth/promotions/${id}/budget-caps`, req);
  }

  async setPromotionBudgetCapsLegacy(req: { promotion_id: string; max_budget: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/promotions/budget-caps', req);
  }

  // ── Subscriptions ──────────────────────────────────────────────────────
  async createSubscription(req: { account_id: string; plan_id: string; billing_interval?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/subscriptions', req);
  }

  async listSubscriptions(query?: { status?: string }): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/subscriptions');
  }

  async getSubscription(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/subscriptions/${id}`);
  }

  async updateSubscription(id: string, req: { plan_id?: string; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/subscriptions/${id}`, req);
  }

  async deleteSubscription(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/subscriptions/${id}`);
  }

  // ── Forms & Surveys ────────────────────────────────────────────────────
  async createForm(req: { title: string; description?: string; fields?: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/forms', req);
  }

  async listForms(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/forms');
  }

  async getForm(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/forms/${id}`);
  }

  async updateForm(id: string, req: { title?: string; description?: string; fields?: any[] }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/forms/${id}`, req);
  }

  async deleteForm(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/forms/${id}`);
  }

  async createSurvey(req: { title: string; survey_type?: string; questions?: any[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/surveys', req);
  }

  async listSurveys(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/surveys');
  }

  async getSurvey(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/surveys/${id}`);
  }

  async updateSurvey(id: string, req: { title?: string; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/surveys/${id}`, req);
  }

  async deleteSurvey(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/surveys/${id}`);
  }

  async submitSurveyResponse(req: { survey_id: string; respondent_id?: string; score?: number; feedback?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/surveys/submit', req);
  }

  // ── Referrals & Tickets & Reviews ──────────────────────────────────────
  async createReferral(req: { referrer_id: string; referred_email?: string; referral_code?: string; reward_amount?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/referrals', req);
  }

  async listReferrals(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/referrals');
  }

  async getReferral(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/referrals/${id}`);
  }

  async updateReferral(id: string, req: { status?: string; reward_amount?: number }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/referrals/${id}`, req);
  }

  async deleteReferral(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/referrals/${id}`);
  }

  async distributeEventTicket(req: { event_name: string; attendee_name: string; attendee_email: string; tier?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/event-tickets', req);
  }

  async listEventTickets(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/event-tickets');
  }

  async getEventTicket(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/event-tickets/${id}`);
  }

  async updateEventTicket(id: string, req: { status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/event-tickets/${id}`, req);
  }

  async deleteEventTicket(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/event-tickets/${id}`);
  }

  async scheduleReviewSolicitation(req: { customer_id: string; order_id: string; scheduled_at?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/review-solicitations', req);
  }

  async listReviewSolicitations(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/review-solicitations');
  }

  async getReviewSolicitation(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/review-solicitations/${id}`);
  }

  async updateReviewSolicitation(id: string, req: { status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/review-solicitations/${id}`, req);
  }

  async deleteReviewSolicitation(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/review-solicitations/${id}`);
  }

  // ── Affiliates & Ledger ────────────────────────────────────────────────
  async createAffiliate(req: { name: string; contact_email: string; commission_rate_pct?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/affiliates', req);
  }

  async listAffiliates(query?: { status?: string }): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/affiliates');
  }

  async getAffiliate(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/affiliates/${id}`);
  }

  async updateAffiliate(id: string, req: { commission_rate_pct?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/affiliates/${id}`, req);
  }

  async deleteAffiliate(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/affiliates/${id}`);
  }

  async trackAffiliateVisit(req: { affiliate_code: string; session_id: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/affiliates/track', req);
  }

  async getAffiliatesLedger(query?: { status?: string }): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/affiliates/ledger');
  }

  async getAffiliateLedger(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/affiliates/${id}/ledger`);
  }

  async updateAffiliateLedgerLegacy(req: { affiliate_id: string; amount: number; type: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/affiliate-ledger', req);
  }

  // ── Churn Scores ───────────────────────────────────────────────────────
  async createChurnScore(req: { account_id: string; churn_score: number; risk_factors?: string[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/churn-scores', req);
  }

  async listChurnScores(query?: { threshold?: number }): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/churn-scores');
  }

  async getChurnScore(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/churn-scores/${id}`);
  }

  async updateChurnScore(id: string, req: { churn_score?: number; intervention_status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/churn-scores/${id}`, req);
  }

  async deleteChurnScore(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/churn-scores/${id}`);
  }

  // ── Commissions ────────────────────────────────────────────────────────
  async createCommissionRule(req: { role: string; base_rate_pct: number; accelerator_rate_pct?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/commissions', req);
  }

  async listCommissions(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/commissions');
  }

  async getCommissionRule(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/commissions/${id}`);
  }

  async updateCommissionRule(id: string, req: { base_rate_pct?: number; accelerator_rate_pct?: number }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/commissions/${id}`, req);
  }

  async deleteCommissionRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/commissions/${id}`);
  }

  // ── Pricing Rules & Evaluation ─────────────────────────────────────────
  async evaluateCartPricing(req: { cart_items: Array<{ sku: string; quantity: number; unit_price: number }>; buyer_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/pricing/evaluate', req);
  }

  async listPricingRules(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/pricing/rules');
  }

  async createPricingRule(req: { name: string; discount_pct: number; min_quantity?: number; target_skus?: string[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/pricing/rules', req);
  }

  async getPricingRule(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/pricing/rules/${id}`);
  }

  async updatePricingRule(id: string, req: { discount_pct?: number; min_quantity?: number; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/pricing/rules/${id}`, req);
  }

  async deletePricingRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/pricing/rules/${id}`);
  }

  async getDynamicPriceLegacy(query: { sku: string }): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/pricing/dynamic?sku=${encodeURIComponent(query.sku)}`);
  }

  // ── Recommendations (Cross-Sell) ───────────────────────────────────────
  async getCrossSellRecommendations(req: { cart_skus: string[]; limit?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/recommendations/cross-sell', req);
  }

  async listCrossSellRules(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/growth/recommendations/cross-sell');
  }

  async createCrossSellRule(req: { primary_sku: string; recommended_sku: string; affinity_score?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/growth/recommendations/cross-sell/rules', req);
  }

  async getCrossSellRule(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/growth/recommendations/cross-sell/${id}`);
  }

  async updateCrossSellRule(id: string, req: { affinity_score?: number; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/growth/recommendations/cross-sell/${id}`, req);
  }

  async deleteCrossSellRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/growth/recommendations/cross-sell/${id}`);
  }
}
