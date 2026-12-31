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
export declare class CommerceClient {
    private client;
    constructor(client: FabricApiClient);
    listQuotes(query?: {
        status?: string;
        page?: number;
        limit?: number;
    }): Promise<{
        items: Quote[];
        total: number;
    }>;
    getQuote(id: string): Promise<Quote>;
    updateQuote(id: string, req: {
        status?: string;
        total_amount?: number;
        notes?: string;
    }): Promise<any>;
    deleteQuote(id: string): Promise<void>;
    rejectQuote(id: string): Promise<any>;
    negotiateQuote(id: string, req: {
        counter_price: number;
        reason: string;
    }): Promise<any>;
    createOrder(req: {
        buyer_id: string;
        supplier_id?: string;
        currency?: string;
        line_items: Array<{
            sku: string;
            name: string;
            quantity: number;
            unit_price: number;
            line_total: number;
            tax_rate?: number;
        }>;
        metadata?: Record<string, any>;
    }): Promise<B2BOrder>;
    listOrders(query?: {
        status?: string;
        buyer_id?: string;
        page?: number;
        limit?: number;
    }): Promise<{
        items: B2BOrder[];
        total: number;
    }>;
    getOrder(id: string): Promise<B2BOrder>;
    updateOrder(id: string, req: {
        status?: string;
        metadata?: Record<string, any>;
    }): Promise<any>;
    cancelOrder(id: string): Promise<void>;
    createReplenishment(req: {
        buyer_id: string;
        product_id: string;
        quantity: number;
        frequency_days: number;
    }): Promise<any>;
    listReplenishments(): Promise<{
        items: any[];
        total: number;
    }>;
    getReplenishment(id: string): Promise<any>;
    deleteReplenishment(id: string): Promise<void>;
    sendApprovalNudge(req: {
        order_id: string;
        approver_role?: string;
        urgent?: boolean;
        notes?: string;
    }): Promise<any>;
    queryOrderHistory(req: {
        entity_id?: string;
        limit?: number;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    listOrderHistory(): Promise<{
        items: any[];
        total: number;
    }>;
    getOrderAuditHistory(id: string): Promise<{
        items: any[];
        total: number;
    }>;
    traceOrderLifecycle(id: string): Promise<any>;
    createInventoryItem(req: {
        sku: string;
        warehouse_id: string;
        quantity_on_hand: number;
        unit_cost: number;
        safety_stock?: number;
        reorder_point?: number;
    }): Promise<InventoryItem>;
    listInventoryItems(query?: {
        sku?: string;
        page?: number;
        limit?: number;
    }): Promise<{
        items: InventoryItem[];
        total: number;
    }>;
    getInventoryItem(id: string): Promise<InventoryItem>;
    updateInventoryItem(id: string, req: {
        quantity_on_hand?: number;
        reserved_quantity?: number;
        status?: string;
    }): Promise<any>;
    deleteInventoryItem(id: string): Promise<void>;
    queryInventoryHistory(req: {
        entity_id?: string;
        limit?: number;
    }): Promise<{
        items: any[];
        total: number;
    }>;
    listInventoryHistory(): Promise<{
        items: any[];
        total: number;
    }>;
    forecastInventoryNeeds(): Promise<any>;
    recordTransaction(req: {
        order_id: string;
        amount: number;
        currency?: string;
        transaction_type: string;
        payment_method: string;
        gateway_reference?: string;
    }): Promise<TransactionRecord>;
    listTransactions(query?: {
        page?: number;
        limit?: number;
    }): Promise<{
        items: TransactionRecord[];
        total: number;
    }>;
    getTransaction(id: string): Promise<TransactionRecord>;
    reverseTransaction(id: string): Promise<void>;
    getTransactionHistory(id: string): Promise<{
        items: any[];
        total: number;
    }>;
    startCheckoutSaga(req: {
        order_id: string;
        buyer_id: string;
        reserve_stock: boolean;
        apply_tax: boolean;
    }): Promise<any>;
    getCheckoutSagaStatus(id: string): Promise<any>;
    abortCheckoutSaga(id: string): Promise<void>;
    calculateTax(req: {
        jurisdiction: string;
        subtotal: number;
        category: string;
        customer_vat_id?: string;
    }): Promise<any>;
    createTaxRule(req: {
        jurisdiction: string;
        category: string;
        rate_pct: number;
        is_active?: boolean;
    }): Promise<any>;
    listTaxRules(): Promise<{
        items: any[];
        total: number;
    }>;
    getTaxRule(id: string): Promise<any>;
    updateTaxRule(id: string, req: {
        rate_pct?: number;
        is_active?: boolean;
    }): Promise<any>;
    deleteTaxRule(id: string): Promise<void>;
    createLedgerEntry(req: {
        account_code: string;
        entry_type: 'debit' | 'credit';
        amount: number;
        currency?: string;
        reference_type: string;
        reference_id: string;
        notes?: string;
    }): Promise<any>;
    listLedgerEntries(): Promise<{
        items: any[];
        total: number;
    }>;
    getLedgerEntry(id: string): Promise<any>;
    getBillingUsage(tenantId: string): Promise<any>;
    getContractPrice(query?: {
        buyer_id?: string;
        sku?: string;
    }): Promise<any>;
    createBlanketOrder(req: {
        buyer_id: string;
        total_committed_amount: number;
        start_date: string;
        end_date: string;
    }): Promise<any>;
    drawdownBlanketOrder(id: string, req: {
        drawdown_amount: number;
        order_reference: string;
        notes?: string;
    }): Promise<any>;
    getCreditTerms(buyerId: string): Promise<any>;
    adjustCreditTerms(req: {
        buyer_id: string;
        credit_limit?: number;
        payment_terms_days?: number;
        status?: string;
    }): Promise<any>;
}
