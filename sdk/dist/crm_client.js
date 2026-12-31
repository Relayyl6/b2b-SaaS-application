"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.CrmClient = void 0;
class CrmClient {
    constructor(client) {
        this.client = client;
    }
    // ── Leads ────────────────────────────────────────────────────────────────
    async createLead(req) {
        return this.client.request('POST', '/api/v1/crm/leads', req);
    }
    async listLeads(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        if (query?.status)
            q.set('status', query.status);
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/leads${qs}`);
    }
    async getLead(id) {
        return this.client.request('GET', `/api/v1/crm/leads/${id}`);
    }
    async updateLead(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/leads/${id}`, req);
    }
    async deleteLead(id) {
        return this.client.request('DELETE', `/api/v1/crm/leads/${id}`);
    }
    async scoreLead(id, req) {
        return this.client.request('POST', `/api/v1/crm/leads/${id}/score`, req || {});
    }
    async calculateLeadScore(req) {
        return this.client.request('POST', '/api/v1/crm/lead/calculate-score', req);
    }
    // ── Accounts ─────────────────────────────────────────────────────────────
    async createAccount(req) {
        return this.client.request('POST', '/api/v1/crm/accounts', req);
    }
    async listAccounts(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/accounts${qs}`);
    }
    async getAccount(id) {
        return this.client.request('GET', `/api/v1/crm/accounts/${id}`);
    }
    async updateAccount(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/accounts/${id}`, req);
    }
    async deleteAccount(id) {
        return this.client.request('DELETE', `/api/v1/crm/accounts/${id}`);
    }
    async updateAccountPreferences(id, req) {
        return this.client.request('PUT', `/api/v1/crm/accounts/${id}/preferences`, req);
    }
    async getAccountHierarchy(id) {
        return this.client.request('GET', `/api/v1/crm/accounts/${id}/hierarchy`);
    }
    async getAccountHierarchySpend(id) {
        return this.client.request('GET', `/api/v1/crm/accounts/${id}/hierarchy-spend`);
    }
    async getAccountFeed(id) {
        return this.client.request('GET', `/api/v1/crm/accounts/${id}/feed`);
    }
    // ── Net Terms ────────────────────────────────────────────────────────────
    async createNetTerms(req) {
        return this.client.request('POST', '/api/v1/crm/net-terms', req);
    }
    async listNetTerms(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/net-terms${qs}`);
    }
    async getNetTerms(id) {
        return this.client.request('GET', `/api/v1/crm/net-terms/${id}`);
    }
    async updateNetTerms(id, req) {
        return this.client.request('PUT', `/api/v1/crm/net-terms/${id}`, req);
    }
    async deleteNetTerms(id) {
        return this.client.request('DELETE', `/api/v1/crm/net-terms/${id}`);
    }
    async adjustNetTerms(req) {
        return this.client.request('POST', '/api/v1/crm/net-terms/adjust', req);
    }
    // ── Wallets ──────────────────────────────────────────────────────────────
    async createWallet(req) {
        return this.client.request('POST', '/api/v1/crm/wallets', req);
    }
    async listWallets(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/wallets${qs}`);
    }
    async getWallet(id) {
        return this.client.request('GET', `/api/v1/crm/wallets/${id}`);
    }
    async updateWallet(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/wallets/${id}`, req);
    }
    async deleteWallet(id) {
        return this.client.request('DELETE', `/api/v1/crm/wallets/${id}`);
    }
    async issueWalletCredit(req) {
        return this.client.request('POST', '/api/v1/crm/wallet/credit', req);
    }
    // ── Contract Alerts ──────────────────────────────────────────────────────
    async createContractAlert(req) {
        return this.client.request('POST', '/api/v1/crm/contracts/alerts', req);
    }
    async setupContractAlert(req) {
        return this.createContractAlert(req);
    }
    async listContractAlerts(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/contracts/alerts${qs}`);
    }
    async getContractAlert(id) {
        return this.client.request('GET', `/api/v1/crm/contracts/alerts/${id}`);
    }
    async updateContractAlert(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/contracts/alerts/${id}`, req);
    }
    async deleteContractAlert(id) {
        return this.client.request('DELETE', `/api/v1/crm/contracts/alerts/${id}`);
    }
    // ── Sync ─────────────────────────────────────────────────────────────────
    async triggerSync(req) {
        return this.client.request('POST', '/api/v1/crm/sync/trigger', req);
    }
    async getSyncStatus() {
        return this.client.request('GET', '/api/v1/crm/sync/status');
    }
    async listSyncHistory(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/sync/history${qs}`);
    }
    async getSyncHistoryEntry(id) {
        return this.client.request('GET', `/api/v1/crm/sync/history/${id}`);
    }
    async deleteSyncHistoryEntry(id) {
        return this.client.request('DELETE', `/api/v1/crm/sync/history/${id}`);
    }
    // ── CSAT ─────────────────────────────────────────────────────────────────
    async analyzeCsat(req) {
        return this.client.request('POST', '/api/v1/crm/csat/analyze', req);
    }
    async listCsatResults(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/csat/results${qs}`);
    }
    async getCsatResult(id) {
        return this.client.request('GET', `/api/v1/crm/csat/results/${id}`);
    }
    async deleteCsatResult(id) {
        return this.client.request('DELETE', `/api/v1/crm/csat/results/${id}`);
    }
    // ── Churn ────────────────────────────────────────────────────────────────
    async predictChurn(req) {
        return this.client.request('POST', '/api/v1/crm/churn/predict', req);
    }
    async listChurnPredictions(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/churn/predictions${qs}`);
    }
    async getChurnPrediction(id) {
        return this.client.request('GET', `/api/v1/crm/churn/predictions/${id}`);
    }
    async deleteChurnPrediction(id) {
        return this.client.request('DELETE', `/api/v1/crm/churn/predictions/${id}`);
    }
    // ── ABM ──────────────────────────────────────────────────────────────────
    async getAbmEngagement() {
        return this.client.request('GET', '/api/v1/crm/abm/engagement');
    }
    async createAbmCampaign(req) {
        return this.client.request('POST', '/api/v1/crm/abm/campaigns', req);
    }
    async listAbmCampaigns(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/abm/campaigns${qs}`);
    }
    async getAbmCampaign(id) {
        return this.client.request('GET', `/api/v1/crm/abm/campaigns/${id}`);
    }
    async updateAbmCampaign(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/abm/campaigns/${id}`, req);
    }
    async deleteAbmCampaign(id) {
        return this.client.request('DELETE', `/api/v1/crm/abm/campaigns/${id}`);
    }
    // ── Cart Recovery ────────────────────────────────────────────────────────
    async triggerCartRecovery(req) {
        return this.client.request('POST', '/api/v1/crm/cart/recover', req);
    }
    async listCartRecoveryJobs(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/cart/recovery-jobs${qs}`);
    }
    async getCartRecoveryJob(id) {
        return this.client.request('GET', `/api/v1/crm/cart/recovery-jobs/${id}`);
    }
    async deleteCartRecoveryJob(id) {
        return this.client.request('DELETE', `/api/v1/crm/cart/recovery-jobs/${id}`);
    }
    // ── Rep Actions ──────────────────────────────────────────────────────────
    async listRepNextActions(query) {
        const q = new URLSearchParams();
        if (query?.rep_id)
            q.set('rep_id', query.rep_id);
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/crm/reps/next-actions${qs}`);
    }
    async createRepAction(req) {
        return this.client.request('POST', '/api/v1/crm/reps/actions', req);
    }
    async listRepActions(query) {
        return this.listRepNextActions(query);
    }
    async getRepAction(id) {
        return this.client.request('GET', `/api/v1/crm/reps/actions/${id}`);
    }
    async updateRepAction(id, req) {
        return this.client.request('PATCH', `/api/v1/crm/reps/actions/${id}`, req);
    }
    async deleteRepAction(id) {
        return this.client.request('DELETE', `/api/v1/crm/reps/actions/${id}`);
    }
}
exports.CrmClient = CrmClient;
