var __awaiter = (this && this.__awaiter) || function (thisArg, _arguments, P, generator) {
    function adopt(value) { return value instanceof P ? value : new P(function (resolve) { resolve(value); }); }
    return new (P || (P = Promise))(function (resolve, reject) {
        function fulfilled(value) { try { step(generator.next(value)); } catch (e) { reject(e); } }
        function rejected(value) { try { step(generator["throw"](value)); } catch (e) { reject(e); } }
        function step(result) { result.done ? resolve(result.value) : adopt(result.value).then(fulfilled, rejected); }
        step((generator = generator.apply(thisArg, _arguments || [])).next());
    });
};
export class AiClient {
    evaluateAbandonment(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/marketing/abandonment-action', req);
        });
    }
    constructor(client) {
        this.client = client;
    }
    semanticSearch(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/semantic-search', req);
        });
    }
    getDynamicPrice(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/dynamic-price', req);
        });
    }
    getInventoryForecast(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/inventory-forecast', req);
        });
    }
    evaluateFraudRisk(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/fraud-risk', req);
        });
    }
    getDemandForecast(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/demand-forecast', req);
        });
    }
    getChurnRisk(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/churn-risk', req);
        });
    }
    scoreImageQuality(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/image-quality', req);
        });
    }
    getRecommendations(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/ai/recommendations', req);
        });
    }
}
