use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCreateTransactionRequest {
    pub account_id: String,
    pub amount: i32,
    pub currency: String,
    pub reference: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCreateTransactionResponse {
    pub transaction_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCreateChargeIdempotentRequest {
    pub amount: i32,
    pub currency: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCreateChargeIdempotentResponse {
    pub transaction_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTrackUsageEventRequest {
    pub tenant_id: String,
    pub event_type: String,
    pub usage_value: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTrackUsageEventResponse {
    pub event_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSplitPaymentRequestRouting_ruleItem {
    pub recipient: String,
    pub percentage: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSplitPaymentRequest {
    pub payment_id: String,
    pub routing_rules: Vec<BillingSplitPaymentRequestRouting_ruleItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSplitPaymentResponse {
    pub split_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateTotalRequest {
    pub amount: String,
    pub currency: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateTotalResponse {
    pub calculated_total: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingAppendFinancialEventRequestPayload {
    pub amount: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingAppendFinancialEventRequest {
    pub command: String,
    pub payload: BillingAppendFinancialEventRequestPayload,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingAppendFinancialEventResponse {
    pub event_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingDispatchWebhookRequestData {
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingDispatchWebhookRequest {
    pub event_id: String,
    #[serde(rename = "type")]
    pub r#type: String,
    pub data: BillingDispatchWebhookRequestData,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingDispatchWebhookResponse {
    pub dispatch_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateTaxRequestShipping_address {
    pub zip: String,
    pub country: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateTaxRequest {
    pub line_items: Vec<serde_json::Value>,
    pub shipping_address: BillingCalculateTaxRequestShipping_address,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateTaxResponse {
    pub tax_amount: i32,
    pub jurisdiction: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingWithdrawFundsRequest {
    pub wallet_id: String,
    pub withdraw_amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingWithdrawFundsResponse {
    pub status: String,
    pub remaining_balance: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingConvertCurrencyRequest {
    pub from_currency: String,
    pub to_currency: String,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingConvertCurrencyResponse {
    pub converted_amount: i32,
    pub rate: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingIssueVirtualIbanRequest {
    pub customer_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingIssueVirtualIbanResponse {
    pub virtual_iban: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingConfigurePricingPlanRequestTierItem {
    pub up_to: i32,
    pub price: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingConfigurePricingPlanRequest {
    pub plan_id: String,
    pub tiers: Vec<BillingConfigurePricingPlanRequestTierItem>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingConfigurePricingPlanResponse {
    pub plan_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingEvaluateRiskRequest {
    pub card_hash: String,
    pub ip_address: String,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingEvaluateRiskResponse {
    pub risk_score: i32,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingLogAuditActionRequest {
    pub actor_id: String,
    pub action: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingLogAuditActionResponse {
    pub log_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRoutePaymentRequest {
    pub amount: i32,
    pub currency: String,
    pub payment_method: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRoutePaymentResponse {
    pub gateway: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSubmitDisputeEvidenceRequest {
    pub dispute_id: String,
    pub evidence_text: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSubmitDisputeEvidenceResponse {
    pub status: String,
    pub resolution: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRetryPaymentRequest {
    pub invoice_id: String,
    pub attempt: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRetryPaymentResponse {
    pub status: String,
    pub next_retry_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingReleaseEscrowRequest {
    pub escrow_id: String,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingReleaseEscrowResponse {
    pub status: String,
    pub transaction_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingExecuteCustomRuleRequest {
    pub tenant_id: String,
    pub wasm_payload: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingExecuteCustomRuleResponse {
    pub status: String,
    pub result_value: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTriggerReconciliationRequest {
    pub report_url: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTriggerReconciliationResponse {
    pub status: String,
    pub job_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingUpgradeSubscriptionRequest {
    pub subscription_id: String,
    pub new_plan: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingUpgradeSubscriptionResponse {
    pub prorated_charge: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRequestCapitalAdvanceRequest {
    pub invoice_id: String,
    pub advance_amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRequestCapitalAdvanceResponse {
    pub status: String,
    pub fee: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingIssueVirtualCardRequest {
    pub supplier_id: String,
    pub limit: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingIssueVirtualCardResponse {
    pub card_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCheckTaxNexusRequest {
    pub region_code: String,
    pub volume: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCheckTaxNexusResponse {
    pub nexus_triggered: bool,
    pub rate: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingStartRefundSagaRequest {
    pub transaction_id: String,
    pub refund_amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingStartRefundSagaResponse {
    pub saga_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingGenerateInvoicePdfRequest {
    pub invoice_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingGenerateInvoicePdfResponse {
    pub pdf_url: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRecognizeRevenueRequest {
    pub month: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingRecognizeRevenueResponse {
    pub recognized_amount: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingGenerateTreasuryReportRequest {
    pub account_ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingGenerateTreasuryReportResponse {
    pub total_balance: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingInitiateAchTransferRequest {
    pub account_id: String,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingInitiateAchTransferResponse {
    pub status: String,
    pub expected_clear_date: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSplitOrderInvoicesRequest {
    pub order_id: String,
    pub milestones: Vec<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSplitOrderInvoicesResponse {
    pub installments_created: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateHybridPricingRequest {
    pub base_fee: i32,
    pub percentage: String,
    pub volume: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingCalculateHybridPricingResponse {
    pub total_charge: i32,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingProcessCryptoPayoutRequest {
    pub wallet_address: String,
    pub amount_usdc: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingProcessCryptoPayoutResponse {
    pub tx_hash: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingVerifyAuditChainRequest {
    pub entry_id: String,
    pub previous_hash: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingVerifyAuditChainResponse {
    pub current_hash: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTokenizeInvoiceRequest {
    pub invoice_id: String,
    pub amount_to_fractionalize: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingTokenizeInvoiceResponse {
    pub token_id: String,
    pub tx_hash: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSwapLiquidityRequest {
    pub source_currency: String,
    pub target_currency: String,
    pub amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSwapLiquidityResponse {
    pub exchange_rate: String,
    pub settled_amount: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingPlaceTradingOrderRequest {
    pub commodity: String,
    pub order_type: String,
    pub price: i32,
    pub qty: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingPlaceTradingOrderResponse {
    pub order_id: String,
    pub status: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingOptimizeTreasuryYieldRequest {
    pub account_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingOptimizeTreasuryYieldResponse {
    pub allocated_to: Vec<String>,
    pub expected_apy: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingQuoteInsuranceRequest {
    pub shipment_id: String,
    pub risk_factors: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingQuoteInsuranceResponse {
    pub premium: i32,
    pub payout: i32,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingVerifyCreditProofRequest {
    pub proof: String,
    pub public_inputs: Vec<String>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingVerifyCreditProofResponse {
    pub verified: bool,
    pub financing_approved: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSignPayrollBatchRequest {
    pub party_id: String,
    pub partial_signature: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BillingSignPayrollBatchResponse {
    pub status: String,
    pub threshold: String,
}

