use actix_web::{test, web, App};
use rust_api::routes::init_routes;
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;
use uuid::Uuid;

#[actix_web::test]
async fn test_get_user_profile() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["id"].as_str().unwrap() == user_id.to_string());
    assert!(body["username"] == "testuser");
    assert!(body["email"] == "test@example.com");
}

#[actix_web::test]
async fn test_update_user_profile() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    let update_data = serde_json::json!({
        "display_name": "Updated Name",
        "bio": "Updated bio"
    });
    
    let req = test::TestRequest::put()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&update_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    // Verify the update
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    
    assert!(body["display_name"] == "Updated Name");
    assert!(body["bio"] == "Updated bio");
}

#[actix_web::test]
async fn test_get_user_content() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}/content", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body.is_array());
}

#[actix_web::test]
async fn test_unauthorized_user_access() {
    let app = create_test_app().await;
    let (user_id, _) = create_test_user(&app).await;
    let (_, other_token) = create_test_user(&app).await;
    
    // Try to access another user's profile
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", other_token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_delete_user_account() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    let req = test::TestRequest::delete()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    // Verify user is deleted
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_invalid_user_id() {
    let app = create_test_app().await;
    let (_, token) = create_test_user(&app).await;
    let invalid_id = Uuid::new_v4();
    
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", invalid_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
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

async fn create_test_user(app: &impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
>) -> (Uuid, String) {
    let user_data = serde_json::json!({
        "username": "testuser",
        "email": "test@example.com",
        "password": "testpassword123",
        "user_type": "user"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&user_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    let user_id = body["user_id"].as_str().unwrap().parse::<Uuid>().unwrap();
    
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
    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body["token"].as_str().unwrap().to_string();
    
    (user_id, token)
} 