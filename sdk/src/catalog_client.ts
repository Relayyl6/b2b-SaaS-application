import { FabricApiClient } from './api';
import * as types from './types';

export class CatalogClient {
  constructor(private client: FabricApiClient) {}

  async autoTagImage(req: types.CatalogAutoTagImageRequest): Promise<types.CatalogAutoTagImageResponse> {
    return this.client.request('POST', '/api/v1/catalog/auto-tag', req);
  }

  async semanticSearch(req: types.CatalogSemanticSearchRequest): Promise<types.CatalogSemanticSearchResponse> {
    return this.client.request('POST', '/api/v1/catalog/search', req);
  }

  async configurePartitioning(req: types.CatalogConfigurePartitioningRequest): Promise<types.CatalogConfigurePartitioningResponse> {
    return this.client.request('POST', '/api/v1/catalog/partitioning', req);
  }

  async getCrossSells(req: types.CatalogGetCrossSellsRequest): Promise<types.CatalogGetCrossSellsResponse> {
    return this.client.request('POST', '/api/v1/catalog/cross-sells', req);
  }

  async buildPersonalizedIndex(req: types.CatalogBuildPersonalizedIndexRequest): Promise<types.CatalogBuildPersonalizedIndexResponse> {
    return this.client.request('POST', '/api/v1/catalog/personalized-index', req);
  }
}
