use actix_web::web;
use crate::handlers::user_handlers;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/users")
            .route("", web::get().to(user_handlers::get_all_users))
            .route("/{id}", web::get().to(user_handlers::get_user_by_id))
            .route("", web::post().to(user_handlers::create_user)),
    );
}
