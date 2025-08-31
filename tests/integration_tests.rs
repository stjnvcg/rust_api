use actix_web::{test, web, App};
use rust_api::routes::init_routes;
use sqlx::mysql::MySqlPoolOptions;
use std::sync::Arc;
use uuid::Uuid;

#[actix_web::test]
async fn test_full_user_workflow() {
    let app = create_test_app().await;
    
    // 1. Register a performer
    let performer_data = serde_json::json!({
        "username": "workflowperformer",
        "email": "workflow@example.com",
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
    let user_id = body["user_id"].as_str().unwrap().parse::<Uuid>().unwrap();
    
    // 2. Login to get token
    let login_data = serde_json::json!({
        "email": "workflow@example.com",
        "password": "password123"
    });
    
    let req = test::TestRequest::post()
        .uri("/auth/login")
        .set_json(&login_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    let token = body["token"].as_str().unwrap().to_string();
    
    // 3. Get user profile
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["username"] == "workflowperformer");
    
    // 4. Create content
    let content_data = serde_json::json!({
        "content_type": "image",
        "title": "Workflow Test Content",
        "description": "Test description",
        "file_url": "workflow_test.jpg",
        "file_size": 2048,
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
    let content_id = body["content_id"].as_str().unwrap().parse::<Uuid>().unwrap();
    
    // 5. Get content
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["title"] == "Workflow Test Content");
    
    // 6. Add tags to content
    let tags_data = serde_json::json!({
        "tags": ["workflow", "test", "integration"]
    });
    
    let req = test::TestRequest::post()
        .uri(&format!("/content/{}/{}/tags", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&tags_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // 7. Get user's content
    let req = test::TestRequest::get()
        .uri(&format!("/users/{}/content", user_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body.is_array());
    assert!(body.as_array().unwrap().len() > 0);
    
    // 8. Update content
    let update_data = serde_json::json!({
        "title": "Updated Workflow Content",
        "description": "Updated description"
    });
    
    let req = test::TestRequest::put()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .set_json(&update_data)
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // 9. Verify update
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert!(body["title"] == "Updated Workflow Content");
    
    // 10. Delete content
    let req = test::TestRequest::delete()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_success());
    
    // 11. Verify deletion
    let req = test::TestRequest::get()
        .uri(&format!("/content/{}/{}", user_id, content_id))
        .insert_header(("Authorization", format!("Bearer {}", token)))
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_error_handling() {
    let app = create_test_app().await;
    
    // Test invalid JSON
    let req = test::TestRequest::post()
        .uri("/auth/register")
        .insert_header(("Content-Type", "application/json"))
        .set_payload("{invalid json}")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
    
    // Test non-existent endpoint
    let req = test::TestRequest::get()
        .uri("/non-existent-endpoint")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
    
    // Test unauthorized access
    let req = test::TestRequest::get()
        .uri("/users/some-user-id")
        .to_request();
    
    let resp = test::call_service(&app, req).await;
    assert!(resp.status().is_client_error());
}

#[actix_web::test]
async fn test_concurrent_requests() {
    let app = create_test_app().await;
    
    // Create multiple users concurrently
    let mut handles = vec![];
    
    for i in 0..5 {
        let app = app.clone();
        let handle = tokio::spawn(async move {
            let user_data = serde_json::json!({
                "username": format!("concurrent_user_{}", i),
                "email": format!("concurrent{}@example.com", i),
                "password": "password123",
                "user_type": "user"
            });
            
            let req = test::TestRequest::post()
                .uri("/auth/register")
                .set_json(&user_data)
                .to_request();
            
            let resp = test::call_service(&app, req).await;
            resp.status().is_success()
        });
        handles.push(handle);
    }
    
    let results = futures_util::future::join_all(handles).await;
    for result in results {
        assert!(result.unwrap());
    }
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