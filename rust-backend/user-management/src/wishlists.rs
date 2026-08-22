use actix_web::{web, HttpResponse, Responder, HttpRequest};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use sqlx::PgPool;
use utoipa::ToSchema;
use chrono::{DateTime, Utc};

#[derive(Deserialize, ToSchema)]
pub struct AddToWishlistRequest {
    pub product_id: Uuid,
    pub alert_on_price_drop: bool,
}

#[derive(Serialize, ToSchema)]
pub struct WishlistItem {
    pub product_id: Uuid,
    pub added_at: DateTime<Utc>,
    pub alert_on_price_drop: bool,
}

#[derive(Serialize, ToSchema)]
pub struct WishlistResponse {
    pub id: Uuid,
    pub owner_id: Uuid,
    pub shared_token: String,
    pub items: Vec<WishlistItem>,
}

#[utoipa::path(
    post,
    path = "/wishlists/{user_id}/items",
    request_body = AddToWishlistRequest,
    responses((status = 200, description = "Added to wishlist", body = WishlistResponse))
)]
pub async fn add_wishlist_item(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    req_body: web::Json<AddToWishlistRequest>,
) -> Result<impl Responder, actix_web::Error> {
    let user_id = path.into_inner();
    let product_id = req_body.product_id;

    // Advanced Business Logic: Ensure wishlist exists or create it
    let wishlist_id = match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO wishlists (id, owner_id) VALUES ($1, $2) ON CONFLICT (owner_id) DO UPDATE SET owner_id = EXCLUDED.owner_id RETURNING id"
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .fetch_one(pool.get_ref())
    .await
    {
        Ok(id) => id,
        Err(_) => return Ok(HttpResponse::InternalServerError().finish()),
    };

    // Store item in database
    match sqlx::query(
        "INSERT INTO wishlist_items (wishlist_id, product_id, alert_on_price_drop, added_at) VALUES ($1, $2, $3, NOW())"
    )
    .bind(wishlist_id)
    .bind(product_id)
    .bind(req_body.alert_on_price_drop)
    .execute(pool.get_ref())
    .await
    {
        Ok(_) => (),
        Err(_) => return Ok(HttpResponse::InternalServerError().finish()),
    };

    let shared_token = format!("wl_{}", Uuid::new_v4().simple());
    match sqlx::query(
        "INSERT INTO wishlist_shares (wishlist_id, token, created_at) VALUES ($1, $2, NOW())"
    )
    .bind(wishlist_id)
    .bind(&shared_token)
    .execute(pool.get_ref())
    .await
    {
        Ok(_) => (),
        Err(_) => return Ok(HttpResponse::InternalServerError().finish()),
    };

    if req_body.alert_on_price_drop {
        tracing::info!("Registered user {} for price drop alerts on product {}", user_id, product_id);
    }

    let response = WishlistResponse {
        id: wishlist_id,
        owner_id: user_id,
        shared_token,
        items: vec![
            WishlistItem {
                product_id,
                added_at: Utc::now(),
                alert_on_price_drop: req_body.alert_on_price_drop,
            }
        ],
    };

    Ok(HttpResponse::Ok().json(response))
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/wishlists")
            .route("/{user_id}/items", web::post().to(add_wishlist_item))
    );
}
