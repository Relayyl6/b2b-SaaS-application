var __awaiter = (this && this.__awaiter) || function (thisArg, _arguments, P, generator) {
    function adopt(value) { return value instanceof P ? value : new P(function (resolve) { resolve(value); }); }
    return new (P || (P = Promise))(function (resolve, reject) {
        function fulfilled(value) { try { step(generator.next(value)); } catch (e) { reject(e); } }
        function rejected(value) { try { step(generator["throw"](value)); } catch (e) { reject(e); } }
        function step(result) { result.done ? resolve(result.value) : adopt(result.value).then(fulfilled, rejected); }
        step((generator = generator.apply(thisArg, _arguments || [])).next());
    });
};
export class FabricApiClient {
    constructor(opts) {
        this.apiKey = opts.apiKey;
        this.baseUrl = opts.baseUrl || 'http://localhost:8080';
    }
    request(method, path, body) {
        return __awaiter(this, void 0, void 0, function* () {
            const res = yield fetch(this.baseUrl + path, {
                method,
                headers: {
                    'Content-Type': 'application/json',
                    'Authorization': 'Bearer ' + this.apiKey
                },
                body: body && method !== 'GET' ? JSON.stringify(body) : undefined
            });
            if (!res.ok) {
                throw new Error('API Error: ' + res.status + ' ' + res.statusText);
            }
            return res.json();
        });
    }
}
