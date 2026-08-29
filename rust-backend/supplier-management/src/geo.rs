use sqlx::{PgPool, Row};
<<<<<<< HEAD
=======
use uuid::Uuid;
>>>>>>> eac663331d34137c4223482489047e4a77fa5213
use crate::models::{GeoPoint, GeospatialSearchResult as GeospatialResult};

pub struct GeospatialSearch {
    pool: PgPool,
}

impl GeospatialSearch {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn search(
        &self,
        latitude: f64,
        longitude: f64,
        radius_meters: f64,
        limit: i64,
        offset: i64,
        category: Option<&str>,
        min_rating: Option<f64>,
    ) -> Result<Vec<GeospatialResult>, sqlx::Error> {
        let mut query = sqlx::query(
            r#"
            SELECT 
                id,
                name,
                ST_Distance(
                    location::geography,
                    ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography
                ) as distance,
                category,
                rating,
                ST_X(location::geometry) as longitude,
                ST_Y(location::geometry) as latitude
            FROM suppliers
            WHERE 
                ST_DWithin(
                    location::geography,
                    ST_SetSRID(ST_MakePoint($1, $2), 4326)::geography,
                    $3
                )
                AND deleted_at IS NULL
            "#,
        )
        .bind(longitude)
        .bind(latitude)
        .bind(radius_meters)
        .bind(limit)
        .bind(offset);

        if let Some(category) = category {
            query = query.bind(category);
        }
        if let Some(min_rating) = min_rating {
            query = query.bind(min_rating);
        }

        let rows = query.fetch_all(&self.pool).await?;

        let mut results = Vec::new();
        for row in rows {
            results.push(GeospatialResult {
                supplier_id: row.try_get("id").unwrap_or_default(),
                name: row.try_get("name").unwrap_or_default(),
                distance_meters: row.try_get("distance").unwrap_or_default(),
                category: row.try_get("category").unwrap_or_default(),
                rating: row.try_get("rating").unwrap_or_default(),
                location: GeoPoint {
                    latitude: row.try_get("latitude").unwrap_or_default(),
                    longitude: row.try_get("longitude").unwrap_or_default(),
                },
            });
        }

        Ok(results)
    }
}
