use actix_web::web;
use crate::handlers::roles_handler;
use crate::middleware::role_middleware::RoleMiddleware;
use std::sync::Arc;
use sqlx::MySqlPool;
use std::env;

pub fn init(cfg: &mut web::ServiceConfig, pool: Arc<MySqlPool>) {
    let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| "default_secret".to_string());

    cfg.service(
        web::scope("/roles")
            .wrap(RoleMiddleware {
                pool: pool.clone(),
                required_role: "admin".to_string(),
                jwt_secret,
            })
            .app_data(web::Data::from(pool.clone()))
            .route("", web::get().to(roles_handler::get_all_roles))
            .route("", web::post().to(roles_handler::create_role))
            .route("/{id}", web::delete().to(roles_handler::delete_role))
            .route("/{id}", web::put().to(roles_handler::update_role)),
    );
}
