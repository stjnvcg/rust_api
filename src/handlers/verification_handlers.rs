use actix_web::{web, HttpResponse, Responder};
use sqlx::MySqlPool;
use log::{info, warn};
use uuid::Uuid;
use crate::models::verification::{CreateVerificationRequest, UpdateVerificationStatus, VerificationStatus};
use chrono::Utc;

// ------------------ SUBMIT VERIFICATION REQUEST ------------------

pub async fn submit_verification(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<Uuid>,
    req: web::Json<CreateVerificationRequest>,
) -> impl Responder {
    let user_id = user_id.into_inner();
    let verification_data = req.into_inner();
    let now = Utc::now();

    // Check if user is a performer
    let user = sqlx::query!(
        "SELECT user_type FROM users WHERE id = ?",
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    match user {
        Ok(u) => {
            if u.user_type.as_deref() != Some("performer") {
                return HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "Only performers can submit verification requests"
                }));
            }
        }
        Err(_) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "User not found"
            }));
        }
    }

    // Check if user already has a pending verification request
    let existing_request = sqlx::query!(
        "SELECT id FROM verification_requests WHERE user_id = ? AND status = 'pending'",
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    if existing_request.is_ok() {
        return HttpResponse::Conflict().json(serde_json::json!({
            "error": "User already has a pending verification request"
        }));
    }

    let verification_id = Uuid::new_v4();
    let res = sqlx::query!(
        "INSERT INTO verification_requests (id, user_id, document_type, document_url, status, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
        verification_id,
        user_id,
        verification_data.document_type,
        verification_data.document_url,
        VerificationStatus::Pending,
        now,
        now
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            info!("Verification request submitted by performer {}", user_id);
            HttpResponse::Created().json(serde_json::json!({
                "message": "Verification request submitted successfully",
                "verification_id": verification_id,
                "status": "pending"
            }))
        }
        Err(e) => {
            warn!("Failed to submit verification request: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to submit verification request")
        }
    }
}

// ------------------ GET VERIFICATION STATUS ------------------

pub async fn get_verification_status(
    pool: web::Data<MySqlPool>,
    user_id: web::Path<Uuid>,
) -> impl Responder {
    let user_id = user_id.into_inner();
    
    let verification = sqlx::query!(
        "SELECT * FROM verification_requests WHERE user_id = ? ORDER BY created_at DESC LIMIT 1",
        user_id
    )
    .fetch_one(pool.get_ref())
    .await;

    match verification {
        Ok(v) => {
            info!("Verification status retrieved for user {}", user_id);
            HttpResponse::Ok().json(serde_json::json!({
                "id": v.id,
                "user_id": v.user_id,
                "document_type": v.document_type,
                "document_url": v.document_url,
                "status": v.status,
                "admin_notes": v.admin_notes,
                "created_at": v.created_at,
                "updated_at": v.updated_at
            }))
        }
        Err(_) => HttpResponse::NotFound().json(serde_json::json!({
            "error": "No verification request found"
        }))
    }
}

// ------------------ GET ALL PENDING VERIFICATIONS (ADMIN) ------------------

pub async fn get_pending_verifications(
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    let verifications = sqlx::query!(
        "SELECT vr.*, u.username, u.display_name FROM verification_requests vr 
         JOIN users u ON vr.user_id = u.id 
         WHERE vr.status = 'pending' 
         ORDER BY vr.created_at ASC"
    )
    .fetch_all(pool.get_ref())
    .await;

    match verifications {
        Ok(verification_list) => {
            info!("Retrieved {} pending verification requests", verification_list.len());
            // Convert to serializable format
            let serializable_verifications: Vec<serde_json::Value> = verification_list
                .iter()
                .map(|v| serde_json::json!({
                    "id": v.id,
                    "user_id": v.user_id,
                    "document_type": v.document_type,
                    "document_url": v.document_url,
                    "status": v.status,
                    "admin_notes": v.admin_notes,
                    "created_at": v.created_at,
                    "updated_at": v.updated_at,
                    "username": v.username,
                    "display_name": v.display_name
                }))
                .collect();
            HttpResponse::Ok().json(serializable_verifications)
        }
        Err(e) => {
            warn!("Failed to retrieve pending verifications: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to retrieve verification requests")
        }
    }
}

// ------------------ UPDATE VERIFICATION STATUS (ADMIN) ------------------

pub async fn update_verification_status(
    pool: web::Data<MySqlPool>,
    verification_id: web::Path<Uuid>,
    req: web::Json<UpdateVerificationStatus>,
) -> impl Responder {
    let verification_id = verification_id.into_inner();
    let update_data = req.into_inner();
    let now = Utc::now();

    // Update verification status
    let res = sqlx::query!(
        "UPDATE verification_requests SET status = ?, admin_notes = ?, updated_at = ? WHERE id = ?",
        update_data.status,
        update_data.admin_notes,
        now,
        verification_id
    )
    .execute(pool.get_ref())
    .await;

    match res {
        Ok(_) => {
            // If approved, update user verification status
            if update_data.status == VerificationStatus::Approved {
                let _ = sqlx::query!(
                    "UPDATE users u 
                     JOIN verification_requests vr ON u.id = vr.user_id 
                     SET u.is_verified = TRUE, u.updated_at = ? 
                     WHERE vr.id = ?",
                    now,
                    verification_id
                )
                .execute(pool.get_ref())
                .await;
            }

            info!("Verification {} status updated to {:?}", verification_id, update_data.status);
            HttpResponse::Ok().json(serde_json::json!({
                "message": "Verification status updated successfully",
                "status": update_data.status
            }))
        }
        Err(e) => {
            warn!("Failed to update verification status: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to update verification status")
        }
    }
}

// ------------------ GET VERIFICATION HISTORY (ADMIN) ------------------

pub async fn get_verification_history(
    pool: web::Data<MySqlPool>,
) -> impl Responder {
    let verifications = sqlx::query!(
        "SELECT vr.*, u.username, u.display_name FROM verification_requests vr 
         JOIN users u ON vr.user_id = u.id 
         ORDER BY vr.updated_at DESC"
    )
    .fetch_all(pool.get_ref())
    .await;

    match verifications {
        Ok(verification_list) => {
            info!("Retrieved {} verification requests from history", verification_list.len());
            // Convert to serializable format
            let serializable_verifications: Vec<serde_json::Value> = verification_list
                .iter()
                .map(|v| serde_json::json!({
                    "id": v.id,
                    "user_id": v.user_id,
                    "document_type": v.document_type,
                    "document_url": v.document_url,
                    "status": v.status,
                    "admin_notes": v.admin_notes,
                    "created_at": v.created_at,
                    "updated_at": v.updated_at,
                    "username": v.username,
                    "display_name": v.display_name
                }))
                .collect();
            HttpResponse::Ok().json(serializable_verifications)
        }
        Err(e) => {
            warn!("Failed to retrieve verification history: {:?}", e);
            HttpResponse::InternalServerError().body("Failed to retrieve verification history")
        }
    }
} 