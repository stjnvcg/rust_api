use actix_web::{App, HttpServer, web, HttpResponse, Responder};
use sqlx::mysql::MySqlPoolOptions;
use dotenv::dotenv;
use log::{info};
use std::sync::Arc;

mod handlers;
mod models;
mod routes;
mod errors;
mod auth;
mod middleware;

use routes::init_routes;

async fn index() -> impl Responder {
    info!("Index endpoint called");
    HttpResponse::Ok().body("Welcome to Rust API!")
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigint = signal(SignalKind::interrupt()).expect("failed to bind SIGINT handler");
        let mut sigterm = signal(SignalKind::terminate()).expect("failed to bind SIGTERM handler");
        tokio::select! {
            _ = sigint.recv() => {},
            _ = sigterm.recv() => {},
        }
    }

    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    
    dotenv().ok();
    // Initialize env_logger with default level `info` if RUST_LOG not set
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info,actix_web=info")).init();
    info!("Starting Rust API server...");

    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    let arc_pool = Arc::new(pool); 

    info!("Database pool created");

    let server = HttpServer::new(move || {
        App::new()
            .wrap(actix_web::middleware::Logger::default())
            .app_data(web::Data::new(arc_pool.clone())) // Arc<MySqlPool> is fine here
            .route("/", web::get().to(index))
            .configure(|cfg| init_routes(cfg, arc_pool.clone()))
            .default_service(web::route().to(errors::not_found))
    })
    .bind("0.0.0.0:8080")?
    .shutdown_timeout(30)
    .run();

    let handle = server.handle();
    tokio::spawn(async move {
        shutdown_signal().await;
        info!("Shutdown signal received. Stopping server...");
        handle.stop(true).await;
    });

    server.await
}
