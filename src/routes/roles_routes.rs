use actix_web::web;
use crate::handlers::roles_handler;
use crate::middleware::role_middleware::RoleMiddleware;
use std::rc::Rc;
use sqlx::MySqlPool;

pub fn init(cfg: &mut web::ServiceConfig, pool: Rc<MySqlPool>) {
    cfg.service(
        web::scope("/roles")
            .wrap(RoleMiddleware {
                pool: pool.clone(),
                required_role: "admin".to_string(), // only admins
            })
            .route("", web::get().to(roles_handler::get_all_roles))
            .route("", web::post().to(roles_handler::create_role))
            .route("/{id}", web::delete().to(roles_handler::delete_role))
            .route("/{id}", web::put().to(roles_handler::update_role))
    );
}
