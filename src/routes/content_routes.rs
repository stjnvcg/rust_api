use actix_web::web;
use crate::handlers::content_handlers;
use std::sync::Arc;
use sqlx::MySqlPool;

pub fn init(cfg: &mut web::ServiceConfig, pool: Arc<MySqlPool>) {
    cfg.app_data(web::Data::from(pool.clone()))
        .service(
            web::scope("/content")
                .route("/{user_id}", web::post().to(content_handlers::create_content))
                .route("/{user_id}", web::get().to(content_handlers::get_user_content))
                .route("/{user_id}/{content_id}", web::get().to(content_handlers::get_content_by_id))
                .route("/{user_id}/{content_id}", web::put().to(content_handlers::update_content))
                .route("/{user_id}/{content_id}", web::delete().to(content_handlers::delete_content))
                .route("/{user_id}/{content_id}/tags", web::post().to(content_handlers::add_content_tags))
                .route("/{user_id}/{content_id}/tags", web::delete().to(content_handlers::remove_content_tags))
        );
} 