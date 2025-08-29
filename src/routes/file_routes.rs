use actix_web::web;
use actix_multipart::Multipart;
use sqlx::MySqlPool;
use crate::handlers::file_handlers::FileHandler;
use actix_files::NamedFile;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/files")
            .route("/upload", web::post().to(upload_file_handler))
            .route("/upload-with-content", web::post().to(upload_with_content_handler))
            .route("/batch-upload", web::post().to(batch_upload_handler))
            .route("/{user_id}/{filename}", web::get().to(get_file_info_handler))
            .route("/{user_id}/{filename}", web::delete().to(delete_file_handler))
    );
}

// Static file serving for uploaded files
pub fn init_static_files(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/static")
            .route("/uploads/{filename:.*}", web::get().to(serve_uploaded_file))
            .route("/thumbnails/{filename:.*}", web::get().to(serve_thumbnail))
    );
}

// Handler functions that create FileHandler instances
async fn upload_file_handler(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<uuid::Uuid>,
    payload: Multipart,
) -> actix_web::Result<actix_web::HttpResponse> {
    let handler = FileHandler::new(
        "uploads",
        "thumbnails",
        100 * 1024 * 1024,
        std::env::var("CDN_BASE_URL").ok(),
    );
    handler.upload_file(pool, user_id, payload).await
}

async fn upload_with_content_handler(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<uuid::Uuid>,
    payload: Multipart,
) -> actix_web::Result<actix_web::HttpResponse> {
    let handler = FileHandler::new(
        "uploads",
        "thumbnails",
        100 * 1024 * 1024,
        std::env::var("CDN_BASE_URL").ok(),
    );
    handler.upload_file_with_content(pool, user_id, payload).await
}

async fn batch_upload_handler(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<uuid::Uuid>,
    payload: Multipart,
) -> actix_web::Result<actix_web::HttpResponse> {
    let handler = FileHandler::new(
        "uploads",
        "thumbnails",
        100 * 1024 * 1024,
        std::env::var("CDN_BASE_URL").ok(),
    );
    handler.batch_upload_files(pool, user_id, payload).await
}

async fn get_file_info_handler(
    pool: web::Data<MySqlPool>,
    path: web::Path<(uuid::Uuid, String)>,
) -> actix_web::Result<actix_web::HttpResponse> {
    let handler = FileHandler::new(
        "uploads",
        "thumbnails",
        100 * 1024 * 1024,
        std::env::var("CDN_BASE_URL").ok(),
    );
    handler.get_file_info(pool, path).await
}

async fn delete_file_handler(
    pool: web::Data<MySqlPool>,
    path: web::Path<(uuid::Uuid, String)>,
) -> actix_web::Result<actix_web::HttpResponse> {
    let handler = FileHandler::new(
        "uploads",
        "thumbnails",
        100 * 1024 * 1024,
        std::env::var("CDN_BASE_URL").ok(),
    );
    handler.delete_file(pool, path).await
}

async fn serve_uploaded_file(filename: web::Path<String>) -> actix_web::Result<NamedFile> {
    let file_path = format!("uploads/{}", filename);
    Ok(NamedFile::open(file_path)?)
}

async fn serve_thumbnail(filename: web::Path<String>) -> actix_web::Result<NamedFile> {
    let file_path = format!("thumbnails/{}", filename);
    Ok(NamedFile::open(file_path)?)
} 