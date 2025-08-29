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
mod config;
mod utils;

use routes::init_routes;
use config::AppConfig;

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

    // Load configuration
    let config = AppConfig::from_env();
    info!("Configuration loaded successfully");

    let pool = MySqlPoolOptions::new()
        .max_connections(config.database.max_connections)
        .connect(&config.database.url)
        .await
        .expect("Failed to create pool");

    let arc_pool = Arc::new(pool); 

    info!("Database pool created with {} max connections", config.database.max_connections);
    info!("File upload directory: {}", config.file.upload_dir);
    info!("Thumbnail directory: {}", config.file.thumbnail_dir);
    info!("Max file size: {} bytes", config.file.max_file_size);
    if let Some(cdn_url) = &config.file.cdn_base_url {
        info!("CDN base URL: {}", cdn_url);
    }

    let server = HttpServer::new(move || {
        App::new()
            .wrap(actix_web::middleware::Logger::default())
            .app_data(web::Data::new(arc_pool.clone()))
            .route("/", web::get().to(index))
            .configure(|cfg| init_routes(cfg, arc_pool.clone()))
            .default_service(web::route().to(errors::not_found))
    })
    .bind(format!("0.0.0.0:{}", config.server_port))?
    .shutdown_timeout(30)
    .run();

    let handle = server.handle();
    tokio::spawn(async move {
        shutdown_signal().await;
        info!("Shutdown signal received. Stopping server...");
        handle.stop(true).await;
    });

    info!("Server running on port {}", config.server_port);
    server.await
}
