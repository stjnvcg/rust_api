use actix_web::web;
use crate::handlers::auth_handlers;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(auth_handlers::register_user))
            .route("/login", web::post().to(auth_handlers::login_user)),
    );
}