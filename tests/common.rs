use actix_web::{test, web, App};
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;
use crate::routes::init_routes;

pub async fn create_test_app() -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    // Use test database URL
    let database_url = std::env::var("TEST_DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root:password@localhost:3306/rust_api_test".to_string());

    let pool = MySqlPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create test pool");

    let arc_pool = Arc::new(pool);

    test::init_service(
        App::new()
            .app_data(web::Data::new(arc_pool.clone()))
            .configure(|cfg| init_routes(cfg, arc_pool))
    )
    .await
}

pub fn create_test_user_data() -> serde_json::Value {
    serde_json::json!({
        "username": "testuser",
        "email": "test@example.com",
        "password": "testpassword123",
        "user_type": "user"
    })
}

pub fn create_test_performer_data() -> serde_json::Value {
    serde_json::json!({
        "username": "testperformer",
        "email": "performer@example.com",
        "password": "testpassword123",
        "user_type": "performer"
    })
}

pub fn create_test_content_data() -> serde_json::Value {
    serde_json::json!({
        "content_type": "image",
        "title": "Test Content",
        "description": "Test description",
        "file_url": "test_file.jpg",
        "file_size": 1024,
        "is_public": true
    })
}

pub async fn create_test_user(app: &impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
>) -> (uuid::Uuid, String) {
    let user_data = create_test_user_data();
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    let user_id = body["user_id"].as_str().unwrap().parse::<uuid::Uuid>().unwrap();
    
    // Login to get token
    let login_data = serde_json::json!({
        "email": "test@example.com",
        "password": "testpassword123"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body["token"].as_str().unwrap().to_string();
    
    (user_id, token)
}

pub async fn create_test_performer(app: &impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
>) -> (uuid::Uuid, String) {
    let performer_data = create_test_performer_data();
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&performer_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    let user_id = body["user_id"].as_str().unwrap().parse::<uuid::Uuid>().unwrap();
    
    // Login to get token
    let login_data = serde_json::json!({
        "email": "performer@example.com",
        "password": "testpassword123"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body["token"].as_str().unwrap().to_string();
    
    (user_id, token)
} 