import { FabricApiClient } from './api';

export interface B2BOrder {
  id: string;
  buyer_id: string;
  supplier_id?: string;
  status: string;
  currency: string;
  subtotal: number;
  tax_amount: number;
  total_amount: number;
  line_items: Array<{
    sku: string;
    name: string;
    quantity: number;
    unit_price: number;
    line_total: number;
  }>;
  created_at: string;
}

export interface Quote {
  id: string;
  rfq_id?: string;
  supplier_id: string;
  buyer_id: string;
  status: string;
  total_amount: number;
  items: any[];
  valid_until: string;
  created_at: string;
}

export interface InventoryItem {
  id: string;
  sku: string;
  warehouse_id: string;
  quantity_on_hand: number;
  reserved_quantity: number;
  safety_stock: number;
  reorder_point: number;
  unit_cost: number;
  status: string;
}

export interface TransactionRecord {
  id: string;
  order_id: string;
  amount: number;
  currency: string;
  transaction_type: string;
  status: string;
  created_at: string;
}

export class CommerceClient {
  constructor(private client: FabricApiClient) {}

  // ── RFQ & Quotes ────────────────────────────────────────────────────────
  async listQuotes(query?: { status?: string; page?: number; limit?: number }): Promise<{ items: Quote[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.status) q.set('status', query.status);
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/commerce/quotes${qs}`);
  }

  async getQuote(id: string): Promise<Quote> {
    return this.client.request('GET', `/api/v1/commerce/quotes/${id}`);
  }

  async updateQuote(id: string, req: { status?: string; total_amount?: number; notes?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/commerce/quotes/${id}`, req);
  }

  async deleteQuote(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/quotes/${id}`);
  }

  async rejectQuote(id: string): Promise<any> {
    return this.client.request('POST', `/api/v1/commerce/quotes/${id}/reject`, {});
  }

  async negotiateQuote(id: string, req: { counter_price: number; reason: string }): Promise<any> {
    return this.client.request('POST', `/api/v1/commerce/quotes/${id}/negotiate`, req);
  }

  // ── Orders ─────────────────────────────────────────────────────────────
  async createOrder(req: {
    buyer_id: string;
    supplier_id?: string;
    currency?: string;
    line_items: Array<{ sku: string; name: string; quantity: number; unit_price: number; line_total: number; tax_rate?: number }>;
    metadata?: Record<string, any>;
  }): Promise<B2BOrder> {
    return this.client.request('POST', '/api/v1/commerce/orders', req);
  }

  async listOrders(query?: { status?: string; buyer_id?: string; page?: number; limit?: number }): Promise<{ items: B2BOrder[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.status) q.set('status', query.status);
    if (query?.buyer_id) q.set('buyer_id', query.buyer_id);
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/commerce/orders${qs}`);
  }

  async getOrder(id: string): Promise<B2BOrder> {
    return this.client.request('GET', `/api/v1/commerce/orders/${id}`);
  }

  async updateOrder(id: string, req: { status?: string; metadata?: Record<string, any> }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/commerce/orders/${id}`, req);
  }

  async cancelOrder(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/orders/${id}`);
  }

  async createReplenishment(req: { buyer_id: string; product_id: string; quantity: number; frequency_days: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/orders/replenishments', req);
  }

  async listReplenishments(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/commerce/orders/replenishments');
  }

  async getReplenishment(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/orders/replenishments/${id}`);
  }

  async deleteReplenishment(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/orders/replenishments/${id}`);
  }

  async sendApprovalNudge(req: { order_id: string; approver_role?: string; urgent?: boolean; notes?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/orders/approval-nudges', req);
  }

  async queryOrderHistory(req: { entity_id?: string; limit?: number }): Promise<{ items: any[]; total: number }> {
    return this.client.request('POST', '/api/v1/commerce/orders/history', req);
  }

  async listOrderHistory(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/commerce/orders/history');
  }

  async getOrderAuditHistory(id: string): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', `/api/v1/commerce/orders/${id}/history`);
  }

  async traceOrderLifecycle(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/orders/${id}/trace`);
  }

  // ── Inventory ──────────────────────────────────────────────────────────
  async createInventoryItem(req: {
    sku: string;
    warehouse_id: string;
    quantity_on_hand: number;
    unit_cost: number;
    safety_stock?: number;
    reorder_point?: number;
  }): Promise<InventoryItem> {
    return this.client.request('POST', '/api/v1/commerce/inventory', req);
  }

  async listInventoryItems(query?: { sku?: string; page?: number; limit?: number }): Promise<{ items: InventoryItem[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.sku) q.set('sku', query.sku);
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/commerce/inventory${qs}`);
  }

  async getInventoryItem(id: string): Promise<InventoryItem> {
    return this.client.request('GET', `/api/v1/commerce/inventory/${id}`);
  }

  async updateInventoryItem(id: string, req: { quantity_on_hand?: number; reserved_quantity?: number; status?: string }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/commerce/inventory/${id}`, req);
  }

  async deleteInventoryItem(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/inventory/${id}`);
  }

  async queryInventoryHistory(req: { entity_id?: string; limit?: number }): Promise<{ items: any[]; total: number }> {
    return this.client.request('POST', '/api/v1/commerce/inventory/history', req);
  }

  async listInventoryHistory(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/commerce/inventory/history');
  }

  async forecastInventoryNeeds(): Promise<any> {
    return this.client.request('GET', '/api/v1/commerce/inventory/forecast');
  }

  // ── Transactions ───────────────────────────────────────────────────────
  async recordTransaction(req: {
    order_id: string;
    amount: number;
    currency?: string;
    transaction_type: string;
    payment_method: string;
    gateway_reference?: string;
  }): Promise<TransactionRecord> {
    return this.client.request('POST', '/api/v1/commerce/transactions', req);
  }

  async listTransactions(query?: { page?: number; limit?: number }): Promise<{ items: TransactionRecord[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/commerce/transactions${qs}`);
  }

  async getTransaction(id: string): Promise<TransactionRecord> {
    return this.client.request('GET', `/api/v1/commerce/transactions/${id}`);
  }

  async reverseTransaction(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/transactions/${id}`);
  }

  async getTransactionHistory(id: string): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', `/api/v1/commerce/transactions/${id}/history`);
  }

  // ── Sagas & Tax ────────────────────────────────────────────────────────
  async startCheckoutSaga(req: { order_id: string; buyer_id: string; reserve_stock: boolean; apply_tax: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/sagas/checkout', req);
  }

  async getCheckoutSagaStatus(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/sagas/checkout/${id}`);
  }

  async abortCheckoutSaga(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/sagas/checkout/${id}`);
  }

  async calculateTax(req: { jurisdiction: string; subtotal: number; category: string; customer_vat_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/tax/calculate', req);
  }

  async createTaxRule(req: { jurisdiction: string; category: string; rate_pct: number; is_active?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/tax/rules', req);
  }

  async listTaxRules(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/commerce/tax/rules');
  }

  async getTaxRule(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/tax/rules/${id}`);
  }

  async updateTaxRule(id: string, req: { rate_pct?: number; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/commerce/tax/rules/${id}`, req);
  }

  async deleteTaxRule(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/commerce/tax/rules/${id}`);
  }

  // ── Finance, Ledger & Blanket POs ──────────────────────────────────────
  async createLedgerEntry(req: {
    account_code: string;
    entry_type: 'debit' | 'credit';
    amount: number;
    currency?: string;
    reference_type: string;
    reference_id: string;
    notes?: string;
  }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/finance/ledger/entry', req);
  }

  async listLedgerEntries(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/commerce/finance/ledger/entries');
  }

  async getLedgerEntry(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/finance/ledger/entries/${id}`);
  }

  async getBillingUsage(tenantId: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/billing/usage/${tenantId}`);
  }

  async getContractPrice(query?: { buyer_id?: string; sku?: string }): Promise<any> {
    const q = new URLSearchParams();
    if (query?.buyer_id) q.set('buyer_id', query.buyer_id);
    if (query?.sku) q.set('sku', query.sku);
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/commerce/contracts/price${qs}`);
  }

  async createBlanketOrder(req: { buyer_id: string; total_committed_amount: number; start_date: string; end_date: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/blanket-orders', req);
  }

  async drawdownBlanketOrder(id: string, req: { drawdown_amount: number; order_reference: string; notes?: string }): Promise<any> {
    return this.client.request('POST', `/api/v1/commerce/blanket-orders/${id}/drawdown`, req);
  }

  async getCreditTerms(buyerId: string): Promise<any> {
    return this.client.request('GET', `/api/v1/commerce/credit-terms/${buyerId}`);
  }

  async adjustCreditTerms(req: { buyer_id: string; credit_limit?: number; payment_terms_days?: number; status?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/commerce/credit-terms', req);
  }
}
