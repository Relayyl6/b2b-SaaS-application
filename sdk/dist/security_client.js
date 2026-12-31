"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.SecurityClient = void 0;
class SecurityClient {
    constructor(client) {
        this.client = client;
    }
    // ── Retention Policies ─────────────────────────────────────────────────
    async createRetentionPolicy(req) {
        return this.client.request('POST', '/api/v1/security/compliance/retention', req);
    }
    async listRetentionPolicies() {
        return this.client.request('GET', '/api/v1/security/compliance/retention');
    }
    async getRetentionPolicy(id) {
        return this.client.request('GET', `/api/v1/security/compliance/retention/${id}`);
    }
    async updateRetentionPolicy(id, req) {
        return this.client.request('PATCH', `/api/v1/security/compliance/retention/${id}`, req);
    }
    async deleteRetentionPolicy(id) {
        return this.client.request('DELETE', `/api/v1/security/compliance/retention/${id}`);
    }
    // ── Data Masking Jobs ──────────────────────────────────────────────────
    async triggerMaskingJob(req) {
        return this.client.request('POST', '/api/v1/security/compliance/mask', req);
    }
    async listMaskingJobs() {
        return this.client.request('GET', '/api/v1/security/compliance/mask/jobs');
    }
    async getMaskingJob(id) {
        return this.client.request('GET', `/api/v1/security/compliance/mask/jobs/${id}`);
    }
    async deleteMaskingJob(id) {
        return this.client.request('DELETE', `/api/v1/security/compliance/mask/jobs/${id}`);
    }
    // ── Encryption Configs ─────────────────────────────────────────────────
    async createEncryptionColumn(req) {
        return this.client.request('POST', '/api/v1/security/encryption/columns', req);
    }
    async listEncryptionConfigs() {
        return this.client.request('GET', '/api/v1/security/encryption/configs');
    }
    async getEncryptionConfig(id) {
        return this.client.request('GET', `/api/v1/security/encryption/configs/${id}`);
    }
    async updateEncryptionConfig(id, req) {
        return this.client.request('PATCH', `/api/v1/security/encryption/configs/${id}`, req);
    }
    async deleteEncryptionConfig(id) {
        return this.client.request('DELETE', `/api/v1/security/encryption/configs/${id}`);
    }
    // ── Vault Tokens ───────────────────────────────────────────────────────
    async tokenize(req) {
        return this.client.request('POST', '/api/v1/security/vault/tokenize', req);
    }
    async listVaultTokens() {
        return this.client.request('GET', '/api/v1/security/vault/tokens');
    }
    async getVaultToken(id) {
        return this.client.request('GET', `/api/v1/security/vault/tokens/${id}`);
    }
    async deleteVaultToken(id) {
        return this.client.request('DELETE', `/api/v1/security/vault/tokens/${id}`);
    }
    // ── Identity Profiles ──────────────────────────────────────────────────
    async resolveIdentity(req) {
        return this.client.request('POST', '/api/v1/security/identity/resolve', req);
    }
    async listIdentityProfiles() {
        return this.client.request('GET', '/api/v1/security/identity/profiles');
    }
    async getIdentityProfile(id) {
        return this.client.request('GET', `/api/v1/security/identity/profiles/${id}`);
    }
    async updateIdentityProfile(id, req) {
        return this.client.request('PATCH', `/api/v1/security/identity/profiles/${id}`, req);
    }
    async deleteIdentityProfile(id) {
        return this.client.request('DELETE', `/api/v1/security/identity/profiles/${id}`);
    }
    // ── CDP Profiles ───────────────────────────────────────────────────────
    async resolveCdp(req) {
        return this.client.request('POST', '/api/v1/security/cdp/resolve', req);
    }
    async listCdpProfiles() {
        return this.client.request('GET', '/api/v1/security/cdp/profiles');
    }
    async getCdpProfile(id) {
        return this.client.request('GET', `/api/v1/security/cdp/profiles/${id}`);
    }
    async deleteCdpProfile(id) {
        return this.client.request('DELETE', `/api/v1/security/cdp/profiles/${id}`);
    }
    // ── Residency Policies ─────────────────────────────────────────────────
    async createResidencyPolicy(req) {
        return this.client.request('POST', '/api/v1/security/residency/policies', req);
    }
    async listResidencyPolicies() {
        return this.client.request('GET', '/api/v1/security/residency/policies');
    }
    async getResidencyPolicy(id) {
        return this.client.request('GET', `/api/v1/security/residency/policies/${id}`);
    }
    async updateResidencyPolicy(id, req) {
        return this.client.request('PATCH', `/api/v1/security/residency/policies/${id}`, req);
    }
    async deleteResidencyPolicy(id) {
        return this.client.request('DELETE', `/api/v1/security/residency/policies/${id}`);
    }
}
exports.SecurityClient = SecurityClient;
