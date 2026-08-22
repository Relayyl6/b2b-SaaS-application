use actix_web::web;
use crate::unprotected::handlers as unprotected_handlers;
use crate::protected::handlers as protected_handlers;
use crate::{middleware, models};

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Unprotected Routes
    cfg.route("/signup", web::post().to(unprotected_handlers::sign_up_user))
       .route("/signin", web::post().to(unprotected_handlers::sign_in_user))
       .route("/signout", web::post().to(unprotected_handlers::sign_out_user))
       .route("/get_user/{id}", web::get().to(unprotected_handlers::get_user))
       .route("/auth/validate", web::get().to(unprotected_handlers::validate_token))
       .route("/forgot-password", web::post().to(unprotected_handlers::forgot_password))
       .route("/reset-password", web::post().to(unprotected_handlers::reset_password))
       .route("/verify-email", web::post().to(unprotected_handlers::verify_email));

    // Protected Routes (Gateway already handles TenantAuthMiddleware globally, 
    // so we just register the routes directly. Any specific RBAC can be applied here)
    cfg.service(
        web::scope("/protected")
            .route("/update/{id}", web::put().to(protected_handlers::update_user_handler))
            .route("/delete/{id}", web::delete().to(protected_handlers::delete_user_handler))
    );

    // Admin Routes (Role Protected)
    cfg.service(
        web::scope("/admin")
            .wrap(middleware::rbac::RequireRole::new(vec![models::UserRole::Admin]))
            .route("/stats", web::get().to(protected_handlers::admin_stats_handler))
            .route("/invite", web::post().to(protected_handlers::invite_user))
    );
}
