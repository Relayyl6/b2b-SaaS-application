import { FabricApiClient } from './api';
import * as types from './types';
export declare class SalesClient {
    private client;
    constructor(client: FabricApiClient);
    /**
     * Predictive Lead Scoring for B2B Sales
     */
    scoreLead(req: types.ScoreLeadRequest): Promise<types.ScoreLeadResponse>;
}
