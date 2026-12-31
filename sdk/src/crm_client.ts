import { FabricApiClient } from './api';

export interface Lead {
  id: string;
  email: string;
  company?: string;
  source: string;
  status: string;
  score?: number;
  metadata?: Record<string, any>;
  created_at: string;
}

export interface Account {
  id: string;
  name: string;
  industry?: string;
  domain?: string;
  parent_id?: string;
  status: string;
  preferences?: Record<string, any>;
  metadata?: Record<string, any>;
  created_at: string;
}

export interface NetTerms {
  id: string;
  account_id: string;
  credit_limit: number;
  term_days: number;
  grace_period_days: number;
  status: string;
  created_at: string;
}

export interface Wallet {
  id: string;
  account_id: string;
  currency: string;
  balance: number;
  credit_limit: number;
  status: string;
  created_at: string;
}

export interface ContractAlert {
  id: string;
  contract_id: string;
  alert_type: string;
  threshold_value: number;
  notify_emails?: string[];
  is_active: boolean;
  created_at: string;
}

export interface CrmSyncJob {
  id: string;
  provider: string;
  sync_type: string;
  status: string;
  records_processed: number;
  created_at: string;
}

export interface CsatResult {
  id: string;
  account_id: string;
  survey_type: string;
  score: number;
  feedback_text?: string;
  sentiment?: string;
  created_at: string;
}

export interface ChurnPrediction {
  id: string;
  account_id: string;
  churn_probability: number;
  risk_level: string;
  risk_factors?: string[];
  recommended_actions?: string[];
  created_at: string;
}

export interface AbmCampaign {
  id: string;
  name: string;
  tier: string;
  target_accounts: string[];
  budget: number;
  channels: string[];
  status: string;
  created_at: string;
}

export interface CartRecoveryJob {
  id: string;
  cart_id: string;
  customer_email: string;
  recovery_channel: string;
  discount_code?: string;
  status: string;
  created_at: string;
}

export interface RepAction {
  id: string;
  rep_id: string;
  account_id: string;
  action_type: string;
  priority: string;
  status: string;
  due_date?: string;
  notes?: string;
  created_at: string;
}

export class CrmClient {
  constructor(private client: FabricApiClient) {}

  // ── Leads ────────────────────────────────────────────────────────────────
  async createLead(req: { email: string; company?: string; source?: string; metadata?: any }): Promise<Lead> {
    return this.client.request('POST', '/api/v1/crm/leads', req);
  }

  async listLeads(query?: { page?: number; limit?: number; status?: string }): Promise<{ items: Lead[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    if (query?.status) q.set('status', query.status);
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/leads${qs}`);
  }

  async getLead(id: string): Promise<Lead> {
    return this.client.request('GET', `/api/v1/crm/leads/${id}`);
  }

  async updateLead(id: string, req: { email?: string; company?: string; status?: string; score?: number }): Promise<Lead> {
    return this.client.request('PATCH', `/api/v1/crm/leads/${id}`, req);
  }

  async deleteLead(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/leads/${id}`);
  }

  async scoreLead(id: string, req?: any): Promise<{ lead_id: string; score: number; rank: string; recommendation: string }> {
    return this.client.request('POST', `/api/v1/crm/leads/${id}/score`, req || {});
  }

  async calculateLeadScore(req: { engagement_score?: number; company_size?: number; budget?: number }): Promise<{ score: number; status: string }> {
    return this.client.request('POST', '/api/v1/crm/lead/calculate-score', req);
  }

  // ── Accounts ─────────────────────────────────────────────────────────────
  async createAccount(req: { name: string; industry?: string; domain?: string; parent_id?: string; preferences?: any }): Promise<Account> {
    return this.client.request('POST', '/api/v1/crm/accounts', req);
  }

  async listAccounts(query?: { page?: number; limit?: number }): Promise<{ items: Account[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/accounts${qs}`);
  }

  async getAccount(id: string): Promise<Account> {
    return this.client.request('GET', `/api/v1/crm/accounts/${id}`);
  }

  async updateAccount(id: string, req: { name?: string; industry?: string; status?: string; parent_id?: string }): Promise<Account> {
    return this.client.request('PATCH', `/api/v1/crm/accounts/${id}`, req);
  }

  async deleteAccount(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/accounts/${id}`);
  }

  async updateAccountPreferences(id: string, req: { currency?: string; language?: string; notification_channels?: string[]; tax_exempt?: boolean }): Promise<any> {
    return this.client.request('PUT', `/api/v1/crm/accounts/${id}/preferences`, req);
  }

  async getAccountHierarchy(id: string): Promise<{ parent_id: string; subsidiaries: any[]; total_children: number }> {
    return this.client.request('GET', `/api/v1/crm/accounts/${id}/hierarchy`);
  }

  async getAccountHierarchySpend(id: string): Promise<{ account_id: string; direct_spend: number; rollup_subsidiary_spend: number; total_hierarchy_spend: number }> {
    return this.client.request('GET', `/api/v1/crm/accounts/${id}/hierarchy-spend`);
  }

  async getAccountFeed(id: string): Promise<{ account_id: string; activities: any[]; total: number }> {
    return this.client.request('GET', `/api/v1/crm/accounts/${id}/feed`);
  }

  // ── Net Terms ────────────────────────────────────────────────────────────
  async createNetTerms(req: { account_id: string; credit_limit?: number; term_days?: number; grace_period_days?: number }): Promise<NetTerms> {
    return this.client.request('POST', '/api/v1/crm/net-terms', req);
  }

  async listNetTerms(query?: { page?: number; limit?: number }): Promise<{ items: NetTerms[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/net-terms${qs}`);
  }

  async getNetTerms(id: string): Promise<NetTerms> {
    return this.client.request('GET', `/api/v1/crm/net-terms/${id}`);
  }

  async updateNetTerms(id: string, req: { credit_limit?: number; term_days?: number; status?: string }): Promise<NetTerms> {
    return this.client.request('PUT', `/api/v1/crm/net-terms/${id}`, req);
  }

  async deleteNetTerms(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/net-terms/${id}`);
  }

  async adjustNetTerms(req: { account_id: string; delta_amount: number; reason: string; new_terms_days?: number }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/net-terms/adjust', req);
  }

  // ── Wallets ──────────────────────────────────────────────────────────────
  async createWallet(req: { account_id: string; currency?: string; balance?: number; credit_limit?: number }): Promise<Wallet> {
    return this.client.request('POST', '/api/v1/crm/wallets', req);
  }

  async listWallets(query?: { page?: number; limit?: number }): Promise<{ items: Wallet[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/wallets${qs}`);
  }

  async getWallet(id: string): Promise<Wallet> {
    return this.client.request('GET', `/api/v1/crm/wallets/${id}`);
  }

  async updateWallet(id: string, req: { status?: string; credit_limit?: number }): Promise<Wallet> {
    return this.client.request('PATCH', `/api/v1/crm/wallets/${id}`, req);
  }

  async deleteWallet(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/wallets/${id}`);
  }

  async issueWalletCredit(req: { account_id?: string; amount: number; currency?: string; reason?: string; reference_id?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/wallet/credit', req);
  }

  // ── Contract Alerts ──────────────────────────────────────────────────────
  async createContractAlert(req: { contract_id: string; alert_type: string; threshold_value: number; notify_emails?: string[] }): Promise<ContractAlert> {
    return this.client.request('POST', '/api/v1/crm/contracts/alerts', req);
  }

  async setupContractAlert(req: any): Promise<any> {
    return this.createContractAlert(req);
  }

  async listContractAlerts(query?: { page?: number; limit?: number }): Promise<{ items: ContractAlert[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/contracts/alerts${qs}`);
  }

  async getContractAlert(id: string): Promise<ContractAlert> {
    return this.client.request('GET', `/api/v1/crm/contracts/alerts/${id}`);
  }

  async updateContractAlert(id: string, req: { alert_type?: string; threshold_value?: number; is_active?: boolean }): Promise<ContractAlert> {
    return this.client.request('PATCH', `/api/v1/crm/contracts/alerts/${id}`, req);
  }

  async deleteContractAlert(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/contracts/alerts/${id}`);
  }

  // ── Sync ─────────────────────────────────────────────────────────────────
  async triggerSync(req: { provider: string; sync_type: string; entities?: string[]; force_full_sync?: boolean }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/sync/trigger', req);
  }

  async getSyncStatus(): Promise<any> {
    return this.client.request('GET', '/api/v1/crm/sync/status');
  }

  async listSyncHistory(query?: { page?: number; limit?: number }): Promise<{ items: CrmSyncJob[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/sync/history${qs}`);
  }

  async getSyncHistoryEntry(id: string): Promise<CrmSyncJob> {
    return this.client.request('GET', `/api/v1/crm/sync/history/${id}`);
  }

  async deleteSyncHistoryEntry(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/sync/history/${id}`);
  }

  // ── CSAT ─────────────────────────────────────────────────────────────────
  async analyzeCsat(req: { account_id: string; survey_type: string; score: number; feedback_text?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/csat/analyze', req);
  }

  async listCsatResults(query?: { page?: number; limit?: number }): Promise<{ items: CsatResult[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/csat/results${qs}`);
  }

  async getCsatResult(id: string): Promise<CsatResult> {
    return this.client.request('GET', `/api/v1/crm/csat/results/${id}`);
  }

  async deleteCsatResult(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/csat/results/${id}`);
  }

  // ── Churn ────────────────────────────────────────────────────────────────
  async predictChurn(req: { account_id: string; lookback_days?: number; risk_factors?: string[] }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/churn/predict', req);
  }

  async listChurnPredictions(query?: { page?: number; limit?: number }): Promise<{ items: ChurnPrediction[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/churn/predictions${qs}`);
  }

  async getChurnPrediction(id: string): Promise<ChurnPrediction> {
    return this.client.request('GET', `/api/v1/crm/churn/predictions/${id}`);
  }

  async deleteChurnPrediction(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/churn/predictions/${id}`);
  }

  // ── ABM ──────────────────────────────────────────────────────────────────
  async getAbmEngagement(): Promise<any> {
    return this.client.request('GET', '/api/v1/crm/abm/engagement');
  }

  async createAbmCampaign(req: { name: string; tier?: string; target_accounts: string[]; budget?: number; channels?: string[] }): Promise<AbmCampaign> {
    return this.client.request('POST', '/api/v1/crm/abm/campaigns', req);
  }

  async listAbmCampaigns(query?: { page?: number; limit?: number }): Promise<{ items: AbmCampaign[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/abm/campaigns${qs}`);
  }

  async getAbmCampaign(id: string): Promise<AbmCampaign> {
    return this.client.request('GET', `/api/v1/crm/abm/campaigns/${id}`);
  }

  async updateAbmCampaign(id: string, req: { name?: string; budget?: number; status?: string }): Promise<AbmCampaign> {
    return this.client.request('PATCH', `/api/v1/crm/abm/campaigns/${id}`, req);
  }

  async deleteAbmCampaign(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/abm/campaigns/${id}`);
  }

  // ── Cart Recovery ────────────────────────────────────────────────────────
  async triggerCartRecovery(req: { cart_id: string; customer_email: string; recovery_channel?: string; discount_code?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/crm/cart/recover', req);
  }

  async listCartRecoveryJobs(query?: { page?: number; limit?: number }): Promise<{ items: CartRecoveryJob[]; total: number }> {
    const q = new URLSearchParams();
    if (query?.page) q.set('page', query.page.toString());
    if (query?.limit) q.set('limit', query.limit.toString());
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/cart/recovery-jobs${qs}`);
  }

  async getCartRecoveryJob(id: string): Promise<CartRecoveryJob> {
    return this.client.request('GET', `/api/v1/crm/cart/recovery-jobs/${id}`);
  }

  async deleteCartRecoveryJob(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/cart/recovery-jobs/${id}`);
  }

  // ── Rep Actions ──────────────────────────────────────────────────────────
  async listRepNextActions(query?: { rep_id?: string }): Promise<{ actions: RepAction[]; total: number; rep_id: string }> {
    const q = new URLSearchParams();
    if (query?.rep_id) q.set('rep_id', query.rep_id);
    const qs = q.toString() ? `?${q.toString()}` : '';
    return this.client.request('GET', `/api/v1/crm/reps/next-actions${qs}`);
  }

  async createRepAction(req: { rep_id: string; account_id: string; action_type: string; priority?: string; due_date?: string; notes?: string }): Promise<RepAction> {
    return this.client.request('POST', '/api/v1/crm/reps/actions', req);
  }

  async listRepActions(query?: { rep_id?: string }): Promise<{ actions: RepAction[]; total: number; rep_id: string }> {
    return this.listRepNextActions(query);
  }

  async getRepAction(id: string): Promise<RepAction> {
    return this.client.request('GET', `/api/v1/crm/reps/actions/${id}`);
  }

  async updateRepAction(id: string, req: { action_type?: string; priority?: string; status?: string; notes?: string }): Promise<RepAction> {
    return this.client.request('PATCH', `/api/v1/crm/reps/actions/${id}`, req);
  }

  async deleteRepAction(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/crm/reps/actions/${id}`);
  }
}
