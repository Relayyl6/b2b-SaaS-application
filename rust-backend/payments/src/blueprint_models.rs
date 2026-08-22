// Auto-generated foundational structs from blueprints
// These must be integrated into models.rs manually

use serde::{Serialize, Deserialize};

// --- Blueprint API Payload ---
// POST /api/v1/billing/ledger/transactions
//   // Request
//   {"account_id": "acc_123", "amount": 1000, "currency": "USD", "reference": "inv_456"}
//   // Response
//   {"transaction_id": "txn_789", "status": "committed"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.createTransaction({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/charges/idempotent
//   // Request
//   {"amount": 5000, "currency": "USD"}
//   // Response
//   {"transaction_id": "txn_abc", "status": "committed"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.createChargeIdempotent({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/metering/events
//   // Request
//   {"tenant_id": "t_123", "event_type": "api_call", "usage_value": 1}
//   // Response
//   {"event_id": "evt_123", "status": "accepted"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.trackUsageEvent({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/settlements/split
//   // Request
//   {"payment_id": "pay_123", "routing_rules": [{"recipient": "platform", "percentage": 5}]}
//   // Response
//   {"split_id": "splt_123", "status": "routed"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.splitPayment({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/calculations/fixed
//   // Request
//   {"amount": "100.0050", "currency": "USD"}
//   // Response
//   {"calculated_total": "100.01", "status": "success"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.calculateTotal({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/events/append
//   // Request
//   {"command": "DepositFunds", "payload": {"amount": "50.00"}}
//   // Response
//   {"event_id": "ev_999", "status": "appended"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.appendFinancialEvent({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/webhooks/dispatch
//   // Request
//   {"event_id": "evt_123", "type": "invoice.paid", "data": {}}
//   // Response
//   {"dispatch_id": "dsp_123", "status": "queued"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.dispatchWebhook({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/tax/calculate
//   // Request
//   {"line_items": [], "shipping_address": {"zip": "90210", "country": "US"}}
//   // Response
//   {"tax_amount": 850, "jurisdiction": "CA_LA"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.calculateTax({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/wallets/withdraw
//   // Request
//   {"wallet_id": "wal_123", "withdraw_amount": 50000}
//   // Response
//   {"status": "approved", "remaining_balance": 10000}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.withdrawFunds({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/fx/convert
//   // Request
//   {"from_currency": "USD", "to_currency": "EUR", "amount": 10000}
//   // Response
//   {"converted_amount": 9200, "rate": "0.92"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.convertCurrency({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/ibans/issue
//   // Request
//   {"customer_id": "cus_123"}
//   // Response
//   {"virtual_iban": "GB00MODL12345678", "status": "issued"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.issueVirtualIban({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/plans/configure
//   // Request
//   {"plan_id": "plan_enterprise", "tiers": [{"up_to": 100, "price": 100}]}
//   // Response
//   {"plan_id": "plan_enterprise", "status": "configured"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.configurePricingPlan({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/risk/evaluate
//   // Request
//   {"card_hash": "hash_123", "ip_address": "192.168.1.1", "amount": 500000}
//   // Response
//   {"risk_score": 85, "action": "block"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.evaluateRisk({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/audit/log
//   // Request
//   {"actor_id": "usr_123", "action": "UPDATE_BILLING"}
//   // Response
//   {"log_id": "log_123", "status": "recorded"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.logAuditAction({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/payments/route
//   // Request
//   {"amount": 10000, "currency": "USD", "payment_method": "card_tok_123"}
//   // Response
//   {"gateway": "stripe", "status": "routed"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.routePayment({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/disputes/handle
//   // Request
//   {"dispute_id": "dp_123", "evidence_text": "Service provided"}
//   // Response
//   {"status": "evidence_submitted", "resolution": "pending"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.submitDisputeEvidence({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/dunning/retry
//   // Request
//   {"invoice_id": "inv_123", "attempt": 2}
//   // Response
//   {"status": "failed", "next_retry_at": "2026-08-21T09:00:00Z"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.retryPayment({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/escrow/release
//   // Request
//   {"escrow_id": "esc_123", "amount": 10000}
//   // Response
//   {"status": "released", "transaction_id": "txn_999"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.releaseEscrow({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/rules/execute
//   // Request
//   {"tenant_id": "t_123", "wasm_payload": "<base64>"}
//   // Response
//   {"status": "executed", "result_value": 1500}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.executeCustomRule({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/reconciliation/trigger
//   // Request
//   {"report_url": "s3://reports/bank.csv"}
//   // Response
//   {"status": "processing", "job_id": "job_123"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.triggerReconciliation({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/subscriptions/upgrade
//   // Request
//   {"subscription_id": "sub_123", "new_plan": "enterprise"}
//   // Response
//   {"prorated_charge": 4500, "status": "upgraded"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.upgradeSubscription({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/capital/advance
//   // Request
//   {"invoice_id": "inv_123", "advance_amount": 80000}
//   // Response
//   {"status": "funded", "fee": 2000}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.requestCapitalAdvance({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/cards/issue
//   // Request
//   {"supplier_id": "sup_123", "limit": 500000}
//   // Response
//   {"card_id": "card_123", "status": "issued"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.issueVirtualCard({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/tax/nexus/check
//   // Request
//   {"region_code": "EU", "volume": 15000000}
//   // Response
//   {"nexus_triggered": true, "rate": "0.20"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.checkTaxNexus({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/refunds/saga/start
//   // Request
//   {"transaction_id": "txn_123", "refund_amount": 10000}
//   // Response
//   {"saga_id": "saga_123", "status": "running"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.startRefundSaga({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/invoices/generate_pdf
//   // Request
//   {"invoice_id": "inv_123"}
//   // Response
//   {"pdf_url": "s3://.../inv.pdf", "status": "generated"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.generateInvoicePdf({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/revenue/recognize
//   // Request
//   {"month": "2026-08"}
//   // Response
//   {"recognized_amount": 10000, "status": "calculated"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.recognizeRevenue({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/treasury/report
//   // Request
//   {"account_ids": ["acc_1", "acc_2"]}
//   // Response
//   {"total_balance": 5000000, "status": "generated"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.generateTreasuryReport({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/ach/initiate
//   // Request
//   {"account_id": "acc_123", "amount": 5000000}
//   // Response
//   {"status": "pending", "expected_clear_date": "2026-08-25"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.initiateAchTransfer({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/orders/split
//   // Request
//   {"order_id": "ord_123", "milestones": [30, 30, 40]}
//   // Response
//   {"installments_created": 3, "status": "success"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.splitOrderInvoices({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/pricing/hybrid
//   // Request
//   {"base_fee": 5000, "percentage": "0.02", "volume": 100000}
//   // Response
//   {"total_charge": 7000, "status": "calculated"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.calculateHybridPricing({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/payouts/crypto
//   // Request
//   {"wallet_address": "0x123...", "amount_usdc": 5000}
//   // Response
//   {"tx_hash": "0xabc...", "status": "processing"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.processCryptoPayout({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/audit/chain
//   // Request
//   {"entry_id": "ent_123", "previous_hash": "0xabc..."}
//   // Response
//   {"current_hash": "0xdef...", "status": "chained"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.verifyAuditChain({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/rwa/tokenize
//   // Request
//   {"invoice_id": "inv_123", "amount_to_fractionalize": 5000000}
//   // Response
//   {"token_id": "rwa_789", "tx_hash": "0xabc...", "status": "minted"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.tokenizeInvoice({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/amm/swap
//   // Request
//   {"source_currency": "USD", "target_currency": "EUR", "amount": 1000000}
//   // Response
//   {"exchange_rate": "0.92", "settled_amount": 920000}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.swapLiquidity({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/trading/order
//   // Request
//   {"commodity": "STEEL_A", "order_type": "LIMIT", "price": 85000, "qty": 100}
//   // Response
//   {"order_id": "ord_555", "status": "PLACED"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.placeTradingOrder({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/treasury/optimize
//   // Request
//   {"account_id": "treasury_main"}
//   // Response
//   {"allocated_to": ["Aave", "Compound"], "expected_apy": "4.5%"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.optimizeTreasuryYield({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/insurance/quote
//   // Request
//   {"shipment_id": "ship_999", "risk_factors": ["weather", "port_congestion"]}
//   // Response
//   {"premium": 150000, "payout": 10000000}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.quoteInsurance({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/zkp/verify
//   // Request
//   {"proof": "0xabc...", "public_inputs": ["score > 800"]}
//   // Response
//   {"verified": true, "financing_approved": true}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.verifyCreditProof({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/mpc/sign
//   // Request
//   {"party_id": "corp_a", "partial_signature": "0x123..."}
//   // Response
//   {"status": "WAITING_ON_OTHERS", "threshold": "2/3"}
// --- End Payload ---

// --- Blueprint API Payload ---
// TypeScript SDK
//   const result = await client.billing.signPayrollBatch({ ... });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/ledger/entries
//   // Request
//   {
//     "account_id": "acc_123",
//     "amount": "15000.50",
//     "currency": "USD",
//     "entry_type": "credit",
//     "idempotency_key": "idk_999"
//   }
//   // Response
//   {
//     "entry_id": "ent_uuid",
//     "balance_after": "45000.75",
//     "status": "committed"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const entry = await client.ledger.createEntry({ accountId: "acc_123", amount: 15000.5, currency: "USD" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/metering/events
//   // Request
//   {
//     "subscription_id": "sub_456",
//     "metric_id": "api_requests",
//     "value": 500,
//     "timestamp": "2026-08-19T22:00:00Z"
//   }
//   // Response
//   {
//     "status": "accepted",
//     "batch_id": "batch_888"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// await client.metering.reportUsage({ subscriptionId: "sub_456", metricId: "api_requests", value: 500 });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/dunning/schedule
//   // Request
//   {
//     "invoice_id": "inv_777"
//   }
//   // Response
//   {
//     "dunning_id": "dun_uuid",
//     "next_retry_at": "2026-08-20T14:30:00Z",
//     "ml_confidence_score": 0.89
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const schedule = await client.dunning.getSchedule("inv_777");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/taxes/estimate
//   // Request
//   {
//     "amount": "1000.00",
//     "origin_country": "US",
//     "dest_country": "DE",
//     "buyer_vat_id": "DE123456789"
//   }
//   // Response
//   {
//     "tax_amount": "0.00",
//     "reason": "eu_reverse_charge",
//     "effective_rate": "0.0"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const tax = await client.taxes.estimate({ amount: 1000, destCountry: "DE", buyerVatId: "DE123456789" });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/billing/subscriptions/sub_123/churn-risk
//   // Response
//   {
//     "risk_score": 0.85,
//     "primary_factor": "api_usage_drop_30d",
//     "recommended_action": "schedule_qbr"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const risk = await client.subscriptions.getChurnRisk("sub_123");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/checkout/composite
//   // Request
//   {
//     "order_id": "ord_555",
//     "splits": [
//       { "method": "card_tok_1", "amount": "40000" },
//       { "method": "wire_transfer", "amount": "60000" }
//     ]
//   }
//   // Response
//   {
//     "status": "awaiting_wire",
//     "payment_intent_id": "pi_777"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const intent = await client.checkout.processComposite(orderId, splits);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/reconciliation/run
//   // Request
//   {
//     "bank_statement_id": "stmt_001"
//   }
//   // Response
//   {
//     "matched_count": 450,
//     "unmatched_count": 12,
//     "confidence_threshold": 0.95
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const results = await client.reconciliation.run("stmt_001");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/escrow/release
//   // Request
//   {
//     "escrow_id": "esc_888",
//     "delivery_proof_hash": "sha256_hash_here"
//   }
//   // Response
//   {
//     "status": "funds_released",
//     "payout_id": "po_123"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// await client.escrow.releaseFunds("esc_888", { deliveryProof: "hash" });
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/invoices/inv_1/discount
//   // Request
//   {
//     "payment_date": "2026-08-25T00:00:00Z"
//   }
//   // Response
//   {
//     "original_amount": "10000.00",
//     "discounted_amount": "9800.00",
//     "apr_equivalent": "12.5"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const offer = await client.invoices.getDiscountOffer("inv_1", "2026-08-25");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/credit/check
//   // Request
//   {
//     "subsidiary_id": "sub_444",
//     "requested_amount": "50000.00"
//   }
//   // Response
//   {
//     "approved": true,
//     "remaining_global_credit": "150000.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const result = await client.credit.checkLimit("sub_444", 50000);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/fraud/evaluate
//   // Request
//   {
//     "ip_address": "192.168.1.1",
//     "domain_age_days": 14,
//     "order_volume": "250000"
//   }
//   // Response
//   {
//     "action": "manual_review",
//     "risk_score": 0.92,
//     "flags": ["high_volume_new_domain"]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const eval = await client.fraud.evaluate({ ipAddress: "...", orderVolume: 250000 });
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/billing/revrec/schedules/inv_99
//   // Response
//   {
//     "total_revenue": "12000.00",
//     "recognized_revenue": "2000.00",
//     "deferred_revenue": "10000.00",
//     "schedule": [
//       { "month": "2026-09", "amount": "1000.00" }
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const schedule = await client.revrec.getSchedule("inv_99");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/wallets/charge
//   // Request
//   {
//     "wallet_id": "wal_111",
//     "amount": "150.00"
//   }
//   // Response
//   {
//     "status": "success",
//     "remaining_balance": "49850.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const result = await client.wallets.charge("wal_111", 150.00);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/payouts/split
//   // Request
//   {
//     "charge_id": "ch_555"
//   }
//   // Response
//   {
//     "platform_fee": "500.00",
//     "destinations": [
//       { "vendor_id": "v_1", "amount": "4500.00" },
//       { "vendor_id": "v_2", "amount": "5000.00" }
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// await client.payouts.routeSplits("ch_555");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/subscriptions/sub_1/upgrade
//   // Request
//   {
//     "new_plan_id": "plan_gold",
//     "effective_date": "2026-08-19T12:00:00Z"
//   }
//   // Response
//   {
//     "prorated_credit": "150.00",
//     "prorated_charge": "600.00",
//     "net_due": "450.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const preview = await client.subscriptions.previewUpgrade("sub_1", "plan_gold");
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/billing/audit/verify
//   // Request
//   {
//     "record_id": "inv_123"
//   }
//   // Response
//   {
//     "verified": true,
//     "hash_chain": "a1b2c3d4..."
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const isValid = await client.audit.verifyRecord("inv_123");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/fx/lock
//   // Request
//   {
//     "source_currency": "EUR",
//     "target_currency": "USD",
//     "amount": "100000.00",
//     "lock_duration_days": 30
//   }
//   // Response
//   {
//     "locked_rate": "1.0950",
//     "expires_at": "2026-09-18T00:00:00Z",
//     "hedge_fee": "150.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const fxLock = await client.fx.createLock("EUR", "USD", 100000, 30);
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/invoices/inv_1/apply-late-fees
//   // Response
//   {
//     "days_overdue": 45,
//     "fee_applied": "250.00",
//     "new_total": "10250.00"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// await client.invoices.applyLateFees("inv_1");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/treasury/sweep
//   // Request
//   {
//     "vendor_id": "v_123"
//   }
//   // Response
//   {
//     "swept_amount": "14500.00",
//     "status": "processing_ach"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// await client.treasury.triggerSweep("v_123");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/pricing/resolve
//   // Request
//   {
//     "customer_id": "cust_1",
//     "sku": "SKU-123",
//     "quantity": 1200
//   }
//   // Response
//   {
//     "unit_price": "49.16", // Blended
//     "total": "59000.00",
//     "rule_applied": "tier_contract_v2"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const price = await client.pricing.resolve("cust_1", "SKU-123", 1200);
// --- End Payload ---

// --- Blueprint API Payload ---
// GET /api/v1/billing/metering/anomalies
//   // Response
//   {
//     "anomalies": [
//       {
//         "subscription_id": "sub_4",
//         "metric": "bandwidth_tb",
//         "deviation_sigma": 4.5,
//         "auto_paused": true
//       }
//     ]
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const anomalies = await client.metering.getAnomalies();
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/payouts/instant
//   // Request
//   {
//     "vendor_id": "v_7",
//     "amount": "2500.00",
//     "network": "fednow"
//   }
//   // Response
//   {
//     "payout_id": "po_88",
//     "status": "cleared",
//     "network_ref": "rtp_msg_123"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const payout = await client.payouts.triggerInstant("v_7", 2500, "fednow");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/invoices/consolidate
//   // Request
//   {
//     "parent_company_id": "comp_hq",
//     "billing_period": "2026-08"
//   }
//   // Response
//   {
//     "consolidated_invoice_id": "inv_master_1",
//     "total_amount": "145000.00",
//     "child_invoices_rolled_up": 42
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const masterInvoice = await client.invoices.consolidate("comp_hq", "2026-08");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/disputes/disp_1/defend
//   // Response
//   {
//     "status": "evidence_submitted",
//     "win_probability": 0.82
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const defense = await client.disputes.autoDefend("disp_1");
// --- End Payload ---

// --- Blueprint API Payload ---
// POST /api/v1/billing/spend/request
//   // Request
//   {
//     "employee_id": "emp_1",
//     "cart_total": "1200.00"
//   }
//   // Response
//   {
//     "status": "pending_approval",
//     "approver_id": "mgr_1"
//   }
// --- End Payload ---

// --- Blueprint API Payload ---
// const req = await client.spend.requestApproval("emp_1", 1200);
// --- End Payload ---

