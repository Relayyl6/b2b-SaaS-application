import pathlib, re

text = pathlib.Path("analytics/src/recommendations.rs").read_text(encoding="utf-8")

# Fix 1: get_trending_recommendations
text = re.sub(
    r"Ok\(HttpResponse::Ok\(\)\.json\(RecommendationsResponse\s*\{\s*algorithm_version:\s*\"v4\.0_trending\"\.to_string\(\),\s*algorithm:\s*RecommendationAlgorithm::Trending,\s*items,\s*pagination:\s*PaginationInfo\s*\{\s*limit,\s*offset:\s*0,\s*total:\s*items\.len\(\)\s*as\s*i64,\s*pages:\s*1,\s*\},\s*metadata:\s*RecommendationMetadata\s*\{.*?\},\s*\}\)\)",
    """let total = items.len() as i64;
    Ok(HttpResponse::Ok().json(RecommendationsResponse {
        algorithm_version: "v4.0_trending".to_string(),
        algorithm: RecommendationAlgorithm::Trending,
        items,
        pagination: PaginationInfo {
            limit,
            offset: 0,
            total,
            pages: 1,
        },
        metadata: RecommendationMetadata {
            computation_time_ms: 0,
            cache_hit: false,
            alternative_count: 0,
            algorithm_version: "v4.0_trending".to_string(),
            model_metadata: None,
        },
    }))""", text, flags=re.DOTALL)

# Fix 1 for get_similar_products
text = re.sub(
    r"Ok\(HttpResponse::Ok\(\)\.json\(RecommendationsResponse\s*\{\s*algorithm_version:\s*\"v4\.0_similar\"\.to_string\(\),\s*algorithm:\s*RecommendationAlgorithm::ContentBased,\s*items,\s*pagination:\s*PaginationInfo\s*\{\s*limit,\s*offset:\s*0,\s*total:\s*items\.len\(\)\s*as\s*i64,\s*pages:\s*1,\s*\},\s*metadata:\s*RecommendationMetadata\s*\{.*?\},\s*\}\)\)",
    """let total = items.len() as i64;
    Ok(HttpResponse::Ok().json(RecommendationsResponse {
        algorithm_version: "v4.0_similar".to_string(),
        algorithm: RecommendationAlgorithm::ContentBased,
        items,
        pagination: PaginationInfo {
            limit,
            offset: 0,
            total,
            pages: 1,
        },
        metadata: RecommendationMetadata {
            computation_time_ms: 0,
            cache_hit: false,
            alternative_count: 0,
            algorithm_version: "v4.0_similar".to_string(),
            model_metadata: None,
        },
    }))""", text, flags=re.DOTALL)

# Fix 2: ROW_NUMBER() OVER (ORDER BY sp.similarity DESC) as rank
text = re.sub(
    r"1\s*as\s*rank\s+FROM\s+similar_products\s+sp",
    r"ROW_NUMBER() OVER (ORDER BY sp.similarity DESC) as rank\n        FROM similar_products sp",
    text
)

pathlib.Path("analytics/src/recommendations.rs").write_text(text, encoding="utf-8")

