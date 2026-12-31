var __awaiter = (this && this.__awaiter) || function (thisArg, _arguments, P, generator) {
    function adopt(value) { return value instanceof P ? value : new P(function (resolve) { resolve(value); }); }
    return new (P || (P = Promise))(function (resolve, reject) {
        function fulfilled(value) { try { step(generator.next(value)); } catch (e) { reject(e); } }
        function rejected(value) { try { step(generator["throw"](value)); } catch (e) { reject(e); } }
        function step(result) { result.done ? resolve(result.value) : adopt(result.value).then(fulfilled, rejected); }
        step((generator = generator.apply(thisArg, _arguments || [])).next());
    });
};
export class OrdersClient {
    constructor(client) {
        this.client = client;
    }
    getHistory(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/orders/history', req);
        });
    }
    getTrace(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/orders/trace', req);
        });
    }
    scheduleReplenishment(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/orders/replenish', req);
        });
    }
    sendApprovalNudge(req) {
        return __awaiter(this, void 0, void 0, function* () {
            return this.client.request('POST', '/api/v1/orders/nudge', req);
        });
    }
}
