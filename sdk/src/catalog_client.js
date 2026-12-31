var __awaiter = (this && this.__awaiter) || function (thisArg, _arguments, P, generator) {
    function adopt(value) { return value instanceof P ? value : new P(function (resolve) { resolve(value); }); }
    return new (P || (P = Promise))(function (resolve, reject) {
        function fulfilled(value) { try { step(generator.next(value)); } catch (e) { reject(e); } }
        function rejected(value) { try { step(generator["throw"](value)); } catch (e) { reject(e); } }
        function step(result) { result.done ? resolve(result.value) : adopt(result.value).then(fulfilled, rejected); }
        step((generator = generator.apply(thisArg, _arguments || [])).next());
    });
};
export class CatalogClient {
    constructor(client) {
        this.client = client;
    }
    autoTagImage(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/catalog/auto-tag', req);
        });
    }
    semanticSearch(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/catalog/search', req);
        });
    }
    configurePartitioning(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/catalog/partitioning', req);
        });
    }
    getCrossSells(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/catalog/cross-sells', req);
        });
    }
    buildPersonalizedIndex(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/catalog/personalized-index', req);
        });
    }
}
