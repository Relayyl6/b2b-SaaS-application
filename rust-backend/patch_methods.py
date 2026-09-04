import pathlib, re

user_text = pathlib.Path("extracted_user_input.txt").read_text(encoding="utf-8", errors="ignore")
code = pathlib.Path("analytics/src/recommendations.rs").read_text(encoding="utf-8")

# Extract Fix 3: collaborative_filtering
f3_start = user_text.find("async fn collaborative_filtering")
f3_end = user_text.find("}\n```\n\n```rust\n// Fix 4", f3_start) + 1
f3_code = user_text[f3_start:f3_end].strip()

# Replace in code
code = re.sub(r"async fn collaborative_filtering.*?^}\n", f3_code + "\n", code, flags=re.DOTALL | re.MULTILINE)

# Extract Fix 4: trending_recommendations
f4_start = user_text.find("async fn trending_recommendations")
f4_end = user_text.find("}\n```\n\n```rust\n// Fix 5", f4_start) + 1
f4_code = user_text[f4_start:f4_end].strip()

code = re.sub(r"async fn trending_recommendations.*?^}\n", f4_code + "\n", code, flags=re.DOTALL | re.MULTILINE)

# Extract Fix 5: hybrid_recommendations
f5_start = user_text.find("async fn hybrid_recommendations")
f5_end = user_text.find("}\n```\n\n```rust\n// Fix 6", f5_start) + 1
f5_code = user_text[f5_start:f5_end].strip()

code = re.sub(r"async fn hybrid_recommendations.*?^}\n", f5_code + "\n", code, flags=re.DOTALL | re.MULTILINE)

# Extract Fix 6: get_recommendation_count
f6_start = user_text.find("async fn get_recommendation_count")
f6_end = user_text.find("}\n```\n\n```rust\n// Fix 7", f6_start) + 1
f6_code = user_text[f6_start:f6_end].strip()

code = re.sub(r"async fn get_recommendation_count.*?^}\n", f6_code + "\n", code, flags=re.DOTALL | re.MULTILINE)

# Extract Fix 7: get_personalized_feed
f7_start = user_text.find("pub async fn get_personalized_feed")
f7_end = user_text.find("}\n```\n\n`get_trending_recommendations`", f7_start) + 1
f7_code = user_text[f7_start:f7_end].strip()

code = re.sub(r"pub async fn get_personalized_feed.*?^}\n", f7_code + "\n", code, flags=re.DOTALL | re.MULTILINE)

pathlib.Path("analytics/src/recommendations.rs").write_text(code, encoding="utf-8")

