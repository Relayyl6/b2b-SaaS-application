import { FabricApiClient } from './api';
import * as types from './types';
export declare class SupportClient {
    private client;
    constructor(client: FabricApiClient);
    triageTicket(req: types.AiSupportTriageRequest): Promise<types.AiSupportTriageResponse>;
    createSupportCategory(req: types.TicketCategory): Promise<types.CategoryCreatedResponse>;
    listSupportCategories(): Promise<types.TicketCategory[]>;
    triageWebhook(req: any): Promise<types.TicketProcessedResponse>;
    getTriageAnalytics(period?: string): Promise<types.TriageAnalyticsResponse>;
}
