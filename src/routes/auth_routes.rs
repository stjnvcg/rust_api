use actix_web::web;
use crate::handlers::auth_handlers;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/auth")
            .route("/register", web::post().to(auth_handlers::signup))
            .route("/performer/register", web::post().to(auth_handlers::performer_signup))
            .route("/login", web::post().to(auth_handlers::login)),
    );
}