use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use log::{info, warn};
use uuid::Uuid;
use crate::models::content::{CreateContentRequest, UpdateContentRequest};
use crate::models::content_tag::{AddTagsRequest, RemoveTagsRequest};
use chrono::Utc;

// ------------------ CREATE CONTENT ------------------

pub async fn create_content(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<Uuid>,
    req: web::Json<CreateContentRequest>,
) -> impl Responder {
    let user_id = user_id.into_inner();
    let content_data = req.into_inner();
    let now = Utc::now();

    // Check if user is verified performer
    let user = sqlx::query!(
        "SELECT user_type, is_verified FROM users WHERE id = ?",
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    match user {
        Ok(u) => {
            if u.user_type.as_deref() != Some("performer") {
                return HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "Only performers can upload content"
                }));
            }
            if u.is_verified != Some(1) {
                return HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "Performer account must be verified before uploading content"
                }));
            }
        }
        Err(_) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }));
        }
    }

    let content_id = Uuid::new_v4();
    let res = sqlx::query!(
        "INSERT INTO content (id, user_id, content_type, title, description, file_url, thumbnail_url, duration_seconds, file_size, is_public, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        content_id,
        user_id,
        content_data.content_type,
        content_data.title,
        content_data.description,
        content_data.file_url,
        content_data.thumbnail_url,
        content_data.duration_seconds,
        content_data.file_size,
        content_data.is_public,
        now,
        now
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("Content created successfully by user {}", user_id);
            HttpResponse::Created().json(serde_json::json!({
                "message": "Content created successfully",
                "content_id": content_id
            }))
        }
        Err(e) => {
            warn!("Failed to create content: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to create content")
        }
    }
}

// ------------------ GET CONTENT BY ID ------------------

pub async fn get_content_by_id(
    pool: web::Data<MySqlPool>,
    path: web::Path<(Uuid, Uuid)>, // (user_id, content_id)
) -> impl Responder {
    let (user_id, content_id) = path.into_inner();
    
    let content = sqlx::query!(
        "SELECT * FROM content WHERE id = ? AND user_id = ?",
        content_id,
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    match content {
        Ok(c) => {
            info!("Content {} retrieved for user {}", content_id, user_id);
            HttpResponse::Ok().json(serde_json::json!({
                "id": c.id,
                "user_id": c.user_id,
                "content_type": c.content_type,
                "title": c.title,
                "description": c.description,
                "file_url": c.file_url,
                "thumbnail_url": c.thumbnail_url,
                "duration_seconds": c.duration_seconds,
                "file_size": c.file_size,
                "is_public": c.is_public,
                "created_at": c.created_at,
                "updated_at": c.updated_at
            }))
        }
        Err(_) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "Content not found"
        }))
    }
}

// ------------------ GET USER'S CONTENT ------------------

pub async fn get_user_content(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<Uuid>,
) -> impl Responder {
    let user_id = user_id.into_inner();
    
    let content = sqlx::query!(
        "SELECT * FROM content WHERE user_id = ? ORDER BY created_at DESC",
        user_id
    )
    .fetch_all(pool.get_ref())
    .await;

    match content {
        Ok(content_list) => {
            info!("Retrieved {} content items for user {}", content_list.len(), user_id);
            // Convert to serializable format
            let serializable_content: Vec<serde_json::Value> = content_list
                .iter()
                .map(|c| serde_json::json!({
                    "id": c.id,
                    "user_id": c.user_id,
                    "content_type": c.content_type,
                    "title": c.title,
                    "description": c.description,
                    "file_url": c.file_url,
                    "thumbnail_url": c.thumbnail_url,
                    "duration_seconds": c.duration_seconds,
                    "file_size": c.file_size,
                    "is_public": c.is_public,
                    "created_at": c.created_at,
                    "updated_at": c.updated_at
                }))
                .collect();
            HttpResponse::Ok().json(serializable_content)
        }
        Err(e) => {
            warn!("Failed to retrieve content for user {}: {:?}", user_id, e);
            HttpResponse::InternalServerError().body("Failed to retrieve content")
        }
    }
}

// ------------------ UPDATE CONTENT ------------------

pub async fn update_content(
    pool: web::Data<MySqlPool>,
    path: web::Path<(Uuid, Uuid)>, // (user_id, content_id)
    req: web::Json<UpdateContentRequest>,
) -> impl Responder {
    let (user_id, content_id) = path.into_inner();
    let update_data = req.into_inner();
    let now = Utc::now();

    let res = sqlx::query!(
        "UPDATE content SET title = COALESCE(?, title), description = COALESCE(?, description), thumbnail_url = COALESCE(?, thumbnail_url), is_public = COALESCE(?, is_public), updated_at = ? WHERE id = ? AND user_id = ?",
        update_data.title,
        update_data.description,
        update_data.thumbnail_url,
        update_data.is_public,
        now,
        content_id,
        user_id
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("Content {} updated by user {}", content_id, user_id);
            HttpResponse::Ok().json(serde_json::json!({
                "message": "Content updated successfully"
            }))
        }
        Err(e) => {
            warn!("Failed to update content {}: {:?}", content_id, e);
            HttpResponse::InternalServerError().body("Failed to update content")
        }
    }
}

// ------------------ DELETE CONTENT ------------------

pub async fn delete_content(
    pool: web::Data<MySqlPool>,
    path: web::Path<(Uuid, Uuid)>, // (user_id, content_id)
) -> impl Responder {
    let (user_id, content_id) = path.into_inner();

    let res = sqlx::query!(
        "DELETE FROM content WHERE id = ? AND user_id = ?",
        content_id,
        user_id
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("Content {} deleted by user {}", content_id, user_id);
            HttpResponse::Ok().json(serde_json::json!({
                "message": "Content deleted successfully"
            }))
        }
        Err(e) => {
            warn!("Failed to delete content {}: {:?}", content_id, e);
            HttpResponse::InternalServerError().body("Failed to delete content")
        }
    }
}

// ------------------ ADD TAGS TO CONTENT ------------------

pub async fn add_content_tags(
    pool: web::Data<MySqlPool>,
    path: web::Path<(Uuid, Uuid)>, // (user_id, content_id)
    req: web::Json<AddTagsRequest>,
) -> impl Responder {
    let (user_id, content_id) = path.into_inner();
    let tags = &req.tags;

    // Verify content ownership
    let content = sqlx::query!(
        "SELECT id FROM content WHERE id = ? AND user_id = ?",
        content_id,
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    if content.is_err() {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "Content not found or access denied"
        }));
    }

    // Add tags
    for tag in tags {
        let _ = sqlx::query!(
            "INSERT IGNORE INTO content_tags (content_id, tag) VALUES (?, ?)",
            content_id,
            tag
        )
        .execute(pool.get_ref())
        .await;
    }

    info!("Added {} tags to content {}", tags.len(), content_id);
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Tags added successfully"
    }))
}

// ------------------ REMOVE TAGS FROM CONTENT ------------------

pub async fn remove_content_tags(
    pool: web::Data<MySqlPool>,
    path: web::Path<(Uuid, Uuid)>, // (user_id, content_id)
    req: web::Json<RemoveTagsRequest>,
) -> impl Responder {
    let (user_id, content_id) = path.into_inner();
    let tags = &req.tags;

    // Verify content ownership
    let content = sqlx::query!(
        "SELECT id FROM content WHERE id = ? AND user_id = ?",
        content_id,
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    if content.is_err() {
        return HttpResponse::NotFound().json(serde_json::json!({
            "error": "Content not found or access denied"
        }));
    }

    // Remove tags
    for tag in tags {
        let _ = sqlx::query!(
            "DELETE FROM content_tags WHERE content_id = ? AND tag = ?",
            content_id,
            tag
        )
        .execute(pool.get_ref())
        .await;
    }

    info!("Removed {} tags from content {}", tags.len(), content_id);
    HttpResponse::Ok().json(serde_json::json!({
        "message": "Tags removed successfully"
    }))
} 