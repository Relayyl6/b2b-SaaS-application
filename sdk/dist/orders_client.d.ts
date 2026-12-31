import { FabricApiClient } from './api';
export declare class OrdersClient {
    private client;
    constructor(client: FabricApiClient);
    getHistory(req: any): Promise<any>;
    getTrace(req: any): Promise<any>;
    scheduleReplenishment(req: any): Promise<any>;
    sendApprovalNudge(req: any): Promise<any>;
}
