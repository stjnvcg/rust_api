use crate::errors;
use actix_web::{web, HttpResponse, HttpRequest, Responder};
use sqlx::MySqlPool;
use uuid::Uuid;
use log::{info, warn};
use crate::auth::jwt::{generate_token};


#[derive(Debug, serde::Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub password: String,
    pub roles: Option<Vec<String>>, // optional roles
}

// hash_password, verify_password functions remain unchanged
pub async fn register_user(
    pool: web::Data<MySqlPool>,
    req: web::Json<RegisterRequest>
) -> impl Responder {
    let user_id = Uuid::new_v4();
    let hashed = hash_password(&req.password);

    // Insert user
    if let Err(e) = sqlx::query!(
        "INSERT INTO users (id, username, email, password_hash) VALUES (?, ?, ?, ?)",
        user_id.to_string(),
        req.username,
        req.email,
        hashed
    )
    .execute(pool.get_ref())
    .await
    {
        log::warn!("DB error on register {}: {:?}", req.email, e);
        return HttpResponse::InternalServerError().body("Failed to register user");
    }

    log::info!("User registered: {}", req.email);

    // Assign roles
    let roles = if let Some(r) = &req.roles { r.clone() } else { vec!["user".to_string()] };

    for role_name in roles.clone() {
        if let Ok(role) = sqlx::query!("SELECT id FROM roles WHERE name = ?", role_name)
            .fetch_one(pool.get_ref())
            .await
        {
            let _ = sqlx::query!(
                "INSERT INTO user_roles (user_id, role_id) VALUES (?, ?)",
                user_id.to_string(),
                role.id
            )
            .execute(pool.get_ref())
            .await;

            log::info!("Assigned role '{}' to {}", role_name, req.email);
        } else {
            log::warn!("Role '{}' not found for {}", role_name, req.email);
        }
    }

    // Generate JWT
    let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let token = generate_token(&user_id.to_string(), roles.clone(), &secret);

    HttpResponse::Ok().json(serde_json::json!({
        "token": token,
        "roles": roles,
        "username": req.username
    }))
}



pub async fn login_user(
    pool: web::Data<MySqlPool>,
    req: web::Json<LoginRequest>
) -> impl Responder {
    // Fetch row from DB
    let row = sqlx::query!(
        "SELECT id, username, email, password_hash FROM users WHERE email = ?",
        req.email
    )
    .fetch_one(pool.get_ref())
    .await;

    match row {
        Ok(row) => {
            // parse the string ID into Uuid
            let user_id = Uuid::parse_str(&row.id).unwrap();
            let user = User {
                id: user_id,
                username: row.username,
                email: row.email,
                password_hash: row.password_hash,
            };

            if verify_password(&req.password, &user.password_hash) {
                // Fetch roles for user
                let roles_rows = sqlx::query!(
                    "SELECT r.name FROM roles r
                     JOIN user_roles ur ON r.id = ur.role_id
                     WHERE ur.user_id = ?",
                    user.id.to_string()
                )
                .fetch_all(pool.get_ref())
                .await
                .unwrap_or_default();

                let roles: Vec<String> = roles_rows.into_iter().map(|r| r.name).collect();

                // Generate JWT
                let secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");
                let token = generate_token(&user.id.to_string(), roles.clone(), &secret);

                HttpResponse::Ok().json(serde_json::json!({
                    "token": token,
                    "roles": roles,
                    "username": user.username
                }))
            } else {
                HttpResponse::Unauthorized().body("Invalid password")
            }
        }
        Err(_) => HttpResponse::Unauthorized().body("User not found"),
    }
}
