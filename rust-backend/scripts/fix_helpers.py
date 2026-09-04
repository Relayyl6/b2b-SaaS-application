import re

with open('analytics/Cargo.toml', 'r') as f:
    content = f.read()

content = content.replace('apalis = "0.7.4"', 'apalis = "0.5.2"')
content = content.replace('apalis-sql = "0.7.4"', 'apalis-sql = "0.5.2"')

with open('analytics/Cargo.toml', 'w') as f:
    f.write(content)

with open('analytics/src/handlers/analytics_handlers.rs', 'r') as f:
    handlers = f.read()

# Replace parse_window_to_interval
old_parser = '''pub fn parse_window_to_interval(window: &str) -> Option<&'static str> {
    match window {
        "hourly" => Some("1 hour"),
        "daily" => Some("1 day"),
        "weekly" => Some("1 week"),
        "monthly" => Some("1 month"),
        _ => Some("1 day"),
    }
}'''

new_parser = '''pub fn parse_window_to_interval(window: &str) -> Option<String> {
    if window.is_empty() {
        return None;
    }
    let mut chars = window.chars();
    let mut digits = String::new();
    while let Some(c) = chars.next() {
        if c.is_digit(10) { digits.push(c); } else {
            let rest: String = std::iter::once(c).chain(chars).collect();
            match rest.as_str() {
                "d" | "day" | "days" => return Some(format!("{} days", digits)),
                "h" | "hour" | "hours" => return Some(format!("{} hours", digits)),
                "m" | "min" | "mins" | "mo" | "month" | "months" => {
                    if rest.starts_with("mo") {
                        return Some(format!("{} months", digits));
                    }
                    return Some(format!("{} minutes", digits));
                },
                _ => return None,
            }
        }
    }
    None
}'''

handlers = handlers.replace(old_parser, new_parser)

# Replace allowed_group_by
old_allowed = '''pub fn allowed_group_by(metric: &str) -> Vec<&'static str> {
    match metric {
        "revenue" => vec!["tenant_id", "product_id", "supplier_id"],
        "signups" => vec!["tenant_id", "user_id", "device_type", "country", "campaign_source"],
        _ => vec!["tenant_id"],
    }
}'''

new_allowed = '''pub fn allowed_group_by(metric: &str) -> Vec<&'static str> {
    match metric {
        "signups" => vec!["signup_source", "signup_platform", "country", "day"],
        "orders" => vec!["day", "order_id_sample"],
        "revenue" => vec!["day"],
        "product_views" | "product_metrics" => vec!["product_id", "day"],
        "inventory" => vec!["product_id", "day"],
        "delivery" => vec!["carrier", "day"],
        "payments" => vec!["payment_method", "day"],
        "notifications" => vec!["channel", "day"],
        _ => vec!["day"],
    }
}'''

handlers = handlers.replace(old_allowed, new_allowed)

# Replace metric_table_map
old_map = '''pub async fn metric_table_map() -> std::collections::HashMap<&'static str, &'static str> {
    let mut map = std::collections::HashMap::new();
    map.insert("revenue", "revenue_metrics");
    map.insert("signups", "user_metrics");
    map
}'''

new_map = '''pub async fn metric_table_map() -> std::collections::HashMap<&'static str, &'static str> {
    let mut map = std::collections::HashMap::new();
    map.insert("signups", "analytics.user_signups_daily");
    map.insert("orders", "analytics.orders_daily");
    map.insert("revenue", "analytics.revenue_daily");
    map.insert("product_views", "analytics.product_views_daily");
    map.insert("product_metrics", "analytics.product_metrics_daily");
    map.insert("inventory", "analytics.inventory_daily");
    map.insert("delivery", "analytics.delivery_performance_daily");
    map.insert("payments", "analytics.payments_daily");
    map.insert("notifications", "analytics.notifications_daily");
    map.insert("top_products_7d", "analytics.top_products_7d");
    map
}'''

handlers = handlers.replace(old_map, new_map)

with open('analytics/src/handlers/analytics_handlers.rs', 'w') as f:
    f.write(handlers)

print("Fixed Cargo.toml and analytics_handlers.rs")
