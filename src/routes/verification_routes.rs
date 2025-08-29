use actix_web::web;
use crate::handlers::verification_handlers;
use std::sync::Arc;
use sqlx::MySqlPool;

pub fn init(cfg: &mut web::ServiceConfig, pool: Arc<MySqlPool>) {
    cfg.app_data(web::Data::from(pool.clone()))
        .service(
            web::scope("/verification")
                .route("/submit/{user_id}", web::post().to(verification_handlers::submit_verification))
                .route("/status/{user_id}", web::get().to(verification_handlers::get_verification_status))
                .route("/pending", web::get().to(verification_handlers::get_pending_verifications))
                .route("/history", web::get().to(verification_handlers::get_verification_history))
                .route("/{verification_id}/status", web::put().to(verification_handlers::update_verification_status))
        );
} 