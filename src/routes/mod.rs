pub mod auth_routes;
pub mod user_routes;
pub mod roles_routes;
pub mod content_routes;
pub mod verification_routes;

use actix_web::web;
use std::sync::Arc;
use sqlx::MySqlPool;

pub fn init_routes(cfg: &mut web::ServiceConfig, pool: Arc<MySqlPool>) {
    auth_routes::init(cfg);
    user_routes::init(cfg);
    roles_routes::init(cfg, pool.clone());
    content_routes::init(cfg, pool.clone());
    verification_routes::init(cfg, pool);
}
