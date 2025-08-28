use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use sqlx::Row;
use uuid::Uuid;
use argon2::{Argon2, PasswordHasher, PasswordVerifier};
use argon2::password_hash::{SaltString, rand_core::OsRng, PasswordHash};


use crate::models::user::User;

#[derive(Debug, serde::Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, serde::Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

// Helper functions
fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    argon2.hash_password(password.as_bytes(), &salt)
        .unwrap()
        .to_string()
}

fn verify_password(password: &str, hash: &str) -> bool {
    let parsed_hash = PasswordHash::new(hash).unwrap();
    Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok()
}

// Register a new user
pub async fn register_user(
    pool: web::Data<MySqlPool>,
    req: web::Json<RegisterRequest>
) -> impl Responder {
    let user_id = Uuid::new_v4();
    let hashed = hash_password(&req.password);

    let res = sqlx::query!(
        r#"
        INSERT INTO users (id, username, email, password_hash)
        VALUES (?, ?, ?, ?)
        "#,
        user_id.to_string(), // store as string in MySQL
        req.username,
        req.email,
        hashed
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => HttpResponse::Ok().body("User registered"),
        Err(e) => {
            eprintln!("DB error: {:?}", e);
            HttpResponse::InternalServerError().body("Database error")
        }
    }
}

// Login user
pub async fn login_user(
    pool: web::Data<MySqlPool>,
    req: web::Json<LoginRequest>
) -> impl Responder {
    // fetch row from DB
    let row = sqlx::query(
        "SELECT id, username, email, password_hash FROM users WHERE email = ?"
    )
    .bind(&req.email)
    .fetch_one(pool.get_ref())
    .await;

    match row {
        Ok(row) => {
            // parse the string ID into Uuid
            let user = User {
                id: Uuid::parse_str(row.get::<String, _>("id").as_str()).unwrap(),
                username: row.get("username"),
                email: row.get("email"),
                password_hash: row.get("password_hash"),
            };

            if verify_password(&req.password, &user.password_hash) {
                HttpResponse::Ok().body(format!("Welcome, {}!", user.username))
            } else {
                HttpResponse::Unauthorized().body("Invalid password")
            }
        }
        Err(_) => HttpResponse::Unauthorized().body("User not found"),
    }
}
