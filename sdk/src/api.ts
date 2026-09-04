
export class FabricApiClient {
  private apiKey: string;
  private baseUrl: string;

  constructor(opts: { apiKey: string, baseUrl?: string }) {
    this.apiKey = opts.apiKey;
    this.baseUrl = opts.baseUrl || 'http://localhost:8080';
  }

  async request(method: string, path: string, body?: any) {
    const res = await fetch(this.baseUrl + path, {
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
  }
}
