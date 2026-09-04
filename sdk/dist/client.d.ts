import { FabricApiClient } from './api';
import * as types from './types';
export declare class AiClient {
    private client;
    constructor(client: FabricApiClient);
    semanticSearch(req: types.AiSemanticSearchRequest): Promise<types.AiSemanticSearchResponse>;
    getDynamicPrice(req: types.AiGetDynamicPriceRequest): Promise<types.AiGetDynamicPriceResponse>;
    getInventoryForecast(req: types.AiGetInventoryForecastRequest): Promise<types.AiGetInventoryForecastResponse>;
    sendChatMessage(req: types.AiSendChatMessageRequest): Promise<types.AiSendChatMessageResponse>;
    spawnProcurementAgent(req: types.AiSpawnProcurementAgentRequest): Promise<types.AiSpawnProcurementAgentResponse>;
    evaluateFraudRisk(req: types.AiEvaluateFraudRiskRequest): Promise<types.AiEvaluateFraudRiskResponse>;
    parseDocument(req: types.AiParseDocumentRequest): Promise<types.AiParseDocumentResponse>;
    generateProductCopy(req: types.AiGenerateProductCopyRequest): Promise<types.AiGenerateProductCopyResponse>;
    getDemandForecast(req: types.AiGetDemandForecastRequest): Promise<types.AiGetDemandForecastResponse>;
    getChurnRisk(req: types.AiGetChurnRiskRequest): Promise<types.AiGetChurnRiskResponse>;
    analyzeContract(req: types.AiAnalyzeContractRequest): Promise<types.AiAnalyzeContractResponse>;
    scoreImageQuality(req: types.AiScoreImageQualityRequest): Promise<types.AiScoreImageQualityResponse>;
    getRecommendations(req: types.AiGetRecommendationsRequest): Promise<types.AiGetRecommendationsResponse>;
    extractOrderFromEmail(req: types.AiExtractOrderFromEmailRequest): Promise<types.AiExtractOrderFromEmailResponse>;
    analyzeSentiment(req: types.AiAnalyzeSentimentRequest): Promise<types.AiAnalyzeSentimentResponse>;
    evaluateSupplierRisk(req: types.AiEvaluateSupplierRiskRequest): Promise<types.AiEvaluateSupplierRiskResponse>;
    classifyTaxCode(req: types.AiClassifyTaxCodeRequest): Promise<types.AiClassifyTaxCodeResponse>;
    chatWithSalesAgent(req: types.AiChatWithSalesAgentRequest): Promise<types.AiChatWithSalesAgentResponse>;
    detectDefects(req: types.AiDetectDefectsRequest): Promise<types.AiDetectDefectsResponse>;
    getExperimentVariant(req: types.AiGetExperimentVariantRequest): Promise<types.AiGetExperimentVariantResponse>;
    deploySwarm(req: types.AiDeploySwarmRequest): Promise<types.AiDeploySwarmResponse>;
    participateInFederatedLearning(req: types.AiParticipateInFederatedLearningRequest): Promise<types.AiParticipateInFederatedLearningResponse>;
    getVendorMatches(req: types.AiGetVendorMatchesRequest): Promise<types.AiGetVendorMatchesResponse>;
}
export declare class VoiceClient {
    private client;
    constructor(client: FabricApiClient);
    streamCommands(req: types.VoiceStreamCommandsRequest): Promise<types.VoiceStreamCommandsResponse>;
}
export declare class CustomersClient {
    private client;
    constructor(client: FabricApiClient);
    recalculateSegments(req: types.CustomersRecalculateSegmentsRequest): Promise<types.CustomersRecalculateSegmentsResponse>;
}
export declare class EdgeClient {
    private client;
    constructor(client: FabricApiClient);
    loadModel(req: types.EdgeLoadModelRequest): Promise<types.EdgeLoadModelResponse>;
    syncOfflineMutations(req: types.EdgeSyncOfflineMutationsRequest): Promise<types.EdgeSyncOfflineMutationsResponse>;
}
export declare class DigitalTwinClient {
    private client;
    constructor(client: FabricApiClient);
    runSimulation(req: types.DigitalTwinRunSimulationRequest): Promise<types.DigitalTwinRunSimulationResponse>;
}
export declare class CatalogClient {
    private client;
    constructor(client: FabricApiClient);
    generate3DAsset(req: types.CatalogGenerate3DAssetRequest): Promise<types.CatalogGenerate3DAssetResponse>;
    autoTagImage(req: types.CatalogAutoTagImageRequest): Promise<types.CatalogAutoTagImageResponse>;
    semanticSearch(req: types.CatalogSemanticSearchRequest): Promise<types.CatalogSemanticSearchResponse>;
    configurePartitioning(req: types.CatalogConfigurePartitioningRequest): Promise<types.CatalogConfigurePartitioningResponse>;
    getCrossSells(req: types.CatalogGetCrossSellsRequest): Promise<types.CatalogGetCrossSellsResponse>;
    buildPersonalizedIndex(req: types.CatalogBuildPersonalizedIndexRequest): Promise<types.CatalogBuildPersonalizedIndexResponse>;
    createSku(req: types.CatalogCreateSkuRequest): Promise<types.CatalogCreateSkuResponse>;
    generateTags(req: types.CatalogGenerateTagsRequest): Promise<types.CatalogGenerateTagsResponse>;
    getCategoryTree(req: types.CatalogGetCategoryTreeRequest): Promise<types.CatalogGetCategoryTreeResponse>;
    generateVariants(req: types.CatalogGenerateVariantsRequest): Promise<types.CatalogGenerateVariantsResponse>;
    validateBulkOrder(req: types.CatalogValidateBulkOrderRequest): Promise<types.CatalogValidateBulkOrderResponse>;
    normalizeSupplierData(req: types.CatalogNormalizeSupplierDataRequest): Promise<types.CatalogNormalizeSupplierDataResponse>;
    createBundle(req: types.CatalogCreateBundleRequest): Promise<types.CatalogCreateBundleResponse>;
    syndicateProduct(req: types.CatalogSyndicateProductRequest): Promise<types.CatalogSyndicateProductResponse>;
    optimizeSeo(req: types.CatalogOptimizeSeoRequest): Promise<types.CatalogOptimizeSeoResponse>;
    transitionLifecycle(req: types.CatalogTransitionLifecycleRequest): Promise<types.CatalogTransitionLifecycleResponse>;
    requestTranslation(req: types.CatalogRequestTranslationRequest): Promise<types.CatalogRequestTranslationResponse>;
    getRelatedProducts(req: types.CatalogGetRelatedProductsRequest): Promise<types.CatalogGetRelatedProductsResponse>;
    validateSpecs(req: types.CatalogValidateSpecsRequest): Promise<types.CatalogValidateSpecsResponse>;
    publishVersion(req: types.CatalogPublishVersionRequest): Promise<types.CatalogPublishVersionResponse>;
    getBundleAvailability(req: types.CatalogGetBundleAvailabilityRequest): Promise<types.CatalogGetBundleAvailabilityResponse>;
    convertUom(req: types.CatalogConvertUomRequest): Promise<types.CatalogConvertUomResponse>;
    uploadImage(req: types.CatalogUploadImageRequest): Promise<types.CatalogUploadImageResponse>;
    vectorSearch(req: types.CatalogVectorSearchRequest): Promise<types.CatalogVectorSearchResponse>;
    getRelationships(req: types.CatalogGetRelationshipsRequest): Promise<types.CatalogGetRelationshipsResponse>;
    evaluateMoq(req: types.CatalogEvaluateMoqRequest): Promise<types.CatalogEvaluateMoqResponse>;
    setVisibilityRule(req: types.CatalogSetVisibilityRuleRequest): Promise<types.CatalogSetVisibilityRuleResponse>;
    uploadBulkCsv(req: types.CatalogUploadBulkCsvRequest): Promise<types.CatalogUploadBulkCsvResponse>;
}
export declare class InsightsClient {
    private client;
    constructor(client: FabricApiClient);
    getCrossSellOpportunities(req: types.InsightsGetCrossSellOpportunitiesRequest): Promise<types.InsightsGetCrossSellOpportunitiesResponse>;
    getBenchmark(req: types.InsightsGetBenchmarkRequest): Promise<types.InsightsGetBenchmarkResponse>;
}
export declare class SalesClient {
    private client;
    constructor(client: FabricApiClient);
    parseRFP(req: types.SalesParseRFPRequest): Promise<types.SalesParseRFPResponse>;
}
export declare class ProcurementClient {
    private client;
    constructor(client: FabricApiClient);
    configureBot(req: types.ProcurementConfigureBotRequest): Promise<types.ProcurementConfigureBotResponse>;
}
export declare class ContractsClient {
    private client;
    constructor(client: FabricApiClient);
    submitRedlines(req: types.ContractsSubmitRedlinesRequest): Promise<types.ContractsSubmitRedlinesResponse>;
    getSkuPrice(req: types.ContractsGetSkuPriceRequest): Promise<types.ContractsGetSkuPriceResponse>;
}
export declare class PricingClient {
    private client;
    constructor(client: FabricApiClient);
    getDynamicQuote(req: types.PricingGetDynamicQuoteRequest): Promise<types.PricingGetDynamicQuoteResponse>;
    evaluateCartDiscounts(req: types.PricingEvaluateCartDiscountsRequest): Promise<types.PricingEvaluateCartDiscountsResponse>;
    getDynamicPrice(req: types.PricingGetDynamicPriceRequest): Promise<types.PricingGetDynamicPriceResponse>;
    createVolumeRule(req: types.PricingCreateVolumeRuleRequest): Promise<types.PricingCreateVolumeRuleResponse>;
    evaluateCart(req: types.PricingEvaluateCartRequest): Promise<types.PricingEvaluateCartResponse>;
    syncPricelists(req: types.PricingSyncPricelistsRequest): Promise<types.PricingSyncPricelistsResponse>;
    getVolumeTiers(req: types.PricingGetVolumeTiersRequest): Promise<types.PricingGetVolumeTiersResponse>;
    getSuggestions(req: types.PricingGetSuggestionsRequest): Promise<types.PricingGetSuggestionsResponse>;
}
export declare class FraudClient {
    private client;
    constructor(client: FabricApiClient);
    evaluateTransaction(req: types.FraudEvaluateTransactionRequest): Promise<types.FraudEvaluateTransactionResponse>;
    getRealTimeFeatures(req: types.FraudGetRealTimeFeaturesRequest): Promise<types.FraudGetRealTimeFeaturesResponse>;
}
export declare class IotClient {
    private client;
    constructor(client: FabricApiClient);
    logTelemetry(req: types.IotLogTelemetryRequest): Promise<types.IotLogTelemetryResponse>;
}
export declare class SearchClient {
    private client;
    constructor(client: FabricApiClient);
    semanticSearch(req: types.SearchSemanticSearchRequest): Promise<types.SearchSemanticSearchResponse>;
}
export declare class TaxClient {
    private client;
    constructor(client: FabricApiClient);
    calculate(req: types.TaxCalculateRequest): Promise<types.TaxCalculateResponse>;
}
export declare class AnalyticsClient {
    private client;
    constructor(client: FabricApiClient);
    triggerSync(req: types.AnalyticsTriggerSyncRequest): Promise<types.AnalyticsTriggerSyncResponse>;
    runAdhocQuery(req: types.AnalyticsRunAdhocQueryRequest): Promise<types.AnalyticsRunAdhocQueryResponse>;
    createTransformation(req: types.AnalyticsCreateTransformationRequest): Promise<types.AnalyticsCreateTransformationResponse>;
    defineCube(req: types.AnalyticsDefineCubeRequest): Promise<types.AnalyticsDefineCubeResponse>;
    executeQuery(req: types.AnalyticsExecuteQueryRequest): Promise<types.AnalyticsExecuteQueryResponse>;
    detectAnomalies(req: types.AnalyticsDetectAnomaliesRequest): Promise<types.AnalyticsDetectAnomaliesResponse>;
    queryWithCostAwareness(req: types.AnalyticsQueryWithCostAwarenessRequest): Promise<types.AnalyticsQueryWithCostAwarenessResponse>;
    queryView(req: types.AnalyticsQueryViewRequest): Promise<types.AnalyticsQueryViewResponse>;
    getAnomalies(req: types.AnalyticsGetAnomaliesRequest): Promise<types.AnalyticsGetAnomaliesResponse>;
    streamMargins(req: types.AnalyticsStreamMarginsRequest): Promise<types.AnalyticsStreamMarginsResponse>;
    getReport(req: types.AnalyticsGetReportRequest): Promise<types.AnalyticsGetReportResponse>;
    executeZeroCopyQuery(req: types.AnalyticsExecuteZeroCopyQueryRequest): Promise<types.AnalyticsExecuteZeroCopyQueryResponse>;
    getAccountCLV(req: types.AnalyticsGetAccountCLVRequest): Promise<types.AnalyticsGetAccountCLVResponse>;
    getRetentionMatrix(req: types.AnalyticsGetRetentionMatrixRequest): Promise<types.AnalyticsGetRetentionMatrixResponse>;
    trackQuoteConversion(req: types.AnalyticsTrackQuoteConversionRequest): Promise<types.AnalyticsTrackQuoteConversionResponse>;
    generateRfmClusters(req: types.AnalyticsGenerateRfmClustersRequest): Promise<types.AnalyticsGenerateRfmClustersResponse>;
    trackLtvCohort(req: types.AnalyticsTrackLtvCohortRequest): Promise<types.AnalyticsTrackLtvCohortResponse>;
}
export declare class InventoryClient {
    private client;
    constructor(client: FabricApiClient);
    getHistory(req: types.InventoryGetHistoryRequest): Promise<types.InventoryGetHistoryResponse>;
    getForecast(req: types.InventoryGetForecastRequest): Promise<types.InventoryGetForecastResponse>;
    lockStock(req: types.InventoryLockStockRequest): Promise<types.InventoryLockStockResponse>;
    ingestFromUrl(req: types.InventoryIngestFromUrlRequest): Promise<types.InventoryIngestFromUrlResponse>;
    getPredictiveAlerts(req: types.InventoryGetPredictiveAlertsRequest): Promise<types.InventoryGetPredictiveAlertsResponse>;
    getSnapshot(req: types.InventoryGetSnapshotRequest): Promise<types.InventoryGetSnapshotResponse>;
    allocateBackorder(req: types.InventoryAllocateBackorderRequest): Promise<types.InventoryAllocateBackorderResponse>;
    reserveStock(req: types.InventoryReserveStockRequest): Promise<types.InventoryReserveStockResponse>;
    calculateRouting(req: types.InventoryCalculateRoutingRequest): Promise<types.InventoryCalculateRoutingResponse>;
    getAvailability(req: types.InventoryGetAvailabilityRequest): Promise<types.InventoryGetAvailabilityResponse>;
    receiveLot(req: types.InventoryReceiveLotRequest): Promise<types.InventoryReceiveLotResponse>;
    updateSupplierStock(req: types.InventoryUpdateSupplierStockRequest): Promise<types.InventoryUpdateSupplierStockResponse>;
    dispatchSerialNumber(req: types.InventoryDispatchSerialNumberRequest): Promise<types.InventoryDispatchSerialNumberResponse>;
}
export declare class DashboardsClient {
    private client;
    constructor(client: FabricApiClient);
    subscribeLive(req: types.DashboardsSubscribeLiveRequest): Promise<types.DashboardsSubscribeLiveResponse>;
}
export declare class ExportsClient {
    private client;
    constructor(client: FabricApiClient);
    startFlightStream(req: types.ExportsStartFlightStreamRequest): Promise<types.ExportsStartFlightStreamResponse>;
    toParquet(req: types.ExportsToParquetRequest): Promise<types.ExportsToParquetResponse>;
}
export declare class WarehouseClient {
    private client;
    constructor(client: FabricApiClient);
    provision(req: types.WarehouseProvisionRequest): Promise<types.WarehouseProvisionResponse>;
}
export declare class MlClient {
    private client;
    constructor(client: FabricApiClient);
    getFeatures(req: types.MlGetFeaturesRequest): Promise<types.MlGetFeaturesResponse>;
}
export declare class EventsClient {
    private client;
    constructor(client: FabricApiClient);
    registerSchema(req: types.EventsRegisterSchemaRequest): Promise<types.EventsRegisterSchemaResponse>;
    ingest(req: types.EventsIngestRequest): Promise<types.EventsIngestResponse>;
}
export declare class DataClient {
    private client;
    constructor(client: FabricApiClient);
    traceLineage(req: types.DataTraceLineageRequest): Promise<types.DataTraceLineageResponse>;
    ingestEvents(req: types.DataIngestEventsRequest): Promise<types.DataIngestEventsResponse>;
    startCleansingJob(req: types.DataStartCleansingJobRequest): Promise<types.DataStartCleansingJobResponse>;
    getPerformanceInsights(req: types.DataGetPerformanceInsightsRequest): Promise<types.DataGetPerformanceInsightsResponse>;
    checkReplicationLag(req: types.DataCheckReplicationLagRequest): Promise<types.DataCheckReplicationLagResponse>;
    downloadArrowStream(req: types.DataDownloadArrowStreamRequest): Promise<types.DataDownloadArrowStreamResponse>;
    getCDCStatus(req: types.DataGetCDCStatusRequest): Promise<types.DataGetCDCStatusResponse>;
    executeFederatedQuery(req: types.DataExecuteFederatedQueryRequest): Promise<types.DataExecuteFederatedQueryResponse>;
    setETLRoutingRule(req: types.DataSetETLRoutingRuleRequest): Promise<types.DataSetETLRoutingRuleResponse>;
    deployAggregationView(req: types.DataDeployAggregationViewRequest): Promise<types.DataDeployAggregationViewResponse>;
    setResidencyPolicy(req: types.DataSetResidencyPolicyRequest): Promise<types.DataSetResidencyPolicyResponse>;
    tokenizePayload(req: types.DataTokenizePayloadRequest): Promise<types.DataTokenizePayloadResponse>;
    triggerArchival(req: types.DataTriggerArchivalRequest): Promise<types.DataTriggerArchivalResponse>;
    getLineage(req: types.DataGetLineageRequest): Promise<types.DataGetLineageResponse>;
}
export declare class ComplianceClient {
    private client;
    constructor(client: FabricApiClient);
    setRetentionPolicy(req: types.ComplianceSetRetentionPolicyRequest): Promise<types.ComplianceSetRetentionPolicyResponse>;
    runDiscovery(req: types.ComplianceRunDiscoveryRequest): Promise<types.ComplianceRunDiscoveryResponse>;
}
export declare class DataQualityClient {
    private client;
    constructor(client: FabricApiClient);
    startScan(req: types.DataQualityStartScanRequest): Promise<types.DataQualityStartScanResponse>;
}
export declare class SecurityClient {
    private client;
    constructor(client: FabricApiClient);
    encryptColumn(req: types.SecurityEncryptColumnRequest): Promise<types.SecurityEncryptColumnResponse>;
    initiatePqcSession(req: types.SecurityInitiatePqcSessionRequest): Promise<types.SecurityInitiatePqcSessionResponse>;
    getSriHash(req: types.SecurityGetSriHashRequest): Promise<types.SecurityGetSriHashResponse>;
    addCorsOrigin(req: types.SecurityAddCorsOriginRequest): Promise<types.SecurityAddCorsOriginResponse>;
    updateHstsPolicy(req: types.SecurityUpdateHstsPolicyRequest): Promise<types.SecurityUpdateHstsPolicyResponse>;
    addEgressDomain(req: types.SecurityAddEgressDomainRequest): Promise<types.SecurityAddEgressDomainResponse>;
    resolveExportAnomaly(req: types.SecurityResolveExportAnomalyRequest): Promise<types.SecurityResolveExportAnomalyResponse>;
    verifyAuditLog(req: types.SecurityVerifyAuditLogRequest): Promise<types.SecurityVerifyAuditLogResponse>;
    updateIamBoundary(req: types.SecurityUpdateIamBoundaryRequest): Promise<types.SecurityUpdateIamBoundaryResponse>;
    generatePresignedUrl(req: types.SecurityGeneratePresignedUrlRequest): Promise<types.SecurityGeneratePresignedUrlResponse>;
    addPiiMaskingRule(req: types.SecurityAddPiiMaskingRuleRequest): Promise<types.SecurityAddPiiMaskingRuleResponse>;
    verifyEnclaveAttestation(req: types.SecurityVerifyEnclaveAttestationRequest): Promise<types.SecurityVerifyEnclaveAttestationResponse>;
    logCryptoMetric(req: types.SecurityLogCryptoMetricRequest): Promise<types.SecurityLogCryptoMetricResponse>;
    generateWsTicket(req: types.SecurityGenerateWsTicketRequest): Promise<types.SecurityGenerateWsTicketResponse>;
    addMtlsPin(req: types.SecurityAddMtlsPinRequest): Promise<types.SecurityAddMtlsPinResponse>;
    getComplianceStatus(req: types.SecurityGetComplianceStatusRequest): Promise<types.SecurityGetComplianceStatusResponse>;
    tagDataClassification(req: types.SecurityTagDataClassificationRequest): Promise<types.SecurityTagDataClassificationResponse>;
    assessVendorRisk(req: types.SecurityAssessVendorRiskRequest): Promise<types.SecurityAssessVendorRiskResponse>;
    getTenantScore(req: types.SecurityGetTenantScoreRequest): Promise<types.SecurityGetTenantScoreResponse>;
    revokeEmployeeAccess(req: types.SecurityRevokeEmployeeAccessRequest): Promise<types.SecurityRevokeEmployeeAccessResponse>;
    rotateServiceAccount(req: types.SecurityRotateServiceAccountRequest): Promise<types.SecurityRotateServiceAccountResponse>;
    getDbAuditLogs(req: types.SecurityGetDbAuditLogsRequest): Promise<types.SecurityGetDbAuditLogsResponse>;
    getVerificationReport(req: types.SecurityGetVerificationReportRequest): Promise<types.SecurityGetVerificationReportResponse>;
    acknowledgeEbpfAlert(req: types.SecurityAcknowledgeEbpfAlertRequest): Promise<types.SecurityAcknowledgeEbpfAlertResponse>;
    submitKeyShare(req: types.SecuritySubmitKeyShareRequest): Promise<types.SecuritySubmitKeyShareResponse>;
    requestMpcSignature(req: types.SecurityRequestMpcSignatureRequest): Promise<types.SecurityRequestMpcSignatureResponse>;
    getDashboardMetrics(req: types.SecurityGetDashboardMetricsRequest): Promise<types.SecurityGetDashboardMetricsResponse>;
    getLockoutEvents(req: types.SecurityGetLockoutEventsRequest): Promise<types.SecurityGetLockoutEventsResponse>;
}
export declare class FederationClient {
    private client;
    constructor(client: FabricApiClient);
    runQuery(req: types.FederationRunQueryRequest): Promise<types.FederationRunQueryResponse>;
}
export declare class ComputeClient {
    private client;
    constructor(client: FabricApiClient);
    deployFunction(req: types.ComputeDeployFunctionRequest): Promise<types.ComputeDeployFunctionResponse>;
}
export declare class OrdersClient {
    private client;
    constructor(client: FabricApiClient);
    getTrace(req: types.OrdersGetTraceRequest): Promise<types.OrdersGetTraceResponse>;
    getHistory(req: types.OrdersGetHistoryRequest): Promise<types.OrdersGetHistoryResponse>;
    scheduleReplenishment(req: types.OrdersScheduleReplenishmentRequest): Promise<types.OrdersScheduleReplenishmentResponse>;
    sendApprovalNudge(req: types.OrdersSendApprovalNudgeRequest): Promise<types.OrdersSendApprovalNudgeResponse>;
    updateStatus(req: types.OrdersUpdateStatusRequest): Promise<types.OrdersUpdateStatusResponse>;
}
export declare class SegmentsClient {
    private client;
    constructor(client: FabricApiClient);
    evaluateCustomer(req: types.SegmentsEvaluateCustomerRequest): Promise<types.SegmentsEvaluateCustomerResponse>;
    buildClickstream(req: types.SegmentsBuildClickstreamRequest): Promise<types.SegmentsBuildClickstreamResponse>;
}
export declare class AccountsClient {
    private client;
    constructor(client: FabricApiClient);
    getHierarchy(req: types.AccountsGetHierarchyRequest): Promise<types.AccountsGetHierarchyResponse>;
    getHierarchySpend(req: types.AccountsGetHierarchySpendRequest): Promise<types.AccountsGetHierarchySpendResponse>;
    getActivityFeed(req: types.AccountsGetActivityFeedRequest): Promise<types.AccountsGetActivityFeedResponse>;
    updatePreferences(req: types.AccountsUpdatePreferencesRequest): Promise<types.AccountsUpdatePreferencesResponse>;
    createBranch(req: types.AccountsCreateBranchRequest): Promise<types.AccountsCreateBranchResponse>;
}
export declare class IngestClient {
    private client;
    constructor(client: FabricApiClient);
    syncErp(req: types.IngestSyncErpRequest): Promise<types.IngestSyncErpResponse>;
}
export declare class CrmClient {
    private client;
    constructor(client: FabricApiClient);
    scoreLead(req: types.CrmScoreLeadRequest): Promise<types.CrmScoreLeadResponse>;
    predictChurn(req: types.CrmPredictChurnRequest): Promise<types.CrmPredictChurnResponse>;
    triggerCartRecovery(req: types.CrmTriggerCartRecoveryRequest): Promise<types.CrmTriggerCartRecoveryResponse>;
    calculateLeadScore(req: types.CrmCalculateLeadScoreRequest): Promise<types.CrmCalculateLeadScoreResponse>;
    setupContractAlert(req: types.CrmSetupContractAlertRequest): Promise<types.CrmSetupContractAlertResponse>;
    adjustNetTerms(req: types.CrmAdjustNetTermsRequest): Promise<types.CrmAdjustNetTermsResponse>;
    triggerSync(req: types.CrmTriggerSyncRequest): Promise<types.CrmTriggerSyncResponse>;
    analyzeCsat(req: types.CrmAnalyzeCsatRequest): Promise<types.CrmAnalyzeCsatResponse>;
    issueWalletCredit(req: types.CrmIssueWalletCreditRequest): Promise<types.CrmIssueWalletCreditResponse>;
}
export declare class ReportsClient {
    private client;
    constructor(client: FabricApiClient);
    generate(req: types.ReportsGenerateRequest): Promise<types.ReportsGenerateResponse>;
}
export declare class VaultClient {
    private client;
    constructor(client: FabricApiClient);
    tokenize(req: types.VaultTokenizeRequest): Promise<types.VaultTokenizeResponse>;
}
export declare class FinanceClient {
    private client;
    constructor(client: FabricApiClient);
    recordLedgerEntry(req: types.FinanceRecordLedgerEntryRequest): Promise<types.FinanceRecordLedgerEntryResponse>;
}
export declare class DataLakeClient {
    private client;
    constructor(client: FabricApiClient);
    scheduleExport(req: types.DataLakeScheduleExportRequest): Promise<types.DataLakeScheduleExportResponse>;
}
export declare class SchemaClient {
    private client;
    constructor(client: FabricApiClient);
    getInferred(req: types.SchemaGetInferredRequest): Promise<types.SchemaGetInferredResponse>;
    addField(req: types.SchemaAddFieldRequest): Promise<types.SchemaAddFieldResponse>;
}
export declare class QuotasClient {
    private client;
    constructor(client: FabricApiClient);
    checkStatus(req: types.QuotasCheckStatusRequest): Promise<types.QuotasCheckStatusResponse>;
}
export declare class TransactionsClient {
    private client;
    constructor(client: FabricApiClient);
    getAuditTrail(req: types.TransactionsGetAuditTrailRequest): Promise<types.TransactionsGetAuditTrailResponse>;
}
export declare class StreamsClient {
    private client;
    constructor(client: FabricApiClient);
    subscribeCarts(req: types.StreamsSubscribeCartsRequest): Promise<types.StreamsSubscribeCartsResponse>;
}
export declare class EtlClient {
    private client;
    constructor(client: FabricApiClient);
    executePipeline(req: types.EtlExecutePipelineRequest): Promise<types.EtlExecutePipelineResponse>;
}
export declare class SagasClient {
    private client;
    constructor(client: FabricApiClient);
    startCheckout(req: types.SagasStartCheckoutRequest): Promise<types.SagasStartCheckoutResponse>;
}
export declare class IdentityClient {
    private client;
    constructor(client: FabricApiClient);
    resolveBuyer(req: types.IdentityResolveBuyerRequest): Promise<types.IdentityResolveBuyerResponse>;
}
export declare class BillingClient {
    private client;
    constructor(client: FabricApiClient);
    getUsageMetrics(req: types.BillingGetUsageMetricsRequest): Promise<types.BillingGetUsageMetricsResponse>;
    createTransaction(req: types.BillingCreateTransactionRequest): Promise<types.BillingCreateTransactionResponse>;
    createChargeIdempotent(req: types.BillingCreateChargeIdempotentRequest): Promise<types.BillingCreateChargeIdempotentResponse>;
    trackUsageEvent(req: types.BillingTrackUsageEventRequest): Promise<types.BillingTrackUsageEventResponse>;
    splitPayment(req: types.BillingSplitPaymentRequest): Promise<types.BillingSplitPaymentResponse>;
    calculateTotal(req: types.BillingCalculateTotalRequest): Promise<types.BillingCalculateTotalResponse>;
    appendFinancialEvent(req: types.BillingAppendFinancialEventRequest): Promise<types.BillingAppendFinancialEventResponse>;
    dispatchWebhook(req: types.BillingDispatchWebhookRequest): Promise<types.BillingDispatchWebhookResponse>;
    calculateTax(req: types.BillingCalculateTaxRequest): Promise<types.BillingCalculateTaxResponse>;
    withdrawFunds(req: types.BillingWithdrawFundsRequest): Promise<types.BillingWithdrawFundsResponse>;
    convertCurrency(req: types.BillingConvertCurrencyRequest): Promise<types.BillingConvertCurrencyResponse>;
    issueVirtualIban(req: types.BillingIssueVirtualIbanRequest): Promise<types.BillingIssueVirtualIbanResponse>;
    configurePricingPlan(req: types.BillingConfigurePricingPlanRequest): Promise<types.BillingConfigurePricingPlanResponse>;
    evaluateRisk(req: types.BillingEvaluateRiskRequest): Promise<types.BillingEvaluateRiskResponse>;
    logAuditAction(req: types.BillingLogAuditActionRequest): Promise<types.BillingLogAuditActionResponse>;
    routePayment(req: types.BillingRoutePaymentRequest): Promise<types.BillingRoutePaymentResponse>;
    submitDisputeEvidence(req: types.BillingSubmitDisputeEvidenceRequest): Promise<types.BillingSubmitDisputeEvidenceResponse>;
    retryPayment(req: types.BillingRetryPaymentRequest): Promise<types.BillingRetryPaymentResponse>;
    releaseEscrow(req: types.BillingReleaseEscrowRequest): Promise<types.BillingReleaseEscrowResponse>;
    executeCustomRule(req: types.BillingExecuteCustomRuleRequest): Promise<types.BillingExecuteCustomRuleResponse>;
    triggerReconciliation(req: types.BillingTriggerReconciliationRequest): Promise<types.BillingTriggerReconciliationResponse>;
    upgradeSubscription(req: types.BillingUpgradeSubscriptionRequest): Promise<types.BillingUpgradeSubscriptionResponse>;
    requestCapitalAdvance(req: types.BillingRequestCapitalAdvanceRequest): Promise<types.BillingRequestCapitalAdvanceResponse>;
    issueVirtualCard(req: types.BillingIssueVirtualCardRequest): Promise<types.BillingIssueVirtualCardResponse>;
    checkTaxNexus(req: types.BillingCheckTaxNexusRequest): Promise<types.BillingCheckTaxNexusResponse>;
    startRefundSaga(req: types.BillingStartRefundSagaRequest): Promise<types.BillingStartRefundSagaResponse>;
    generateInvoicePdf(req: types.BillingGenerateInvoicePdfRequest): Promise<types.BillingGenerateInvoicePdfResponse>;
    recognizeRevenue(req: types.BillingRecognizeRevenueRequest): Promise<types.BillingRecognizeRevenueResponse>;
    generateTreasuryReport(req: types.BillingGenerateTreasuryReportRequest): Promise<types.BillingGenerateTreasuryReportResponse>;
    initiateAchTransfer(req: types.BillingInitiateAchTransferRequest): Promise<types.BillingInitiateAchTransferResponse>;
    splitOrderInvoices(req: types.BillingSplitOrderInvoicesRequest): Promise<types.BillingSplitOrderInvoicesResponse>;
    calculateHybridPricing(req: types.BillingCalculateHybridPricingRequest): Promise<types.BillingCalculateHybridPricingResponse>;
    processCryptoPayout(req: types.BillingProcessCryptoPayoutRequest): Promise<types.BillingProcessCryptoPayoutResponse>;
    verifyAuditChain(req: types.BillingVerifyAuditChainRequest): Promise<types.BillingVerifyAuditChainResponse>;
    tokenizeInvoice(req: types.BillingTokenizeInvoiceRequest): Promise<types.BillingTokenizeInvoiceResponse>;
    swapLiquidity(req: types.BillingSwapLiquidityRequest): Promise<types.BillingSwapLiquidityResponse>;
    placeTradingOrder(req: types.BillingPlaceTradingOrderRequest): Promise<types.BillingPlaceTradingOrderResponse>;
    optimizeTreasuryYield(req: types.BillingOptimizeTreasuryYieldRequest): Promise<types.BillingOptimizeTreasuryYieldResponse>;
    quoteInsurance(req: types.BillingQuoteInsuranceRequest): Promise<types.BillingQuoteInsuranceResponse>;
    verifyCreditProof(req: types.BillingVerifyCreditProofRequest): Promise<types.BillingVerifyCreditProofResponse>;
    signPayrollBatch(req: types.BillingSignPayrollBatchRequest): Promise<types.BillingSignPayrollBatchResponse>;
}
export declare class SystemClient {
    private client;
    constructor(client: FabricApiClient);
    getOutboxMetrics(req: types.SystemGetOutboxMetricsRequest): Promise<types.SystemGetOutboxMetricsResponse>;
}
export declare class MonitoringClient {
    private client;
    constructor(client: FabricApiClient);
    getActiveAnomalies(req: types.MonitoringGetActiveAnomaliesRequest): Promise<types.MonitoringGetActiveAnomaliesResponse>;
}
export declare class CleanRoomClient {
    private client;
    constructor(client: FabricApiClient);
    executeQuery(req: types.CleanRoomExecuteQueryRequest): Promise<types.CleanRoomExecuteQueryResponse>;
}
export declare class InfrastructureClient {
    private client;
    constructor(client: FabricApiClient);
    getShardStatus(req: types.InfrastructureGetShardStatusRequest): Promise<types.InfrastructureGetShardStatusResponse>;
}
export declare class GrowthClient {
    private client;
    constructor(client: FabricApiClient);
    getChurnScores(req: types.GrowthGetChurnScoresRequest): Promise<types.GrowthGetChurnScoresResponse>;
    getRFMScore(req: types.GrowthGetRFMScoreRequest): Promise<types.GrowthGetRFMScoreResponse>;
    trackReferral(req: types.GrowthTrackReferralRequest): Promise<types.GrowthTrackReferralResponse>;
    launchCampaign(req: types.GrowthLaunchCampaignRequest): Promise<types.GrowthLaunchCampaignResponse>;
    buildForm(req: types.GrowthBuildFormRequest): Promise<types.GrowthBuildFormResponse>;
    updateAffiliateLedger(req: types.GrowthUpdateAffiliateLedgerRequest): Promise<types.GrowthUpdateAffiliateLedgerResponse>;
    scheduleReview(req: types.GrowthScheduleReviewRequest): Promise<types.GrowthScheduleReviewResponse>;
    distributeTicket(req: types.GrowthDistributeTicketRequest): Promise<types.GrowthDistributeTicketResponse>;
}
export declare class CampaignsClient {
    private client;
    constructor(client: FabricApiClient);
    triggerRecovery(req: types.CampaignsTriggerRecoveryRequest): Promise<types.CampaignsTriggerRecoveryResponse>;
    generateAIContent(req: types.CampaignsGenerateAIContentRequest): Promise<types.CampaignsGenerateAIContentResponse>;
}
export declare class QuotesClient {
    private client;
    constructor(client: FabricApiClient);
    proposeTerms(req: types.QuotesProposeTermsRequest): Promise<types.QuotesProposeTermsResponse>;
}
export declare class RepsClient {
    private client;
    constructor(client: FabricApiClient);
    getNextBestActions(req: types.RepsGetNextBestActionsRequest): Promise<types.RepsGetNextBestActionsResponse>;
}
export declare class AbmClient {
    private client;
    constructor(client: FabricApiClient);
    getAccountIntent(req: types.AbmGetAccountIntentRequest): Promise<types.AbmGetAccountIntentResponse>;
}
export declare class SubscriptionsClient {
    private client;
    constructor(client: FabricApiClient);
    create(req: types.SubscriptionsCreateRequest): Promise<types.SubscriptionsCreateResponse>;
}
export declare class SurveysClient {
    private client;
    constructor(client: FabricApiClient);
    submitNPS(req: types.SurveysSubmitNPSRequest): Promise<types.SurveysSubmitNPSResponse>;
}
export declare class CommissionsClient {
    private client;
    constructor(client: FabricApiClient);
    getMonthlyEarnings(req: types.CommissionsGetMonthlyEarningsRequest): Promise<types.CommissionsGetMonthlyEarningsResponse>;
}
export declare class PromotionsClient {
    private client;
    constructor(client: FabricApiClient);
    getGeoPromos(req: types.PromotionsGetGeoPromosRequest): Promise<types.PromotionsGetGeoPromosResponse>;
    setBudgetCap(req: types.PromotionsSetBudgetCapRequest): Promise<types.PromotionsSetBudgetCapResponse>;
}
export declare class CdpClient {
    private client;
    constructor(client: FabricApiClient);
    resolveIdentity(req: types.CdpResolveIdentityRequest): Promise<types.CdpResolveIdentityResponse>;
}
export declare class AffiliatesClient {
    private client;
    constructor(client: FabricApiClient);
    trackVisit(req: types.AffiliatesTrackVisitRequest): Promise<types.AffiliatesTrackVisitResponse>;
}
export declare class RecommendationsClient {
    private client;
    constructor(client: FabricApiClient);
    getCrossSells(req: types.RecommendationsGetCrossSellsRequest): Promise<types.RecommendationsGetCrossSellsResponse>;
}
export declare class MarketingClient {
    private client;
    constructor(client: FabricApiClient);
    checkEmailSuppression(req: types.MarketingCheckEmailSuppressionRequest): Promise<types.MarketingCheckEmailSuppressionResponse>;
}
export declare class LoyaltyClient {
    private client;
    constructor(client: FabricApiClient);
    createTier(req: types.LoyaltyCreateTierRequest): Promise<types.LoyaltyCreateTierResponse>;
}
export declare class NotificationsClient {
    private client;
    constructor(client: FabricApiClient);
    route(req: types.NotificationsRouteRequest): Promise<types.NotificationsRouteResponse>;
    smartSend(req: types.NotificationsSmartSendRequest): Promise<types.NotificationsSmartSendResponse>;
    dispatch(req: types.NotificationsDispatchRequest): Promise<types.NotificationsDispatchResponse>;
    getLimits(req: types.NotificationsGetLimitsRequest): Promise<types.NotificationsGetLimitsResponse>;
    markRead(req: types.NotificationsMarkReadRequest): Promise<types.NotificationsMarkReadResponse>;
    sendDigestable(req: types.NotificationsSendDigestableRequest): Promise<types.NotificationsSendDigestableResponse>;
    getInAppFeed(req: types.NotificationsGetInAppFeedRequest): Promise<types.NotificationsGetInAppFeedResponse>;
    getTrace(req: types.NotificationsGetTraceRequest): Promise<types.NotificationsGetTraceResponse>;
    generateAttachmentLink(req: types.NotificationsGenerateAttachmentLinkRequest): Promise<types.NotificationsGenerateAttachmentLinkResponse>;
    getAbTestStats(req: types.NotificationsGetAbTestStatsRequest): Promise<types.NotificationsGetAbTestStatsResponse>;
    updateFallbackPrefs(req: types.NotificationsUpdateFallbackPrefsRequest): Promise<types.NotificationsUpdateFallbackPrefsResponse>;
    listAnomalies(req: types.NotificationsListAnomaliesRequest): Promise<types.NotificationsListAnomaliesResponse>;
    connectWebSocket(req: types.NotificationsConnectWebSocketRequest): Promise<types.NotificationsConnectWebSocketResponse>;
    getOptimalChannel(req: types.NotificationsGetOptimalChannelRequest): Promise<types.NotificationsGetOptimalChannelResponse>;
    schedule(req: types.NotificationsScheduleRequest): Promise<types.NotificationsScheduleResponse>;
    getFailed(req: types.NotificationsGetFailedRequest): Promise<types.NotificationsGetFailedResponse>;
}
export declare class WebsocketsClient {
    private client;
    constructor(client: FabricApiClient);
    broadcast(req: types.WebsocketsBroadcastRequest): Promise<types.WebsocketsBroadcastResponse>;
}
export declare class EmailsClient {
    private client;
    constructor(client: FabricApiClient);
    sendTransactional(req: types.EmailsSendTransactionalRequest): Promise<types.EmailsSendTransactionalResponse>;
    verifyReputation(req: types.EmailsVerifyReputationRequest): Promise<types.EmailsVerifyReputationResponse>;
    send(req: types.EmailsSendRequest): Promise<types.EmailsSendResponse>;
}
export declare class TemplatesClient {
    private client;
    constructor(client: FabricApiClient);
    render(req: types.TemplatesRenderRequest): Promise<types.TemplatesRenderResponse>;
    update(req: types.TemplatesUpdateRequest): Promise<types.TemplatesUpdateResponse>;
}
export declare class WebhooksClient {
    private client;
    constructor(client: FabricApiClient);
    verifySignature(req: types.WebhooksVerifySignatureRequest): Promise<types.WebhooksVerifySignatureResponse>;
    createSubscription(req: types.WebhooksCreateSubscriptionRequest): Promise<types.WebhooksCreateSubscriptionResponse>;
    updateRedactionRules(req: types.WebhooksUpdateRedactionRulesRequest): Promise<types.WebhooksUpdateRedactionRulesResponse>;
    generateVendorSecret(req: types.WebhooksGenerateVendorSecretRequest): Promise<types.WebhooksGenerateVendorSecretResponse>;
    getFailures(req: types.WebhooksGetFailuresRequest): Promise<types.WebhooksGetFailuresResponse>;
}
export declare class PushClient {
    private client;
    constructor(client: FabricApiClient);
    sendSilent(req: types.PushSendSilentRequest): Promise<types.PushSendSilentResponse>;
    subscribeWeb(req: types.PushSubscribeWebRequest): Promise<types.PushSubscribeWebResponse>;
}
export declare class WorkflowsClient {
    private client;
    constructor(client: FabricApiClient);
    submitApproval(req: types.WorkflowsSubmitApprovalRequest): Promise<types.WorkflowsSubmitApprovalResponse>;
    evaluateOrder(req: types.WorkflowsEvaluateOrderRequest): Promise<types.WorkflowsEvaluateOrderResponse>;
}
export declare class AlertsClient {
    private client;
    constructor(client: FabricApiClient);
    triggerRestock(req: types.AlertsTriggerRestockRequest): Promise<types.AlertsTriggerRestockResponse>;
    triggerEscalation(req: types.AlertsTriggerEscalationRequest): Promise<types.AlertsTriggerEscalationResponse>;
    fireEmergency(req: types.AlertsFireEmergencyRequest): Promise<types.AlertsFireEmergencyResponse>;
    subscribeRestock(req: types.AlertsSubscribeRestockRequest): Promise<types.AlertsSubscribeRestockResponse>;
}
export declare class VendorsClient {
    private client;
    constructor(client: FabricApiClient);
    sendSms(req: types.VendorsSendSmsRequest): Promise<types.VendorsSendSmsResponse>;
}
export declare class AuditClient {
    private client;
    constructor(client: FabricApiClient);
    getLogs(req: types.AuditGetLogsRequest): Promise<types.AuditGetLogsResponse>;
    getVendorLogs(req: types.AuditGetVendorLogsRequest): Promise<types.AuditGetVendorLogsResponse>;
}
export declare class PreferencesClient {
    private client;
    constructor(client: FabricApiClient);
    update(req: types.PreferencesUpdateRequest): Promise<types.PreferencesUpdateResponse>;
    unsubscribe(req: types.PreferencesUnsubscribeRequest): Promise<types.PreferencesUnsubscribeResponse>;
}
export declare class SequencesClient {
    private client;
    constructor(client: FabricApiClient);
    enroll(req: types.SequencesEnrollRequest): Promise<types.SequencesEnrollResponse>;
}
export declare class LocalizationClient {
    private client;
    constructor(client: FabricApiClient);
    translate(req: types.LocalizationTranslateRequest): Promise<types.LocalizationTranslateResponse>;
}
export declare class OrganizationsClient {
    private client;
    constructor(client: FabricApiClient);
    broadcast(req: types.OrganizationsBroadcastRequest): Promise<types.OrganizationsBroadcastResponse>;
}
export declare class IntegrationsClient {
    private client;
    constructor(client: FabricApiClient);
    sendSlackAction(req: types.IntegrationsSendSlackActionRequest): Promise<types.IntegrationsSendSlackActionResponse>;
    addChatWebhook(req: types.IntegrationsAddChatWebhookRequest): Promise<types.IntegrationsAddChatWebhookResponse>;
}
export declare class FirehoseClient {
    private client;
    constructor(client: FabricApiClient);
    subscribeDeliveryStatus(req: types.FirehoseSubscribeDeliveryStatusRequest): Promise<types.FirehoseSubscribeDeliveryStatusResponse>;
}
export declare class DevicesClient {
    private client;
    constructor(client: FabricApiClient);
    register(req: types.DevicesRegisterRequest): Promise<types.DevicesRegisterResponse>;
}
export declare class SmsClient {
    private client;
    constructor(client: FabricApiClient);
    send(req: types.SmsSendRequest): Promise<types.SmsSendResponse>;
}
export declare class TenantsClient {
    private client;
    constructor(client: FabricApiClient);
    updateLimits(req: types.TenantsUpdateLimitsRequest): Promise<types.TenantsUpdateLimitsResponse>;
}
export declare class ApprovalsClient {
    private client;
    constructor(client: FabricApiClient);
    request(req: types.ApprovalsRequestRequest): Promise<types.ApprovalsRequestResponse>;
}
export declare class BroadcastsClient {
    private client;
    constructor(client: FabricApiClient);
    send(req: types.BroadcastsSendRequest): Promise<types.BroadcastsSendResponse>;
}
export declare class SuppliersClient {
    private client;
    constructor(client: FabricApiClient);
    updateAlertConfig(req: types.SuppliersUpdateAlertConfigRequest): Promise<types.SuppliersUpdateAlertConfigResponse>;
}
export declare class SlaClient {
    private client;
    constructor(client: FabricApiClient);
    getBreaches(req: types.SlaGetBreachesRequest): Promise<types.SlaGetBreachesResponse>;
    getViolations(req: types.SlaGetViolationsRequest): Promise<types.SlaGetViolationsResponse>;
}
export declare class RfqClient {
    private client;
    constructor(client: FabricApiClient);
    addComment(req: types.RfqAddCommentRequest): Promise<types.RfqAddCommentResponse>;
}
export declare class UsersClient {
    private client;
    constructor(client: FabricApiClient);
    updateTimePreferences(req: types.UsersUpdateTimePreferencesRequest): Promise<types.UsersUpdateTimePreferencesResponse>;
}
export declare class TranslationsClient {
    private client;
    constructor(client: FabricApiClient);
    upload(req: types.TranslationsUploadRequest): Promise<types.TranslationsUploadResponse>;
}
export declare class AuthClient {
    private client;
    constructor(client: FabricApiClient);
    getDevices(req: types.AuthGetDevicesRequest): Promise<types.AuthGetDevicesResponse>;
    evaluateRisk(req: types.AuthEvaluateRiskRequest): Promise<types.AuthEvaluateRiskResponse>;
    initiatePasswordReset(req: types.AuthInitiatePasswordResetRequest): Promise<types.AuthInitiatePasswordResetResponse>;
    switchContext(req: types.AuthSwitchContextRequest): Promise<types.AuthSwitchContextResponse>;
}
export declare class TenantClient {
    private client;
    constructor(client: FabricApiClient);
    setSmtp(req: types.TenantSetSmtpRequest): Promise<types.TenantSetSmtpResponse>;
    create(req: types.TenantCreateRequest): Promise<types.TenantCreateResponse>;
    updateRateLimits(req: types.TenantUpdateRateLimitsRequest): Promise<types.TenantUpdateRateLimitsResponse>;
    initiateMigration(req: types.TenantInitiateMigrationRequest): Promise<types.TenantInitiateMigrationResponse>;
    createClone(req: types.TenantCreateCloneRequest): Promise<types.TenantCreateCloneResponse>;
    configureByok(req: types.TenantConfigureByokRequest): Promise<types.TenantConfigureByokResponse>;
    getQuotas(req: types.TenantGetQuotasRequest): Promise<types.TenantGetQuotasResponse>;
    setJwtConfig(req: types.TenantSetJwtConfigRequest): Promise<types.TenantSetJwtConfigResponse>;
    updateIpAllowlist(req: types.TenantUpdateIpAllowlistRequest): Promise<types.TenantUpdateIpAllowlistResponse>;
    revokeAllSessions(req: types.TenantRevokeAllSessionsRequest): Promise<types.TenantRevokeAllSessionsResponse>;
}
export declare class SiemClient {
    private client;
    constructor(client: FabricApiClient);
    setup(req: types.SiemSetupRequest): Promise<types.SiemSetupResponse>;
}
export declare class CartsClient {
    private client;
    constructor(client: FabricApiClient);
    collaborate(req: types.CartsCollaborateRequest): Promise<types.CartsCollaborateResponse>;
}
export declare class OpsClient {
    private client;
    constructor(client: FabricApiClient);
    getTenantTraces(req: types.OpsGetTenantTracesRequest): Promise<types.OpsGetTenantTracesResponse>;
    getSlowQueries(req: types.OpsGetSlowQueriesRequest): Promise<types.OpsGetSlowQueriesResponse>;
    getRateLimitPredictions(req: types.OpsGetRateLimitPredictionsRequest): Promise<types.OpsGetRateLimitPredictionsResponse>;
    getMigrationStatus(req: types.OpsGetMigrationStatusRequest): Promise<types.OpsGetMigrationStatusResponse>;
    trackEvent(req: types.OpsTrackEventRequest): Promise<types.OpsTrackEventResponse>;
    getLogs(req: types.OpsGetLogsRequest): Promise<types.OpsGetLogsResponse>;
    getWebhookHealth(req: types.OpsGetWebhookHealthRequest): Promise<types.OpsGetWebhookHealthResponse>;
    getCacheStatus(req: types.OpsGetCacheStatusRequest): Promise<types.OpsGetCacheStatusResponse>;
    getPiiIncidents(req: types.OpsGetPiiIncidentsRequest): Promise<types.OpsGetPiiIncidentsResponse>;
    replayDlq(req: types.OpsReplayDlqRequest): Promise<types.OpsReplayDlqResponse>;
    getMemoryHealth(req: types.OpsGetMemoryHealthRequest): Promise<types.OpsGetMemoryHealthResponse>;
    getDbPoolStats(req: types.OpsGetDbPoolStatsRequest): Promise<types.OpsGetDbPoolStatsResponse>;
    analyzeGraphqlQuery(req: types.OpsAnalyzeGraphqlQueryRequest): Promise<types.OpsAnalyzeGraphqlQueryResponse>;
    triggerRollback(req: types.OpsTriggerRollbackRequest): Promise<types.OpsTriggerRollbackResponse>;
    getReplicationLag(req: types.OpsGetReplicationLagRequest): Promise<types.OpsGetReplicationLagResponse>;
    getTieringPrediction(req: types.OpsGetTieringPredictionRequest): Promise<types.OpsGetTieringPredictionResponse>;
    getPayloadAnomalies(req: types.OpsGetPayloadAnomaliesRequest): Promise<types.OpsGetPayloadAnomaliesResponse>;
    getRuntimeTasks(req: types.OpsGetRuntimeTasksRequest): Promise<types.OpsGetRuntimeTasksResponse>;
    getQuarantinedWebhooks(req: types.OpsGetQuarantinedWebhooksRequest): Promise<types.OpsGetQuarantinedWebhooksResponse>;
    setDynamicLogLevel(req: types.OpsSetDynamicLogLevelRequest): Promise<types.OpsSetDynamicLogLevelResponse>;
    getDbLocks(req: types.OpsGetDbLocksRequest): Promise<types.OpsGetDbLocksResponse>;
    getCircuitBreakerStatus(req: types.OpsGetCircuitBreakerStatusRequest): Promise<types.OpsGetCircuitBreakerStatusResponse>;
    getJobHeatmap(req: types.OpsGetJobHeatmapRequest): Promise<types.OpsGetJobHeatmapResponse>;
    getLocalityAudit(req: types.OpsGetLocalityAuditRequest): Promise<types.OpsGetLocalityAuditResponse>;
    getEdgeColdStarts(req: types.OpsGetEdgeColdStartsRequest): Promise<types.OpsGetEdgeColdStartsResponse>;
}
export declare class CartClient {
    private client;
    constructor(client: FabricApiClient);
    splitMultiVendor(req: types.CartSplitMultiVendorRequest): Promise<types.CartSplitMultiVendorResponse>;
}
export declare class MarketplaceClient {
    private client;
    constructor(client: FabricApiClient);
    getVendorRiskScore(req: types.MarketplaceGetVendorRiskScoreRequest): Promise<types.MarketplaceGetVendorRiskScoreResponse>;
}
export declare class LedgerClient {
    private client;
    constructor(client: FabricApiClient);
    getVendorBalance(req: types.LedgerGetVendorBalanceRequest): Promise<types.LedgerGetVendorBalanceResponse>;
}
export declare class StorefrontClient {
    private client;
    constructor(client: FabricApiClient);
    getVendorTheme(req: types.StorefrontGetVendorThemeRequest): Promise<types.StorefrontGetVendorThemeResponse>;
}
export declare class FeaturesClient {
    private client;
    constructor(client: FabricApiClient);
    isEnabled(req: types.FeaturesIsEnabledRequest): Promise<types.FeaturesIsEnabledResponse>;
}
export declare class RolesClient {
    private client;
    constructor(client: FabricApiClient);
    getOptimizationInsights(req: types.RolesGetOptimizationInsightsRequest): Promise<types.RolesGetOptimizationInsightsResponse>;
}
export declare class SsoClient {
    private client;
    constructor(client: FabricApiClient);
    configure(req: types.SsoConfigureRequest): Promise<types.SsoConfigureResponse>;
    createJitMapping(req: types.SsoCreateJitMappingRequest): Promise<types.SsoCreateJitMappingResponse>;
}
export declare class ApiKeysClient {
    private client;
    constructor(client: FabricApiClient);
    create(req: types.ApiKeysCreateRequest): Promise<types.ApiKeysCreateResponse>;
}
export declare class DelegationClient {
    private client;
    constructor(client: FabricApiClient);
    assignAdmin(req: types.DelegationAssignAdminRequest): Promise<types.DelegationAssignAdminResponse>;
}
export declare class DataSharingClient {
    private client;
    constructor(client: FabricApiClient);
    create(req: types.DataSharingCreateRequest): Promise<types.DataSharingCreateResponse>;
}
export declare class PlatformClient {
    private client;
    constructor(client: FabricApiClient);
    getThreatIntel(req: types.PlatformGetThreatIntelRequest): Promise<types.PlatformGetThreatIntelResponse>;
}
export declare class M2mClient {
    private client;
    constructor(client: FabricApiClient);
    assumeRole(req: types.M2mAssumeRoleRequest): Promise<types.M2mAssumeRoleResponse>;
}
export declare class B2BClient {
    ai: AiClient;
    voice: VoiceClient;
    customers: CustomersClient;
    edge: EdgeClient;
    digitalTwin: DigitalTwinClient;
    catalog: CatalogClient;
    insights: InsightsClient;
    sales: SalesClient;
    procurement: ProcurementClient;
    contracts: ContractsClient;
    pricing: PricingClient;
    fraud: FraudClient;
    iot: IotClient;
    search: SearchClient;
    tax: TaxClient;
    analytics: AnalyticsClient;
    inventory: InventoryClient;
    dashboards: DashboardsClient;
    exports: ExportsClient;
    warehouse: WarehouseClient;
    ml: MlClient;
    events: EventsClient;
    data: DataClient;
    compliance: ComplianceClient;
    dataQuality: DataQualityClient;
    security: SecurityClient;
    federation: FederationClient;
    compute: ComputeClient;
    orders: OrdersClient;
    segments: SegmentsClient;
    accounts: AccountsClient;
    ingest: IngestClient;
    crm: CrmClient;
    reports: ReportsClient;
    vault: VaultClient;
    finance: FinanceClient;
    dataLake: DataLakeClient;
    schema: SchemaClient;
    quotas: QuotasClient;
    transactions: TransactionsClient;
    streams: StreamsClient;
    etl: EtlClient;
    sagas: SagasClient;
    identity: IdentityClient;
    billing: BillingClient;
    system: SystemClient;
    monitoring: MonitoringClient;
    cleanRoom: CleanRoomClient;
    infrastructure: InfrastructureClient;
    growth: GrowthClient;
    campaigns: CampaignsClient;
    quotes: QuotesClient;
    reps: RepsClient;
    abm: AbmClient;
    subscriptions: SubscriptionsClient;
    surveys: SurveysClient;
    commissions: CommissionsClient;
    promotions: PromotionsClient;
    cdp: CdpClient;
    affiliates: AffiliatesClient;
    recommendations: RecommendationsClient;
    marketing: MarketingClient;
    loyalty: LoyaltyClient;
    notifications: NotificationsClient;
    websockets: WebsocketsClient;
    emails: EmailsClient;
    templates: TemplatesClient;
    webhooks: WebhooksClient;
    push: PushClient;
    workflows: WorkflowsClient;
    alerts: AlertsClient;
    vendors: VendorsClient;
    audit: AuditClient;
    preferences: PreferencesClient;
    sequences: SequencesClient;
    localization: LocalizationClient;
    organizations: OrganizationsClient;
    integrations: IntegrationsClient;
    firehose: FirehoseClient;
    devices: DevicesClient;
    sms: SmsClient;
    tenants: TenantsClient;
    approvals: ApprovalsClient;
    broadcasts: BroadcastsClient;
    suppliers: SuppliersClient;
    sla: SlaClient;
    rfq: RfqClient;
    users: UsersClient;
    translations: TranslationsClient;
    auth: AuthClient;
    tenant: TenantClient;
    siem: SiemClient;
    carts: CartsClient;
    ops: OpsClient;
    cart: CartClient;
    marketplace: MarketplaceClient;
    ledger: LedgerClient;
    storefront: StorefrontClient;
    features: FeaturesClient;
    roles: RolesClient;
    sso: SsoClient;
    apiKeys: ApiKeysClient;
    delegation: DelegationClient;
    dataSharing: DataSharingClient;
    platform: PlatformClient;
    m2m: M2mClient;
    constructor(opts: {
        apiKey: string;
        baseUrl?: string;
    });
}
