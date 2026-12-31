import { FabricApiClient } from './api';

export interface RetentionPolicy {
  id: string;
  policy_name: string;
  target_table: string;
  retention_days: number;
  action_type: string;
  is_active: boolean;
  created_at: string;
}

export interface MaskingJob {
  id: string;
  table_name: string;
  column_name: string;
  masking_rule: string;
  status: string;
  records_masked: number;
  created_at: string;
}

export interface IdentityProfile {
  id: string;
  primary_identifier: string;
  identity_type: string;
  verified: boolean;
  traits: Record<string, any>;
  created_at: string;
}

export interface ResidencyPolicy {
  id: string;
  region: string;
  allowed_jurisdictions: string[];
  data_classification: string;
  is_enforced: boolean;
  created_at: string;
}

export class SecurityClient {
  constructor(private client: FabricApiClient) {}

  // ── Retention Policies ─────────────────────────────────────────────────
  async createRetentionPolicy(req: { policy_name: string; target_table: string; retention_days: number; action_type?: string }): Promise<RetentionPolicy> {
    return this.client.request('POST', '/api/v1/security/compliance/retention', req);
  }

  async listRetentionPolicies(): Promise<{ items: RetentionPolicy[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/compliance/retention');
  }

  async getRetentionPolicy(id: string): Promise<RetentionPolicy> {
    return this.client.request('GET', `/api/v1/security/compliance/retention/${id}`);
  }

  async updateRetentionPolicy(id: string, req: { retention_days?: number; action_type?: string; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/security/compliance/retention/${id}`, req);
  }

  async deleteRetentionPolicy(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/compliance/retention/${id}`);
  }

  // ── Data Masking Jobs ──────────────────────────────────────────────────
  async triggerMaskingJob(req: { table_name: string; column_name: string; masking_rule?: string }): Promise<MaskingJob> {
    return this.client.request('POST', '/api/v1/security/compliance/mask', req);
  }

  async listMaskingJobs(): Promise<{ items: MaskingJob[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/compliance/mask/jobs');
  }

  async getMaskingJob(id: string): Promise<MaskingJob> {
    return this.client.request('GET', `/api/v1/security/compliance/mask/jobs/${id}`);
  }

  async deleteMaskingJob(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/compliance/mask/jobs/${id}`);
  }

  // ── Encryption Configs ─────────────────────────────────────────────────
  async createEncryptionColumn(req: { table: string; column: string; algorithm?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/security/encryption/columns', req);
  }

  async listEncryptionConfigs(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/encryption/configs');
  }

  async getEncryptionConfig(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/security/encryption/configs/${id}`);
  }

  async updateEncryptionConfig(id: string, req: { algorithm?: string; is_active?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/security/encryption/configs/${id}`, req);
  }

  async deleteEncryptionConfig(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/encryption/configs/${id}`);
  }

  // ── Vault Tokens ───────────────────────────────────────────────────────
  async tokenize(req: { data: Record<string, any>; ttl_seconds?: number; token_type?: string }): Promise<{ token: string; expires_at: string }> {
    return this.client.request('POST', '/api/v1/security/vault/tokenize', req);
  }

  async listVaultTokens(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/vault/tokens');
  }

  async getVaultToken(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/security/vault/tokens/${id}`);
  }

  async deleteVaultToken(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/vault/tokens/${id}`);
  }

  // ── Identity Profiles ──────────────────────────────────────────────────
  async resolveIdentity(req: { primary_identifier: string; identity_type?: string; traits?: Record<string, any> }): Promise<IdentityProfile> {
    return this.client.request('POST', '/api/v1/security/identity/resolve', req);
  }

  async listIdentityProfiles(): Promise<{ items: IdentityProfile[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/identity/profiles');
  }

  async getIdentityProfile(id: string): Promise<IdentityProfile> {
    return this.client.request('GET', `/api/v1/security/identity/profiles/${id}`);
  }

  async updateIdentityProfile(id: string, req: { verified?: boolean; traits?: Record<string, any> }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/security/identity/profiles/${id}`, req);
  }

  async deleteIdentityProfile(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/identity/profiles/${id}`);
  }

  // ── CDP Profiles ───────────────────────────────────────────────────────
  async resolveCdp(req: { external_id: string; segments?: string[]; audience_attributes?: Record<string, any>; consent_status?: string }): Promise<any> {
    return this.client.request('POST', '/api/v1/security/cdp/resolve', req);
  }

  async listCdpProfiles(): Promise<{ items: any[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/cdp/profiles');
  }

  async getCdpProfile(id: string): Promise<any> {
    return this.client.request('GET', `/api/v1/security/cdp/profiles/${id}`);
  }

  async deleteCdpProfile(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/cdp/profiles/${id}`);
  }

  // ── Residency Policies ─────────────────────────────────────────────────
  async createResidencyPolicy(req: { region: string; allowed_jurisdictions: string[]; data_classification?: string; is_enforced?: boolean }): Promise<ResidencyPolicy> {
    return this.client.request('POST', '/api/v1/security/residency/policies', req);
  }

  async listResidencyPolicies(): Promise<{ items: ResidencyPolicy[]; total: number }> {
    return this.client.request('GET', '/api/v1/security/residency/policies');
  }

  async getResidencyPolicy(id: string): Promise<ResidencyPolicy> {
    return this.client.request('GET', `/api/v1/security/residency/policies/${id}`);
  }

  async updateResidencyPolicy(id: string, req: { allowed_jurisdictions?: string[]; is_enforced?: boolean }): Promise<any> {
    return this.client.request('PATCH', `/api/v1/security/residency/policies/${id}`, req);
  }

  async deleteResidencyPolicy(id: string): Promise<void> {
    return this.client.request('DELETE', `/api/v1/security/residency/policies/${id}`);
  }
}
