use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;
use crate::models::user::{User, UserType};
use log::{info};
use chrono::Utc;

// Dummy in-memory list (for testing) - you can replace with DB queries later
pub async fn get_all_users() -> impl Responder {
    info!("Fetching all users"); // Log action

    let users = vec![
        User {
            id: Uuid::new_v4(),
            username: "Goran".to_string(),
            email: "goran@example.com".to_string(),
            password_hash: "dummyhash".to_string(),
            user_type: UserType::Performer,
            display_name: Some("Goran".to_string()),
            bio: Some("Fitness enthusiast".to_string()),
            profile_image_url: Some("https://example.com/goran.jpg".to_string()),
            is_verified: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        },
        User {
            id: Uuid::new_v4(),
            username: "Alice".to_string(),
            email: "alice@example.com".to_string(),
            password_hash: "dummyhash".to_string(),
            user_type: UserType::User,
            display_name: Some("Alice".to_string()),
            bio: Some("Regular user".to_string()),
            profile_image_url: None,
            is_verified: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        },
    ];

    info!("Returned {} users", users.len());
    HttpResponse::Ok().json(users)
}

// Extract user by Uuid from path
pub async fn get_user_by_id(path: web::Path<Uuid>) -> impl Responder {
    let id = path.into_inner();
    info!("Fetching user by ID: {}", id);

    let user = User {
        id,
        username: "Goran".to_string(),
        email: "goran@example.com".to_string(),
        password_hash: "dummyhash".to_string(),
        user_type: UserType::Performer,
        display_name: Some("Goran".to_string()),
        bio: Some("Fitness enthusiast".to_string()),
        profile_image_url: Some("https://example.com/goran.jpg".to_string()),
        is_verified: true,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };

    info!("User found: {} ({})", user.username, user.email);
    HttpResponse::Ok().json(user)
}

// Create a new user (dummy)
pub async fn create_user(user: web::Json<User>) -> impl Responder {
    let u = user.into_inner();
    info!("Creating a new user: {} ({})", u.username, u.email);

    HttpResponse::Created().json(u)
}
