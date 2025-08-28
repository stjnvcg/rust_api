pub mod auth_routes;
pub mod user_routes;

use actix_web::web;

pub fn init_routes(cfg: &mut web::ServiceConfig) {
    
    auth_routes::init(cfg);

    user_routes::init(cfg);
}
