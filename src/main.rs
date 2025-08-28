use actix_web::{App, HttpServer, web, HttpResponse, Responder};
use sqlx::mysql::MySqlPoolOptions;
use dotenv::dotenv;
use log::{info, error};

mod handlers;
mod models;
mod routes;
mod errors;

use routes::init_routes;
use std::rc::Rc;

async fn index() -> impl Responder {
    info!("Index endpoint called");
    HttpResponse::Ok().body("Welcome to Rust API!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    
    dotenv().ok();

    env_logger::init();

    info!("Starting Rust API server...");

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let rc_pool = Rc::new(pool.clone());

    info!("Database pool created");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .route("/", web::get().to(index))
            .configure(|cfg| init_routes(cfg, rc_pool.clone()))
            .default_service(web::route().to(errors::not_found))
    })
    .bind("0.0.0.0:8080")?
    .run()
    .await
}
