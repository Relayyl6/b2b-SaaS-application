use crate::models::{
    CreateShipmentRequest, ListShipmentQuery, Shipment, ShipmentStatus, UpdateShipmentStatusRequest,
};
use chrono::Utc;
use uuid::Uuid;

#[derive(Clone, Default)]
pub struct LogisticsRepo;

impl LogisticsRepo {
    pub fn new() -> Self {
        Self
    }

    pub async fn create_shipment(
        &self,
        conn: &mut sqlx::PgConnection,
        tenant_id: Uuid,
        req: &CreateShipmentRequest,
    ) -> Result<Shipment, sqlx::Error> {
        let tracking_number = format!("TRK-{}", Uuid::new_v4().simple());

        sqlx::query_as::<_, Shipment>(
            r#"
            INSERT INTO shipments (id, tenant_id, order_id, user_id, supplier_id, product_id, tracking_number, status, notes)
            VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending', $8)
            ON CONFLICT(order_id) DO UPDATE SET
                notes = COALESCE(EXCLUDED.notes, shipments.notes),
                updated_at = NOW()
            RETURNING *
            "#,
        )
        .bind(Uuid::new_v4())
        .bind(tenant_id)
        .bind(req.order_id)
        .bind(req.user_id)
        .bind(req.supplier_id)
        .bind(req.product_id)
        .bind(tracking_number)
        .bind(&req.notes)
        .fetch_one(conn)
        .await
    }

    pub async fn get_shipment(
        &self,
        conn: &mut sqlx::PgConnection,
        tenant_id: Uuid,
        shipment_id: Uuid,
    ) -> Result<Shipment, sqlx::Error> {
        sqlx::query_as::<_, Shipment>("SELECT * FROM shipments WHERE tenant_id = $1 AND id = $2")
            .bind(tenant_id)
            .bind(shipment_id)
            .fetch_one(conn)
            .await
    }

    pub async fn get_by_order_id(
        &self,
        conn: &mut sqlx::PgConnection,
        order_id: Uuid,
    ) -> Result<Shipment, sqlx::Error> {
        sqlx::query_as::<_, Shipment>("SELECT * FROM shipments WHERE order_id = $1")
            .bind(order_id)
            .fetch_one(conn)
            .await
    }

    pub async fn list_supplier_shipments(
        &self,
        conn: &mut sqlx::PgConnection,
        tenant_id: Uuid,
        supplier_id: Uuid,
        query: &ListShipmentQuery,
    ) -> Result<Vec<Shipment>, sqlx::Error> {
        let limit = query.limit.unwrap_or(50).clamp(1, 200) as i64;
        let offset = query.offset.unwrap_or(0).max(0) as i64;

        sqlx::query_as::<_, Shipment>(
            r#"
            SELECT *
            FROM shipments
            WHERE tenant_id = $1 AND supplier_id = $2
              AND ($3::shipment_status IS NULL OR status = $3)
            ORDER BY created_at DESC
            LIMIT $4 OFFSET $5
            "#,
        )
        .bind(tenant_id)
        .bind(supplier_id)
        .bind(query.status.as_ref())
        .bind(limit)
        .bind(offset)
        .fetch_all(conn)
        .await
    }

    pub async fn update_status(
        &self,
        conn: &mut sqlx::PgConnection,
        tenant_id: Uuid,
        shipment_id: Uuid,
        req: &UpdateShipmentStatusRequest,
    ) -> Result<Shipment, sqlx::Error> {
        let dispatched_at = if req.status == ShipmentStatus::Intransit {
            Some(Utc::now())
        } else {
            None
        };

        let delivered_at = if req.status == ShipmentStatus::Delivered {
            Some(Utc::now())
        } else {
            None
        };

        let res = sqlx::query_as::<_, Shipment>(
            r#"
            UPDATE shipments
            SET
                status = $1,
                notes = COALESCE($2, notes),
                dispatched_at = COALESCE($3, dispatched_at),
                delivered_at = COALESCE($4, delivered_at),
                updated_at = NOW()
            WHERE id = $5 AND tenant_id = $6 AND (
                ($1 = 'intransit' AND status = 'pending') OR
                ($1 = 'delivered' AND status = 'intransit') OR
                ($1 = 'cancelled' AND status IN ('pending', 'intransit')) OR
                ($1 = status)
            )
            RETURNING *
            "#,
        )
        .bind(&req.status)
        .bind(&req.notes)
        .bind(dispatched_at)
        .bind(delivered_at)
        .bind(shipment_id)
        .bind(tenant_id)
        .fetch_optional(conn)
        .await?;

        match res {
            Some(shipment) => Ok(shipment),
            None => Err(sqlx::Error::RowNotFound),
        }
    }

    pub async fn cancel_by_order_id(
        &self,
        conn: &mut sqlx::PgConnection,
        tenant_id: Uuid,
        order_id: Uuid,
    ) -> Result<Shipment, sqlx::Error> {
        sqlx::query_as::<_, Shipment>(
            r#"
            UPDATE shipments
            SET status = 'cancelled', updated_at = NOW()
            WHERE order_id = $1 AND tenant_id = $2
              AND status IN ('pending', 'intransit')
            RETURNING *
            "#,
        )
        .bind(order_id)
        .bind(tenant_id)
        .fetch_one(conn)
        .await
    }
}
