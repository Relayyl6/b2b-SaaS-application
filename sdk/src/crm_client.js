var __awaiter = (this && this.__awaiter) || function (thisArg, _arguments, P, generator) {
    function adopt(value) { return value instanceof P ? value : new P(function (resolve) { resolve(value); }); }
    return new (P || (P = Promise))(function (resolve, reject) {
        function fulfilled(value) { try { step(generator.next(value)); } catch (e) { reject(e); } }
        function rejected(value) { try { step(generator["throw"](value)); } catch (e) { reject(e); } }
        function step(result) { result.done ? resolve(result.value) : adopt(result.value).then(fulfilled, rejected); }
        step((generator = generator.apply(thisArg, _arguments || [])).next());
    });
};
export class CrmClient {
    constructor(client) {
        this.client = client;
    }
    scoreLead(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/score-lead', req);
        });
    }
    triggerCartRecovery(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/cart-recovery', req);
        });
    }
    analyzeCsat(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/analyze-csat', req);
        });
    }
    predictChurn(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/predict-churn', req);
        });
    }
    adjustNetTerms(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/adjust-net-terms', req);
        });
    }
    launchCampaign(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/growth/launch-campaign', req);
        });
    }
    triggerSync(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/trigger-sync', req);
        });
    }
    issueWalletCredit(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/issue-wallet-credit', req);
        });
    }
    setupContractAlert(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/crm/setup-contract-alert', req);
        });
    }
}
