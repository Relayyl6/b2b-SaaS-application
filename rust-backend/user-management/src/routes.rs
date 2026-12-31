use actix_web::web;
use crate::unprotected::handlers as unprotected_handlers;
use crate::protected::handlers as protected_handlers;
use crate::{middleware, models};
use platform::middleware::RequirePermission;

pub fn configure(cfg: &mut web::ServiceConfig) {
    // Unprotected Routes — Auth flows are always public (no permission guard)
    cfg.route("/signup", web::post().to(unprotected_handlers::sign_up_user))
       .route("/signin", web::post().to(unprotected_handlers::sign_in_user))
       .route("/signout", web::post().to(unprotected_handlers::sign_out_user))
       .route("/get_user/{id}", web::get().to(unprotected_handlers::get_user))
       .route("/auth/validate", web::get().to(unprotected_handlers::validate_token))
       .route("/forgot-password", web::post().to(unprotected_handlers::forgot_password))
       .route("/reset-password", web::post().to(unprotected_handlers::reset_password))
       .route("/verify-email", web::post().to(unprotected_handlers::verify_email));

    // Protected Routes — Require `users:write` permission scope
    cfg.service(
        web::scope("/protected")
            .service(web::resource("/update/{id}")
                .route(web::put().to(protected_handlers::update_user_handler).wrap(RequirePermission::new("users:write"))))
            .service(web::resource("/delete/{id}")
                .route(web::delete().to(protected_handlers::delete_user_handler).wrap(RequirePermission::new("users:write"))))
    );

    // Admin Routes — Role-gated by RequireRole AND permission-gated by users:admin
    cfg.service(
        web::scope("/admin")
            .wrap(middleware::rbac::RequireRole::new(vec![models::UserRole::Admin]))
            .service(web::resource("/stats")
                .route(web::get().to(protected_handlers::admin_stats_handler).wrap(RequirePermission::new("users:admin"))))
            .service(web::resource("/invite")
                .route(web::post().to(protected_handlers::invite_user).wrap(RequirePermission::new("users:admin"))))
    );
}
