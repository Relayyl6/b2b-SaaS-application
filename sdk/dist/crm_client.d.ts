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
export declare class CrmClient {
    private client;
    constructor(client: FabricApiClient);
    createLead(req: {
        email: string;
        company?: string;
        source?: string;
        metadata?: any;
    }): Promise<Lead>;
    listLeads(query?: {
        page?: number;
        limit?: number;
        status?: string;
    }): Promise<{
        items: Lead[];
        total: number;
    }>;
    getLead(id: string): Promise<Lead>;
    updateLead(id: string, req: {
        email?: string;
        company?: string;
        status?: string;
        score?: number;
    }): Promise<Lead>;
    deleteLead(id: string): Promise<void>;
    scoreLead(id: string, req?: any): Promise<{
        lead_id: string;
        score: number;
        rank: string;
        recommendation: string;
    }>;
    calculateLeadScore(req: {
        engagement_score?: number;
        company_size?: number;
        budget?: number;
    }): Promise<{
        score: number;
        status: string;
    }>;
    createAccount(req: {
        name: string;
        industry?: string;
        domain?: string;
        parent_id?: string;
        preferences?: any;
    }): Promise<Account>;
    listAccounts(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Account[];
        total: number;
    }>;
    getAccount(id: string): Promise<Account>;
    updateAccount(id: string, req: {
        name?: string;
        industry?: string;
        status?: string;
        parent_id?: string;
    }): Promise<Account>;
    deleteAccount(id: string): Promise<void>;
    updateAccountPreferences(id: string, req: {
        currency?: string;
        language?: string;
        notification_channels?: string[];
        tax_exempt?: boolean;
    }): Promise<any>;
    getAccountHierarchy(id: string): Promise<{
        parent_id: string;
        subsidiaries: any[];
        total_children: number;
    }>;
    getAccountHierarchySpend(id: string): Promise<{
        account_id: string;
        direct_spend: number;
        rollup_subsidiary_spend: number;
        total_hierarchy_spend: number;
    }>;
    getAccountFeed(id: string): Promise<{
        account_id: string;
        activities: any[];
        total: number;
    }>;
    createNetTerms(req: {
        account_id: string;
        credit_limit?: number;
        term_days?: number;
        grace_period_days?: number;
    }): Promise<NetTerms>;
    listNetTerms(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: NetTerms[];
        total: number;
    }>;
    getNetTerms(id: string): Promise<NetTerms>;
    updateNetTerms(id: string, req: {
        credit_limit?: number;
        term_days?: number;
        status?: string;
    }): Promise<NetTerms>;
    deleteNetTerms(id: string): Promise<void>;
    adjustNetTerms(req: {
        account_id: string;
        delta_amount: number;
        reason: string;
        new_terms_days?: number;
    }): Promise<any>;
    createWallet(req: {
        account_id: string;
        currency?: string;
        balance?: number;
        credit_limit?: number;
    }): Promise<Wallet>;
    listWallets(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: Wallet[];
        total: number;
    }>;
    getWallet(id: string): Promise<Wallet>;
    updateWallet(id: string, req: {
        status?: string;
        credit_limit?: number;
    }): Promise<Wallet>;
    deleteWallet(id: string): Promise<void>;
    issueWalletCredit(req: {
        account_id?: string;
        amount: number;
        currency?: string;
        reason?: string;
        reference_id?: string;
    }): Promise<any>;
    createContractAlert(req: {
        contract_id: string;
        alert_type: string;
        threshold_value: number;
        notify_emails?: string[];
    }): Promise<ContractAlert>;
    setupContractAlert(req: any): Promise<any>;
    listContractAlerts(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: ContractAlert[];
        total: number;
    }>;
    getContractAlert(id: string): Promise<ContractAlert>;
    updateContractAlert(id: string, req: {
        alert_type?: string;
        threshold_value?: number;
        is_active?: boolean;
    }): Promise<ContractAlert>;
    deleteContractAlert(id: string): Promise<void>;
    triggerSync(req: {
        provider: string;
        sync_type: string;
        entities?: string[];
        force_full_sync?: boolean;
    }): Promise<any>;
    getSyncStatus(): Promise<any>;
    listSyncHistory(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: CrmSyncJob[];
        total: number;
    }>;
    getSyncHistoryEntry(id: string): Promise<CrmSyncJob>;
    deleteSyncHistoryEntry(id: string): Promise<void>;
    analyzeCsat(req: {
        account_id: string;
        survey_type: string;
        score: number;
        feedback_text?: string;
    }): Promise<any>;
    listCsatResults(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: CsatResult[];
        total: number;
    }>;
    getCsatResult(id: string): Promise<CsatResult>;
    deleteCsatResult(id: string): Promise<void>;
    predictChurn(req: {
        account_id: string;
        lookback_days?: number;
        risk_factors?: string[];
    }): Promise<any>;
    listChurnPredictions(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: ChurnPrediction[];
        total: number;
    }>;
    getChurnPrediction(id: string): Promise<ChurnPrediction>;
    deleteChurnPrediction(id: string): Promise<void>;
    getAbmEngagement(): Promise<any>;
    createAbmCampaign(req: {
        name: string;
        tier?: string;
        target_accounts: string[];
        budget?: number;
        channels?: string[];
    }): Promise<AbmCampaign>;
    listAbmCampaigns(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: AbmCampaign[];
        total: number;
    }>;
    getAbmCampaign(id: string): Promise<AbmCampaign>;
    updateAbmCampaign(id: string, req: {
        name?: string;
        budget?: number;
        status?: string;
    }): Promise<AbmCampaign>;
    deleteAbmCampaign(id: string): Promise<void>;
    triggerCartRecovery(req: {
        cart_id: string;
        customer_email: string;
        recovery_channel?: string;
        discount_code?: string;
    }): Promise<any>;
    listCartRecoveryJobs(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: CartRecoveryJob[];
        total: number;
    }>;
    getCartRecoveryJob(id: string): Promise<CartRecoveryJob>;
    deleteCartRecoveryJob(id: string): Promise<void>;
    listRepNextActions(query?: {
        rep_id?: string;
    }): Promise<{
        actions: RepAction[];
        total: number;
        rep_id: string;
    }>;
    createRepAction(req: {
        rep_id: string;
        account_id: string;
        action_type: string;
        priority?: string;
        due_date?: string;
        notes?: string;
    }): Promise<RepAction>;
    listRepActions(query?: {
        rep_id?: string;
    }): Promise<{
        actions: RepAction[];
        total: number;
        rep_id: string;
    }>;
    getRepAction(id: string): Promise<RepAction>;
    updateRepAction(id: string, req: {
        action_type?: string;
        priority?: string;
        status?: string;
        notes?: string;
    }): Promise<RepAction>;
    deleteRepAction(id: string): Promise<void>;
}
