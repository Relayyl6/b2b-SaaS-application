import { FabricApiClient } from './api';
import * as types from './types';
export declare class RfqClient {
    private client;
    constructor(client: FabricApiClient);
    create(req: types.CreateRfqRequest): Promise<types.RfqRequest>;
    list(query?: types.RfqListQuery): Promise<types.RfqRequest[]>;
    get(id: string): Promise<types.RfqRequest>;
    update(id: string, req: types.UpdateRfqRequest): Promise<types.RfqRequest>;
    submit(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest>;
    approve(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest>;
    reject(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest>;
    cancel(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest>;
    createQuote(id: string, req: types.CreateQuoteRequest): Promise<types.RfqQuote>;
    submitQuote(quoteId: string, req: types.SubmitReasonRequest): Promise<types.RfqQuote>;
    acceptQuote(quoteId: string, req: types.SubmitReasonRequest): Promise<types.RfqQuote>;
    getAuditLog(id: string): Promise<types.RfqAuditLog[]>;
}
