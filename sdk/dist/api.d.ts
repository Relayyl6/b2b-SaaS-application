export declare class FabricApiClient {
    private apiKey;
    private baseUrl;
    private tenantId?;
    constructor(opts: {
        apiKey: string;
        baseUrl?: string;
        tenantId?: string;
    });
    request(method: string, path: string, body?: any): Promise<any>;
}
