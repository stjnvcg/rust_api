use actix_web::{web, HttpResponse, Responder};
use uuid::Uuid;
use crate::models::user::User;
use log::{info, warn};

// Dummy in-memory list (for testing) - you can replace with DB queries later
pub async fn get_all_users() -> impl Responder {
    info!("Fetching all users"); // Log action

    let users = vec![
        User {
            id: Uuid::new_v4(),
            username: "Goran".to_string(),
            email: "goran@example.com".to_string(),
            password_hash: "dummyhash".to_string(),
        },
        User {
            id: Uuid::new_v4(),
            username: "Alice".to_string(),
            email: "alice@example.com".to_string(),
            password_hash: "dummyhash".to_string(),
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
