use sqlx::PgConnection;
use uuid::Uuid;
use std::f64::consts::PI;

pub struct Destination {
    pub lat: f64,
    pub lon: f64,
}

#[derive(Debug, sqlx::FromRow)]
pub struct WarehouseOption {
    pub id: Uuid,
    pub latitude: f64,
    pub longitude: f64,
    pub quantity: i32,
}

/// Haversine distance in kilometers
pub fn haversine(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6371.0; // Earth radius in km
    let d_lat = (lat2 - lat1) * PI / 180.0;
    let d_lon = (lon2 - lon1) * PI / 180.0;
    let a = (d_lat / 2.0).sin().powi(2)
        + (lat1 * PI / 180.0).cos() * (lat2 * PI / 180.0).cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    r * c
}

/// Mocks fetching the order destination (e.g., from `users` or `orders` table)
pub async fn get_order_destination(
    _conn: &mut PgConnection,
    _order_id: Uuid,
    _user_id: Uuid,
) -> Result<Destination, sqlx::Error> {
    // In a real scenario, this would query the DB for the shipping address.
    Ok(Destination {
        lat: 40.7128, // Example: New York
        lon: -74.0060,
    })
}

pub async fn find_optimal_warehouse(
    conn: &mut PgConnection,
    tenant_id: Uuid,
    order_id: Uuid,
    user_id: Uuid,
    product_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let dest = get_order_destination(conn, order_id, user_id).await?;

    // We join the `warehouses` table with `inventory` table on supplier_id = warehouses.id
    // to find available stock for the product.
    // We assume `inventory` uses `supplier_id` to refer to the warehouse/supplier location.
    let options: Vec<WarehouseOption> = sqlx::query_as::<_, WarehouseOption>(
        r#"
        SELECT w.id, w.latitude, w.longitude, i.quantity
        FROM warehouses w
        JOIN inventory i ON w.id = i.supplier_id
        WHERE i.product_id = $1 AND w.tenant_id = $2 AND i.quantity > 0
        "#,
    )
    .bind(product_id)
    .bind(tenant_id)
    .fetch_all(&mut *conn)
    .await?;

    if options.is_empty() {
        return Ok(None);
    }

    // Find the closest warehouse with stock
    let mut best_warehouse = None;
    let mut min_distance = f64::MAX;

    for opt in options {
        let dist = haversine(dest.lat, dest.lon, opt.latitude, opt.longitude);
        if dist < min_distance {
            min_distance = dist;
            best_warehouse = Some(opt.id);
        }
    }

    Ok(best_warehouse)
}
