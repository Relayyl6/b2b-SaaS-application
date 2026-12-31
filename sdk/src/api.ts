
export class FabricApiClient {
  private apiKey: string;
  private baseUrl: string;
  private tenantId?: string;

  constructor(opts: { apiKey: string, baseUrl?: string, tenantId?: string }) {
    this.apiKey = opts.apiKey;
    this.baseUrl = opts.baseUrl || 'http://localhost:8080';
    this.tenantId = opts.tenantId;
  }

  async request(method: string, path: string, body?: any) {
    const headers: Record<string, string> = {
      'Content-Type': 'application/json',
      'Authorization': 'Bearer ' + this.apiKey
    };
    if (this.tenantId) {
      headers['x-tenant-id'] = this.tenantId;
    }

    const res = await fetch(this.baseUrl + path, {
      method,
      headers,
      body: body && method !== 'GET' ? JSON.stringify(body) : undefined
    });
    if (!res.ok) {
      throw new Error('API Error: ' + res.status + ' ' + res.statusText);
    }
    return res.json();
  }
}
