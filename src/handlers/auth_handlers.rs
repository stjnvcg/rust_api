use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use log::{info, warn};
use serde::{Serialize, Deserialize};
use argon2::{
    Argon2,
    password_hash::{SaltString, PasswordHasher, PasswordHash, PasswordVerifier}
};
use rand::thread_rng;

#[derive(Debug, Serialize, Deserialize)]
pub struct SignupRequest {
    pub username: String,
    pub password: String,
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

    let res = sqlx::query!(
        "INSERT INTO users (username, password_hash) VALUES (?, ?)",
        req.username,
        hashed_password
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("User '{}' signed up successfully", req.username);
            HttpResponse::Created().body("User created successfully")
        }
        Err(e) => {
            warn!("Failed to create user '{}': {:?}", req.username, e);
            HttpResponse::InternalServerError().body("Failed to create user")
        }
    }
}

// ------------------ LOGIN HANDLER ------------------

pub async fn login(
    pool: web::Data<MySqlPool>,
    req: web::Json<LoginRequest>,
) -> impl Responder {
    let user = sqlx::query!(
        "SELECT id, username, password_hash FROM users WHERE username = ?",
        req.username
    )
    .fetch_one(pool.get_ref())
    .await;

    match user {
        Ok(u) => {
            if verify_password(&req.password, &u.password_hash) {
                info!("User '{}' logged in successfully", req.username);
                HttpResponse::Ok().body("Login successful")
            } else {
                HttpResponse::Unauthorized().body("Invalid username or password")
            }
        }
        Err(_) => HttpResponse::Unauthorized().body("Invalid username or password"),
    }
}
