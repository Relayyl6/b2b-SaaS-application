const fs = require('fs');
const code = \import { FabricApiClient } from './api';
import * as types from './types';

export class RfqClient {
  constructor(private client: FabricApiClient) {}

  async create(req: types.CreateRfqRequest): Promise<types.RfqRequest> {
    return this.client.request('POST', '/api/v1/commerce/rfqs', req);
  }

  async list(query?: types.RfqListQuery): Promise<types.RfqRequest[]> {
    return this.client.request('GET', '/api/v1/commerce/rfqs', query);
  }

  async get(id: string): Promise<types.RfqRequest> {
    return this.client.request('GET', \\\/api/v1/commerce/rfqs/\\\\\\);
  }

  async update(id: string, req: types.UpdateRfqRequest): Promise<types.RfqRequest> {
    return this.client.request('PATCH', \\\/api/v1/commerce/rfqs/\\\\\\, req);
  }

  async submit(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/\\\/submit\\\, req);
  }

  async approve(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/\\\/approve\\\, req);
  }

  async reject(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/\\\/reject\\\, req);
  }

  async cancel(id: string, req: types.SubmitReasonRequest): Promise<types.RfqRequest> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/\\\/cancel\\\, req);
  }

  async createQuote(id: string, req: types.CreateQuoteRequest): Promise<types.RfqQuote> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/\\\/quotes\\\, req);
  }

  async submitQuote(quoteId: string, req: types.SubmitReasonRequest): Promise<types.RfqQuote> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/quotes/\\\/submit\\\, req);
  }

  async acceptQuote(quoteId: string, req: types.SubmitReasonRequest): Promise<types.RfqQuote> {
    return this.client.request('POST', \\\/api/v1/commerce/rfqs/quotes/\\\/accept\\\, req);
  }

  async getAuditLog(id: string): Promise<types.RfqAuditLog[]> {
    return this.client.request('GET', \\\/api/v1/commerce/rfqs/\\\/audit-log\\\);
  }
}\;
fs.writeFileSync('src/rfq_client.ts', code);
