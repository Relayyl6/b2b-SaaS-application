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
export declare class SecurityClient {
    private client;
    constructor(client: FabricApiClient);
    createRetentionPolicy(req: {
        policy_name: string;
        target_table: string;
        retention_days: number;
        action_type?: string;
    }): Promise<RetentionPolicy>;
    listRetentionPolicies(): Promise<{
        items: RetentionPolicy[];
        total: number;
    }>;
    getRetentionPolicy(id: string): Promise<RetentionPolicy>;
    updateRetentionPolicy(id: string, req: {
        retention_days?: number;
        action_type?: string;
        is_active?: boolean;
    }): Promise<any>;
    deleteRetentionPolicy(id: string): Promise<void>;
    triggerMaskingJob(req: {
        table_name: string;
        column_name: string;
        masking_rule?: string;
    }): Promise<MaskingJob>;
    listMaskingJobs(): Promise<{
        items: MaskingJob[];
        total: number;
    }>;
    getMaskingJob(id: string): Promise<MaskingJob>;
    deleteMaskingJob(id: string): Promise<void>;
    createEncryptionColumn(req: {
        table: string;
        column: string;
        algorithm?: string;
    }): Promise<any>;
    listEncryptionConfigs(): Promise<{
        items: any[];
        total: number;
    }>;
    getEncryptionConfig(id: string): Promise<any>;
    updateEncryptionConfig(id: string, req: {
        algorithm?: string;
        is_active?: boolean;
    }): Promise<any>;
    deleteEncryptionConfig(id: string): Promise<void>;
    tokenize(req: {
        data: Record<string, any>;
        ttl_seconds?: number;
        token_type?: string;
    }): Promise<{
        token: string;
        expires_at: string;
    }>;
    listVaultTokens(): Promise<{
        items: any[];
        total: number;
    }>;
    getVaultToken(id: string): Promise<any>;
    deleteVaultToken(id: string): Promise<void>;
    resolveIdentity(req: {
        primary_identifier: string;
        identity_type?: string;
        traits?: Record<string, any>;
    }): Promise<IdentityProfile>;
    listIdentityProfiles(): Promise<{
        items: IdentityProfile[];
        total: number;
    }>;
    getIdentityProfile(id: string): Promise<IdentityProfile>;
    updateIdentityProfile(id: string, req: {
        verified?: boolean;
        traits?: Record<string, any>;
    }): Promise<any>;
    deleteIdentityProfile(id: string): Promise<void>;
    resolveCdp(req: {
        external_id: string;
        segments?: string[];
        audience_attributes?: Record<string, any>;
        consent_status?: string;
    }): Promise<any>;
    listCdpProfiles(): Promise<{
        items: any[];
        total: number;
    }>;
    getCdpProfile(id: string): Promise<any>;
    deleteCdpProfile(id: string): Promise<void>;
    createResidencyPolicy(req: {
        region: string;
        allowed_jurisdictions: string[];
        data_classification?: string;
        is_enforced?: boolean;
    }): Promise<ResidencyPolicy>;
    listResidencyPolicies(): Promise<{
        items: ResidencyPolicy[];
        total: number;
    }>;
    getResidencyPolicy(id: string): Promise<ResidencyPolicy>;
    updateResidencyPolicy(id: string, req: {
        allowed_jurisdictions?: string[];
        is_enforced?: boolean;
    }): Promise<any>;
    deleteResidencyPolicy(id: string): Promise<void>;
}
