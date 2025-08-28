pub mod auth_routes;
pub mod user_routes;
pub mod roles_routes;

use actix_web::web;
use std::rc::Rc;
use sqlx::MySqlPool;

pub fn init_routes(cfg: &mut web::ServiceConfig, pool: Rc<MySqlPool>) {
    auth_routes::init(cfg);
    user_routes::init(cfg);
    roles_routes::init(cfg, pool); 
}
