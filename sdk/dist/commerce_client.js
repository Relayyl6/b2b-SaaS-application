"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.CommerceClient = void 0;
class CommerceClient {
    constructor(client) {
        this.client = client;
    }
    // ── RFQ & Quotes ────────────────────────────────────────────────────────
    async listQuotes(query) {
        const q = new URLSearchParams();
        if (query?.status)
            q.set('status', query.status);
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/commerce/quotes${qs}`);
    }
    async getQuote(id) {
        return this.client.request('GET', `/api/v1/commerce/quotes/${id}`);
    }
    async updateQuote(id, req) {
        return this.client.request('PATCH', `/api/v1/commerce/quotes/${id}`, req);
    }
    async deleteQuote(id) {
        return this.client.request('DELETE', `/api/v1/commerce/quotes/${id}`);
    }
    async rejectQuote(id) {
        return this.client.request('POST', `/api/v1/commerce/quotes/${id}/reject`, {});
    }
    async negotiateQuote(id, req) {
        return this.client.request('POST', `/api/v1/commerce/quotes/${id}/negotiate`, req);
    }
    // ── Orders ─────────────────────────────────────────────────────────────
    async createOrder(req) {
        return this.client.request('POST', '/api/v1/commerce/orders', req);
    }
    async listOrders(query) {
        const q = new URLSearchParams();
        if (query?.status)
            q.set('status', query.status);
        if (query?.buyer_id)
            q.set('buyer_id', query.buyer_id);
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/commerce/orders${qs}`);
    }
    async getOrder(id) {
        return this.client.request('GET', `/api/v1/commerce/orders/${id}`);
    }
    async updateOrder(id, req) {
        return this.client.request('PATCH', `/api/v1/commerce/orders/${id}`, req);
    }
    async cancelOrder(id) {
        return this.client.request('DELETE', `/api/v1/commerce/orders/${id}`);
    }
    async createReplenishment(req) {
        return this.client.request('POST', '/api/v1/commerce/orders/replenishments', req);
    }
    async listReplenishments() {
        return this.client.request('GET', '/api/v1/commerce/orders/replenishments');
    }
    async getReplenishment(id) {
        return this.client.request('GET', `/api/v1/commerce/orders/replenishments/${id}`);
    }
    async deleteReplenishment(id) {
        return this.client.request('DELETE', `/api/v1/commerce/orders/replenishments/${id}`);
    }
    async sendApprovalNudge(req) {
        return this.client.request('POST', '/api/v1/commerce/orders/approval-nudges', req);
    }
    async queryOrderHistory(req) {
        return this.client.request('POST', '/api/v1/commerce/orders/history', req);
    }
    async listOrderHistory() {
        return this.client.request('GET', '/api/v1/commerce/orders/history');
    }
    async getOrderAuditHistory(id) {
        return this.client.request('GET', `/api/v1/commerce/orders/${id}/history`);
    }
    async traceOrderLifecycle(id) {
        return this.client.request('GET', `/api/v1/commerce/orders/${id}/trace`);
    }
    // ── Inventory ──────────────────────────────────────────────────────────
    async createInventoryItem(req) {
        return this.client.request('POST', '/api/v1/commerce/inventory', req);
    }
    async listInventoryItems(query) {
        const q = new URLSearchParams();
        if (query?.sku)
            q.set('sku', query.sku);
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/commerce/inventory${qs}`);
    }
    async getInventoryItem(id) {
        return this.client.request('GET', `/api/v1/commerce/inventory/${id}`);
    }
    async updateInventoryItem(id, req) {
        return this.client.request('PATCH', `/api/v1/commerce/inventory/${id}`, req);
    }
    async deleteInventoryItem(id) {
        return this.client.request('DELETE', `/api/v1/commerce/inventory/${id}`);
    }
    async queryInventoryHistory(req) {
        return this.client.request('POST', '/api/v1/commerce/inventory/history', req);
    }
    async listInventoryHistory() {
        return this.client.request('GET', '/api/v1/commerce/inventory/history');
    }
    async forecastInventoryNeeds() {
        return this.client.request('GET', '/api/v1/commerce/inventory/forecast');
    }
    // ── Transactions ───────────────────────────────────────────────────────
    async recordTransaction(req) {
        return this.client.request('POST', '/api/v1/commerce/transactions', req);
    }
    async listTransactions(query) {
        const q = new URLSearchParams();
        if (query?.page)
            q.set('page', query.page.toString());
        if (query?.limit)
            q.set('limit', query.limit.toString());
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/commerce/transactions${qs}`);
    }
    async getTransaction(id) {
        return this.client.request('GET', `/api/v1/commerce/transactions/${id}`);
    }
    async reverseTransaction(id) {
        return this.client.request('DELETE', `/api/v1/commerce/transactions/${id}`);
    }
    async getTransactionHistory(id) {
        return this.client.request('GET', `/api/v1/commerce/transactions/${id}/history`);
    }
    // ── Sagas & Tax ────────────────────────────────────────────────────────
    async startCheckoutSaga(req) {
        return this.client.request('POST', '/api/v1/commerce/sagas/checkout', req);
    }
    async getCheckoutSagaStatus(id) {
        return this.client.request('GET', `/api/v1/commerce/sagas/checkout/${id}`);
    }
    async abortCheckoutSaga(id) {
        return this.client.request('DELETE', `/api/v1/commerce/sagas/checkout/${id}`);
    }
    async calculateTax(req) {
        return this.client.request('POST', '/api/v1/commerce/tax/calculate', req);
    }
    async createTaxRule(req) {
        return this.client.request('POST', '/api/v1/commerce/tax/rules', req);
    }
    async listTaxRules() {
        return this.client.request('GET', '/api/v1/commerce/tax/rules');
    }
    async getTaxRule(id) {
        return this.client.request('GET', `/api/v1/commerce/tax/rules/${id}`);
    }
    async updateTaxRule(id, req) {
        return this.client.request('PATCH', `/api/v1/commerce/tax/rules/${id}`, req);
    }
    async deleteTaxRule(id) {
        return this.client.request('DELETE', `/api/v1/commerce/tax/rules/${id}`);
    }
    // ── Finance, Ledger & Blanket POs ──────────────────────────────────────
    async createLedgerEntry(req) {
        return this.client.request('POST', '/api/v1/commerce/finance/ledger/entry', req);
    }
    async listLedgerEntries() {
        return this.client.request('GET', '/api/v1/commerce/finance/ledger/entries');
    }
    async getLedgerEntry(id) {
        return this.client.request('GET', `/api/v1/commerce/finance/ledger/entries/${id}`);
    }
    async getBillingUsage(tenantId) {
        return this.client.request('GET', `/api/v1/commerce/billing/usage/${tenantId}`);
    }
    async getContractPrice(query) {
        const q = new URLSearchParams();
        if (query?.buyer_id)
            q.set('buyer_id', query.buyer_id);
        if (query?.sku)
            q.set('sku', query.sku);
        const qs = q.toString() ? `?${q.toString()}` : '';
        return this.client.request('GET', `/api/v1/commerce/contracts/price${qs}`);
    }
    async createBlanketOrder(req) {
        return this.client.request('POST', '/api/v1/commerce/blanket-orders', req);
    }
    async drawdownBlanketOrder(id, req) {
        return this.client.request('POST', `/api/v1/commerce/blanket-orders/${id}/drawdown`, req);
    }
    async getCreditTerms(buyerId) {
        return this.client.request('GET', `/api/v1/commerce/credit-terms/${buyerId}`);
    }
    async adjustCreditTerms(req) {
        return this.client.request('POST', '/api/v1/commerce/credit-terms', req);
    }
}
exports.CommerceClient = CommerceClient;
