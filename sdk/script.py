import re

with open('src/types.ts', 'r') as f:
    content = f.read()

new_types = '''
export type CrmAdjustNetTermsRequest = components['schemas']['CrmAdjustNetTermsRequest'];
export type CrmAdjustNetTermsResponse = components['schemas']['CrmAdjustNetTermsResponse'];
export type GrowthLaunchCampaignRequest = components['schemas']['GrowthLaunchCampaignRequest'];
export type GrowthLaunchCampaignResponse = components['schemas']['GrowthLaunchCampaignResponse'];
export type CrmTriggerSyncRequest = components['schemas']['CrmTriggerSyncRequest'];
export type CrmTriggerSyncResponse = components['schemas']['CrmTriggerSyncResponse'];
export type CrmAnalyzeCsatRequest = components['schemas']['CrmAnalyzeCsatRequest'];
export type CrmAnalyzeCsatResponse = components['schemas']['CrmAnalyzeCsatResponse'];
export type CrmIssueWalletCreditRequest = components['schemas']['CrmIssueWalletCreditRequest'];
export type CrmIssueWalletCreditResponse = components['schemas']['CrmIssueWalletCreditResponse'];
export type CatalogGenerate3DAssetRequest = components['schemas']['CatalogGenerate3DAssetRequest'];
export type CatalogGenerate3DAssetResponse = components['schemas']['CatalogGenerate3DAssetResponse'];
'''

if 'CrmAdjustNetTermsRequest' not in content:
    content += '\n' + new_types

with open('src/types.ts', 'w') as f:
    f.write(content)
