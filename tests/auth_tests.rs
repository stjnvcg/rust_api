use actix_web::{test, web, App};
use rust_api::routes::init_routes;
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;

#[actix_web::test]
async fn test_user_registration() {
    let app = create_test_app().await;
    
    let user_data = serde_json::json!({
        "username": "newuser",
        "email": "newuser@example.com",
        "password": "password123",
        "user_type": "user"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["user_id"].is_string());
    assert!(body["message"] == "User registered successfully");
}

#[actix_web::test]
async fn test_performer_registration() {
    let app = create_test_app().await;
    
    let performer_data = serde_json::json!({
        "username": "newperformer",
        "email": "newperformer@example.com",
        "password": "password123",
        "user_type": "performer"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&performer_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["user_id"].is_string());
    assert!(body["message"] == "User registered successfully");
}

#[actix_web::test]
async fn test_user_login() {
    let app = create_test_app().await;
    
    // First register a user
    let user_data = serde_json::json!({
        "username": "loginuser",
        "email": "loginuser@example.com",
        "password": "password123",
        "user_type": "user"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    test::call_service(&app, req).await;
    
    // Then login
    let login_data = serde_json::json!({
        "email": "loginuser@example.com",
        "password": "password123"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["token"].is_string());
    assert!(body["user_id"].is_string());
}

#[actix_web::test]
async fn test_invalid_login() {
    let app = create_test_app().await;
    
    let login_data = serde_json::json!({
        "email": "nonexistent@example.com",
        "password": "wrongpassword"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_duplicate_email_registration() {
    let app = create_test_app().await;
    
    let user_data = serde_json::json!({
        "username": "duplicateuser",
        "email": "duplicate@example.com",
        "password": "password123",
        "user_type": "user"
    });
    
    // First registration
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    test::call_service(&app, req).await;
    
    // Second registration with same email
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_client_error());
}

async fn create_test_app() -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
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