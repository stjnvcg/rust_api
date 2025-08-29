use actix_web::{HttpRequest, HttpResponse, Responder};
use log::{warn, error};
use serde_json::json;

/// 404 Not Found
pub async fn not_found(req: HttpRequest) -> impl Responder {
    let path = req.path();
    warn!("404 - Not Found: {}", path);
    HttpResponse::NotFound().json(json!({
        "error": "Not Found",
        "path": path
    }))
}
/// 400 Bad Request
pub async fn bad_request(req: HttpRequest, msg: &str) -> impl Responder {
    warn!("400 - Bad Request: {} {}", req.method(), req.path());
    HttpResponse::BadRequest().json(json!({
        "error": "Bad Request",
        "message": msg,
        "path": req.path()
    }))
}

/// 401 Unauthorized
pub async fn unauthorized(req: HttpRequest, msg: &str) -> impl Responder {
    warn!("401 - Unauthorized: {} {}", req.method(), req.path());
    HttpResponse::Unauthorized().json(json!({
        "error": "Unauthorized",
        "message": msg,
        "path": req.path()
    }))
}

/// 403 Forbidden
pub async fn forbidden(req: HttpRequest, msg: &str) -> impl Responder {
    warn!("403 - Forbidden: {} {}", req.method(), req.path());
    HttpResponse::Forbidden().json(json!({
        "error": "Forbidden",
        "message": msg,
        "path": req.path()
    }))
}

/// 500 Internal Server Error
pub async fn internal_error(req: HttpRequest, msg: &str) -> impl Responder {
    error!("500 - Internal Server Error: {} {}", req.method(), req.path());
    HttpResponse::InternalServerError().json(json!({
        "error": "Internal Server Error",
        "message": msg,
        "path": req.path()
    }))
}

