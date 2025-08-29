use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use log::{info, warn};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Role {
    pub id: i32,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateRoleRequest {
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateRoleRequest {
    pub name: String,
}
    
// ------------------ GET ALL ROLES ------------------
pub async fn get_all_roles(pool: web::Data<MySqlPool>) -> impl Responder {
    let roles = sqlx::query!("SELECT id, name FROM roles")
        .fetch_all(pool.get_ref())
        .await;

    match roles {
        Ok(rows) => {
            let result: Vec<Role> = rows.into_iter().map(|r| Role {
                id: r.id,
                name: r.name,
            }).collect();

            info!("Fetched {} roles", result.len());
            HttpResponse::Ok().json(result)
        }
        Err(e) => {
            warn!("Failed to fetch roles: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to fetch roles")
        }
    }
}

// ------------------ CREATE ROLE ------------------
pub async fn create_role(
    pool: web::Data<MySqlPool>,
    req: web::Json<CreateRoleRequest>
) -> impl Responder {
    let res = sqlx::query!(
        "INSERT INTO roles (name) VALUES (?)",
        req.name
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(result) => {
            info!("Created new role: {}", req.name);
            // Return the role including generated ID
            let role = Role {
                id: result.last_insert_id() as i32,
                name: req.name.clone(),
            };
            HttpResponse::Created().json(role)
        }
        Err(e) => {
            warn!("Failed to create role '{}': {:?}", req.name, e);
            HttpResponse::InternalServerError().body("Failed to create role")
        }
    }
}

// ------------------ DELETE ROLE ------------------
pub async fn delete_role(
    pool: web::Data<MySqlPool>,
    path: web::Path<i32>
) -> impl Responder {
    let role_id = path.into_inner();

    let res = sqlx::query!("DELETE FROM roles WHERE id = ?", role_id)
        .execute(pool.get_ref())
        .await;

    match res {
        Ok(_) => HttpResponse::Ok().body(format!("Role {} deleted", role_id)),
        Err(e) => {
            warn!("Failed to delete role {}: {:?}", role_id, e);
            HttpResponse::InternalServerError().body("Failed to delete role")
        }
    }
}

// ------------------ UPDATE ROLE ------------------
pub async fn update_role(
    pool: web::Data<MySqlPool>,
    path: web::Path<i32>,
    req: web::Json<UpdateRoleRequest>
) -> impl Responder {
    let role_id = path.into_inner();

    let res = sqlx::query!("UPDATE roles SET name = ? WHERE id = ?", req.name, role_id)
        .execute(pool.get_ref())
        .await;

    match res {
        Ok(_) => {
            info!("Updated role {}: {}", role_id, req.name);
            let updated_role = Role {
                id: role_id,
                name: req.name.clone(),
            };
            HttpResponse::Ok().json(updated_role)
        }
        Err(e) => {
            warn!("Failed to update role {}: {:?}", role_id, e);
            HttpResponse::InternalServerError().body("Failed to update role")
        }
    }
}
