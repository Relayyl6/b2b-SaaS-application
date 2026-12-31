import { FabricApiClient } from './api';
export declare class InventoryClient {
    private client;
    constructor(client: FabricApiClient);
    getHistory(req: any): Promise<any>;
    getForecast(req: any): Promise<any>;
}
