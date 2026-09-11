import re

with open('analytics/src/main.rs', 'r') as f:
    content = f.read()

paths_to_add = [
    'handlers::ai_evaluate_fraud_risk',
    'handlers::ai_get_demand_forecast',
    'handlers::ai_get_churn_risk',
    'handlers::ai_score_image_quality',
    'handlers::ai_get_recommendations',
    'handlers::crm_score_lead',
    'handlers::crm_trigger_cart_recovery',
    'handlers::crm_predict_churn',
    'handlers::catalog_auto_tag_image',
    'handlers::catalog_semantic_search',
    'handlers::catalog_get_cross_sells',
    'handlers::crm_calculate_lead_score',
    'handlers::crm_setup_contract_alert',
    'handlers::catalog_configure_partitioning',
    'handlers::catalog_build_personalized_index'
]

for p in paths_to_add:
    if p not in content:
        content = content.replace(
            'handlers::ai_semantic_search,',
            f'{p},\n          handlers::ai_semantic_search,'
        )

with open('analytics/src/main.rs', 'w') as f:
    f.write(content)
