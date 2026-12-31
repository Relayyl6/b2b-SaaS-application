// metric_table_map, allowed_group_by, parse_window_to_interval are defined below
use crate::models::AnalyticsRequestBody;
use actix_web::{web, HttpResponse, Responder};
use serde_json::{json, Value};
use sqlx::Postgres;
use sqlx::Row;
use sqlx::{postgres::PgPool, QueryBuilder};
use std::collections::HashMap;
use platform::db_router::DynamicPoolRouter;
use platform::tenant::TenantContext;
#[utoipa::path(
    get,
    path = "/analytics",
    params(
        ("metric" = Option<String>, Query, description = "Metric name"),
        ("window" = Option<String>, Query, description = "Time window"),
        ("group_by" = Option<String>, Query, description = "Group by field"),
        ("aggregate_field" = Option<String>, Query, description = "Aggregate field"),
        ("limit" = Option<i64>, Query, description = "Limit"),
        ("order_by" = Option<String>, Query, description = "Order by field")
    ),
    responses(
        (status = 200, description = "Analytics results", body = Vec<serde_json::Value>)
    )
)]
pub async fn get_analytics(
    db_router: web::Data<DynamicPoolRouter>,
    tenant: web::ReqData<TenantContext>,
    q: web::Query<HashMap<String, String>>,
) -> impl Responder {
    AnalyticsRepo::analytics_handler(db_router, tenant, q, None).await
}
#[utoipa::path(
    post,
    path = "/analytics",
    
    responses(
        (status = 200, description = "Analytics results", body = Vec<serde_json::Value>)
    )
)]
pub async fn post_analytics(
    db_router: web::Data<DynamicPoolRouter>,
    tenant: web::ReqData<TenantContext>,
    q: web::Query<HashMap<String, String>>,
    body: web::Json<AnalyticsRequestBody>,
) -> impl Responder {
    AnalyticsRepo::analytics_handler(db_router, tenant, q, Some(body)).await
}
#[utoipa::path(
    get,
    path = "/health",
    responses(
        (status = 200, description = "Service is healthy")
    )
)]
pub async fn health() -> impl Responder {
    HttpResponse::Ok().json(serde_json::json!({"status":"ok","service":"analytics"}))
}
#[derive(Clone)]
#[allow(dead_code)]
pub struct AnalyticsRepo {
    pool: PgPool,
}
impl AnalyticsRepo {
    pub fn new(pool: &PgPool) -> Self {
        Self { pool: pool.clone() }
    }
    /// The single configurable Actix handler
    pub async fn analytics_handler(
        db_router: web::Data<DynamicPoolRouter>,
        tenant: web::ReqData<TenantContext>,
        q: web::Query<HashMap<String, String>>, // we accept arbitrary query params instead of the AnalyticsRequestQuery for fields we dont know of
        body: Option<web::Json<AnalyticsRequestBody>>, // optional JSON body
    ) -> impl Responder {
        // Merge params: body (if present) overrides query params
        // We'll construct a small config from either source.
        let mut metric = q.get("metric").cloned();
        let mut window = q.get("window").cloned();
        let mut group_by = q.get("group_by").cloned();
        let mut aggregate_field = q.get("aggregate_field").cloned();
        let mut limit = q.get("limit").and_then(|s| s.parse::<i64>().ok());
        let mut order_by = q.get("order_by").cloned();
        let mut filters: HashMap<String, String> = HashMap::new();
        // Copy filters from query params (anything not a reserved param becomes a filter)
        let reserved = [
            "metric",
            "window",
            "group_by",
            "aggregate_field",
            "limit",
            "order_by",
        ];
        for (k, v) in q.iter() {
            if !reserved.contains(&k.as_str()) {
                filters.insert((&k).to_string(), (&v).to_string());
            }
        }
        if let Some(mut b) = body {
            if metric.is_none() {
                metric = b.metric.take();
            }
            if window.is_none() {
                window = b.window.take();
            }
            if group_by.is_none() {
                group_by = b.group_by.take();
            }
            if aggregate_field.is_none() {
                aggregate_field = b.aggregate_field.take();
            }
            if limit.is_none() {
                limit = b.limit;
            }
            if order_by.is_none() {
                order_by = b.order_by.take();
            }
            if let Some(body_filters) = &b.filters {
                for (k, v) in body_filters {
                    filters.insert(k.to_string(), v.to_string());
                }
            }
        }
        // validate metric
        let metric = match metric {
            Some(m) => m,
            None => return HttpResponse::BadRequest().json(json!({"error":"metric is required"})),
        };
        let map = metric_table_map();
        let map_val = map.await; let table = match map_val.get(metric.as_str()) {
            Some(t) => *t,
            None => return HttpResponse::BadRequest().json(json!({"error":"unknown metric"})),
        };
        // Default aggregate_field per metric (if not provided)
        let default_agg = match metric.as_str() {
            "signups" => "signups",
            "orders" => "orders",
            "revenue" => "revenue",
            "product_views" => "views",
            "product_metrics" => "sold_qty",
            "inventory" => "restocked_qty",
            "delivery" => "shipped_count",
            "payments" => "payments",
            "notifications" => "alerts",
            _ => "value",
        };
        let aggregate_field = aggregate_field.unwrap_or_else(|| default_agg.to_string());
        // Build SQL using sqlx::QueryBuilder to safely bind values
        // We'll build an inner SELECT (either raw or aggregated).
        let allowed_cols = allowed_group_by(metric.as_str());
        let group_by_cols: Vec<_> = group_by
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|c| !c.is_empty())
            .collect();
        // validate group_by columns against whitelist
        for col in &group_by_cols {
            if !allowed_cols.contains(&col.as_str()) {
                return HttpResponse::BadRequest()
                    .json(json!({"error": format!("group_by column not allowed: {}", col)}));
            }
        }
        // window
        let where_time_clause = if let Some(w) = window.as_deref() {
            if let Some(interval) = parse_window_to_interval(w) {
                // NOTE: we inject the interval *as SQL literal* but it's only created by our parser from digits+unit
                format!("day >= NOW() - INTERVAL '{}'", interval)
            } else {
                return HttpResponse::BadRequest().json(json!({"error":"invalid window format"}));
            }
        } else {
            // default window if none given (30 days)
            "day >= NOW() - INTERVAL '30 days'".to_string()
        };
        // construct WHERE clause for filters (column = $n) -- only allow simple equality filters on whitelisted columns
        let _qb = QueryBuilder::<Postgres>::new("");
        let mut where_clauses: Vec<String> = Vec::new();
        let mut bind_values: Vec<String> = Vec::new(); // placeholder for debug (we bind properly later)
        // include time clause as first
        where_clauses.push(where_time_clause);
        // Explicit tenant_id UUID filter for tenant isolation
        let tenant_str = tenant.tenant_id.to_string();
        where_clauses.push(format!("tenant_id = ${}::uuid", bind_values.len() + 1));
        bind_values.push(tenant_str.clone());
        // allowed filter columns: union of allowed_group_by plus some known columns
        let mut allowed_filters = allowed_cols.to_vec().to_vec(); // allowed group_by
                                                                  // add usual JSONB-derived columns we might want to filter in some metrics
        allowed_filters.extend_from_slice(&[
            "product_id",
            "signup_source",
            "country",
            "payment_method",
            "channel",
            "supplier_id",
        ]);
        for (k, v) in filters.iter() {
            // sanitize: only allow letters, digits, underscore in column names
            let key = k.trim();
            let key_sanitized = key.chars().all(|c| c.is_alphanumeric() || c == '_');
            if !key_sanitized {
                return HttpResponse::BadRequest().json(json!({"error":"invalid filter key"}));
            }
            if key == "tenant_id" || !allowed_filters.iter().any(|a| *a == key) {
                return HttpResponse::BadRequest()
                    .json(json!({"error": format!("filter not allowed: {}", key)}));
            }
            // Two cases: column already exists as a top-level column (e.g. payment_method), or a JSONB field in "data->>'...'"
            // We'll try both: prefer direct column equals, else JSONB extraction.
            where_clauses.push(format!("{} = ${}", key, bind_values.len() + 1));
            // we will push the value twice; QueryBuilder will bind them in order.
            bind_values.push((&v).to_string());
        }
        // final WHERE clause string
        let where_clause = if where_clauses.is_empty() {
            "".to_string()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };
        // Build the inner SELECT
        // If group_by specified -> aggregate mode
        let inner_select = if !group_by_cols.is_empty() {
            // SELECT <group-by cols>, SUM(<aggregate_field>) AS value FROM <table> WHERE ... GROUP BY <group-by cols> ORDER BY value DESC LIMIT n
            let group_cols_csv = group_by_cols.join(", ");
            let safe_limit = limit.unwrap_or(100).clamp(1, 1000);
            let limit_clause = format!("LIMIT {}", safe_limit);
            let order_clause = match order_by.as_deref() {
                Some("value_desc") => "ORDER BY value DESC".to_string(),
                Some("value_asc") => "ORDER BY value ASC".to_string(),
                Some("day_desc") => "ORDER BY day DESC".to_string(),
                Some("day_asc") => "ORDER BY day ASC".to_string(),
                _ => "ORDER BY value DESC".to_string(),
            };
            let allowed_aggs = allowed_aggregate_fields(metric.as_str());
            let agg_safe = if allowed_aggs.contains(&aggregate_field.as_str()) {
                aggregate_field.as_str()
            } else {
                return HttpResponse::BadRequest()
                    .json(json!({"error": "aggregate_field not allowed for metric"}));
            };
            format!(
                "
                    SELECT {group_cols}, SUM({agg})::numeric AS value
                    FROM {table}
                    {where}
                    GROUP BY {group_cols}
                    {order} {limit}
                 ",
                 group_cols = group_cols_csv,
                 agg = agg_safe,
                 table = table,
                 where = where_clause,
                 order = order_clause,
                 limit = limit_clause
            )
        } else {
            let safe_limit = limit.unwrap_or(100).clamp(1, 1000);
            let limit_clause = format!("LIMIT {}", safe_limit);
            format!(
                "SELECT * FROM {} {} ORDER BY day DESC {}",
                table, where_clause, limit_clause
            )
        };
        // Wrap inner_select to return JSON rows easily using Postgres json_agg:
        let final_sql = format!(
            "SELECT COALESCE(json_agg(t), '[]'::json) AS data FROM ( {} ) t",
            inner_select
        );
        // Build QueryBuilder and bind the filter values in order
        // We must reconstruct the query but QueryBuilder doesn't allow us to inject final_sql and then bind easily.
        // For simplicity we'll use sqlx::query(&final_sql) and bind sequentially:
        let mut qx = sqlx::query(&final_sql);
        for val in bind_values.iter() {
            qx = qx.bind(val);
        }
        // Execute
        let pool = match db_router.get_pool(&tenant).await {
            Ok(p) => p,
            Err(e) => {
                return HttpResponse::InternalServerError()
                    .json(json!({"error": format!("DB routing error: {}", e)}))
            }
        };
        let mut tx = match pool.begin().await {
            Ok(t) => t,
            Err(e) => {
                return HttpResponse::InternalServerError()
                    .json(json!({"error": format!("Tx error: {}", e)}))
            }
        };
        if let Err(e) = tenant.apply_rls(&mut *tx).await {
            return HttpResponse::InternalServerError()
                .json(json!({"error": format!("RLS error: {}", e)}));
        }
        match qx.fetch_one(&mut *tx).await {
            Ok(row) => {
                let _ = tx.commit().await;
                let v: Value = row.try_get("data").unwrap_or(Value::Null);
                HttpResponse::Ok().json(json!({ "result": v }))
            }
            Err(e) => {
                tracing::error!(tenant_id = %tenant.tenant_id, error = %e, "Analytics query failed");
                HttpResponse::InternalServerError().json(json!({"error": "Analytics query failed"}))
            }
        }
    }
}

pub async fn metric_table_map() -> std::collections::HashMap<&'static str, &'static str> {
    let mut map = std::collections::HashMap::new();
    map.insert("revenue", "analytics.revenue_daily");
    map.insert("orders", "analytics.orders_daily");
    map.insert("inventory", "analytics.inventory_daily");
    map.insert("supplier_webhooks", "analytics.supplier_webhooks_daily");
    map.insert("supplier_disputes", "analytics.supplier_disputes_daily");
    map
}

pub fn allowed_aggregate_fields(metric: &str) -> Vec<&'static str> {
    match metric {
        "revenue" => vec!["revenue", "gross_volume", "orders"],
        "orders" => vec!["orders", "gross_volume"],
        "inventory" => vec!["restocked_qty", "deducted_qty"],
        "supplier_webhooks" => vec!["webhook_count", "failure_count"],
        "supplier_disputes" => vec!["dispute_count", "total_disputed_amount"],
        _ => vec![],
    }
}

pub fn allowed_group_by(metric: &str) -> Vec<&'static str> {
    match metric {
        "revenue" => vec!["tenant_id", "day", "supplier_id"],
        "orders" => vec!["tenant_id", "day", "supplier_id"],
        "inventory" => vec!["tenant_id", "day", "product_id"],
        "supplier_webhooks" | "supplier_disputes" => vec!["tenant_id", "day", "supplier_id"],
        _ => vec!["tenant_id", "day"],
    }
}

pub fn parse_window_to_interval(window: &str) -> Option<&'static str> {
    match window {
        "hourly" => Some("1 hour"),
        "daily" => Some("1 day"),
        "weekly" => Some("1 week"),
        "monthly" => Some("1 month"),
        _ => None,
    }
}

