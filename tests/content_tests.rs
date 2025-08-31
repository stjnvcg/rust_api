use actix_web::{test, web, App};
use rust_api::routes::init_routes;
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;
use uuid::Uuid;

#[actix_web::test]
async fn test_create_content() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    
    let content_data = serde_json::json!({
        "content_type": "image",
        "title": "Test Content",
        "description": "Test description",
        "file_url": "test_file.jpg",
        "file_size": 1024,
        "is_public": true
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&content_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["content_id"].is_string());
    assert!(body["message"] == "Content created successfully");
}

#[actix_web::test]
async fn test_get_content_by_id() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    let content_id = create_test_content(&app, &user_id, &token).await;
    
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["id"].as_str().unwrap() == content_id.to_string());
    assert!(body["title"] == "Test Content");
    assert!(body["content_type"] == "image");
}

#[actix_web::test]
async fn test_update_content() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    let content_id = create_test_content(&app, &user_id, &token).await;
    
    let update_data = serde_json::json!({
        "title": "Updated Content",
        "description": "Updated description",
        "is_public": false
    });
    
    let req = test::TestRequest::put()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&update_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    // Verify the update
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    
    assert!(body["title"] == "Updated Content");
    assert!(body["description"] == "Updated description");
    assert!(body["is_public"] == false);
}

#[actix_web::test]
async fn test_delete_content() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    let content_id = create_test_content(&app, &user_id, &token).await;
    
    let req = test::TestRequest::delete()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    // Verify content is deleted
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_add_content_tags() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    let content_id = create_test_content(&app, &user_id, &token).await;
    
    let tags_data = serde_json::json!({
        "tags": ["tag1", "tag2", "tag3"]
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}/{}/tags", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&tags_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["message"] == "Tags added successfully");
}

#[actix_web::test]
async fn test_remove_content_tags() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_performer(&app).await;
    let content_id = create_test_content(&app, &user_id, &token).await;
    
    // First add tags
    let tags_data = serde_json::json!({
        "tags": ["tag1", "tag2", "tag3"]
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}/{}/tags", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&tags_data)
        .to_request();
    
    test::call_service(&app, req).await;
    
    // Then remove some tags
    let remove_tags_data = serde_json::json!({
        "tags": ["tag1", "tag3"]
    });
    
    let req = test::TestRequest::delete()
        .uri(&format!("/content/{}/{}/tags", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&remove_tags_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["message"] == "Tags removed successfully");
}

#[actix_web::test]
async fn test_unauthorized_content_access() {
    let app = create_test_app().await;
    let (user_id, _) = create_test_performer(&app).await;
    let (_, other_token) = create_test_performer(&app).await;
    let content_id = Uuid::new_v4();
    
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", other_token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_non_performer_content_creation() {
    let app = create_test_app().await;
    let (user_id, token) = create_test_user(&app).await;
    
    let content_data = serde_json::json!({
        "content_type": "image",
        "title": "Test Content",
        "description": "Test description",
        "file_url": "test_file.jpg",
        "file_size": 1024,
        "is_public": true
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&content_data)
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

async fn create_test_performer(app: &impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
>) -> (Uuid, String) {
    let performer_data = serde_json::json!({
        "username": "testperformer",
        "email": "performer@example.com",
        "password": "testpassword123",
        "user_type": "performer"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .set_json(&performer_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    let user_id = body["user_id"].as_str().unwrap().parse::<Uuid>().unwrap();
    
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
    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body["token"].as_str().unwrap().to_string();
    
    (user_id, token)
}

async fn create_test_content(
    app: &impl actix_web::dev::Service<
        actix_http::Request,
        Response = actix_web::dev::ServiceResponse,
        Error = actix_web::Error,
    >,
    user_id: &Uuid,
    token: &str,
) -> Uuid {
    let content_data = serde_json::json!({
        "content_type": "image",
        "title": "Test Content",
        "description": "Test description",
        "file_url": "test_file.jpg",
        "file_size": 1024,
        "is_public": true
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&content_data)
        .to_request();
    
    let resp = test::call_service(app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    body["content_id"].as_str().unwrap().parse::<Uuid>().unwrap()
} 