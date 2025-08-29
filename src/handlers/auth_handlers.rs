use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use log::{info, warn};
use serde::{Serialize, Deserialize};
use argon2::{
    Argon2,
    password_hash::{SaltString, PasswordHasher, PasswordHash, PasswordVerifier}
};
use rand::thread_rng;
use chrono::Utc;
use uuid::Uuid;
use crate::models::user::UserType;

#[derive(Debug, Serialize, Deserialize)]
pub struct SignupRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub user_type: Option<UserType>,
    pub display_name: Option<String>,
    pub bio: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PerformerSignupRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub display_name: String,
    pub bio: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

// ------------------ PASSWORD UTILITIES ------------------

pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut thread_rng());
    let argon2 = Argon2::default();

    argon2
        .hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string()
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let parsed_hash = PasswordHash::new(hash).unwrap();
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok()
}

// ------------------ SIGNUP HANDLER ------------------

pub async fn signup(
    pool: web::Data<MySqlPool>,
    req: web::Json<SignupRequest>,
) -> impl Responder {
    let hashed_password = hash_password(&req.password);
    let user_type = req.user_type.as_ref().unwrap_or(&UserType::User);
    let now = Utc::now();

    let res = sqlx::query!(
        "INSERT INTO users (id, username, email, password_hash, user_type, display_name, bio, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        Uuid::new_v4(),
        req.username,
        req.email,
        hashed_password,
        user_type,
        req.display_name,
        req.bio,
        now,
        now
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("User '{}' signed up successfully as {:?}", req.username, user_type);
            HttpResponse::Created().json(serde_json::json!({
                "message": "User created successfully",
                "user_type": user_type
            }))
        }
        Err(e) => {
            warn!("Failed to create user '{}': {:?}", req.username, e);
            HttpResponse::InternalServerError().body("Failed to create user")
        }
    }
}

// ------------------ PERFORMER SIGNUP HANDLER ------------------

pub async fn performer_signup(
    pool: web::Data<MySqlPool>,
    req: web::Json<PerformerSignupRequest>,
) -> impl Responder {
    let hashed_password = hash_password(&req.password);
    let now = Utc::now();

    let res = sqlx::query!(
        "INSERT INTO users (id, username, email, password_hash, user_type, display_name, bio, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        Uuid::new_v4(),
        req.username,
        req.email,
        hashed_password,
        UserType::Performer,
        req.display_name,
        req.bio,
        now,
        now
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("Performer '{}' signed up successfully", req.username);
            HttpResponse::Created().json(serde_json::json!({
                "message": "Performer account created successfully",
                "note": "Verification required before content upload"
            }))
        }
        Err(e) => {
            warn!("Failed to create performer '{}': {:?}", req.username, e);
            HttpResponse::InternalServerError().body("Failed to create performer account")
        }
    }
}

// ------------------ LOGIN HANDLER ------------------

pub async fn login(
    pool: web::Data<MySqlPool>,
    req: web::Json<LoginRequest>,
) -> impl Responder {
    let user = sqlx::query!(
        "SELECT id, username, email, password_hash, user_type, display_name, is_verified FROM users WHERE username = ?",
        req.username
    )
    .fetch_one(pool.get_ref())
    .await;

    match user {
        Ok(u) => {
            if verify_password(&req.password, &u.password_hash) {
                info!("User '{}' logged in successfully", u.username);
                HttpResponse::Ok().json(serde_json::json!({
                    "message": "Login successful",
                    "user": {
                        "id": u.id,
                        "username": u.username,
                        "email": u.email,
                        "user_type": u.user_type,
                        "display_name": u.display_name,
                        "is_verified": u.is_verified
                    }
                }))
            } else {
                HttpResponse::Unauthorized().body("Invalid username or password")
            }
        }
        Err(_) => HttpResponse::Unauthorized().body("Invalid username or password"),
    }
}
