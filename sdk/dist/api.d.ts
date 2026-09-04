export declare class FabricApiClient {
    private apiKey;
    private baseUrl;
    constructor(opts: {
        apiKey: string;
        baseUrl?: string;
    });
    request(method: string, path: string, body?: any): Promise<any>;
}
