use actix_web::{web, HttpResponse, Error};
use actix_multipart::Multipart;
use sqlx::MySqlPool;
use log::{info, error};
use uuid::Uuid;
use serde::{Deserialize, Serialize};
use crate::utils::file_utils::{FileProcessor, FileUploadResult};
use crate::models::content::{ContentType, CreateContentRequest};
use chrono::Utc;
use futures_util::{TryStreamExt, StreamExt};

#[derive(Debug, Serialize, Deserialize)]
pub struct FileUploadResponse {
    pub message: String,
    pub file_info: FileInfo,
    pub content_id: Option<Uuid>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FileInfo {
    pub filename: String,
    pub file_size: u64,
    pub mime_type: String,
    pub thumbnail_url: Option<String>,
    pub file_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct BatchUploadResponse {
    pub message: String,
    pub uploaded_files: Vec<FileInfo>,
    pub failed_uploads: Vec<String>,
}

pub struct FileHandler {
    file_processor: FileProcessor,
    cdn_base_url: Option<String>,
}

impl FileHandler {
    pub fn new(upload_dir: &str, thumbnail_dir: &str, max_file_size: u64, cdn_base_url: Option<String>) -> Self {
        Self {
            file_processor: FileProcessor::new(upload_dir, thumbnail_dir, max_file_size),
            cdn_base_url,
        }
    }

    pub async fn upload_file(
        &self,
        pool: web::Data<MySqlPool>,
        user_id: web::Path<Uuid>,
        payload: Multipart,
    ) -> Result<HttpResponse, Error> {
        let user_id = user_id.into_inner();
        
        // Verify user permissions
        if let Err(_) = self.verify_user_permissions(&pool, user_id).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "User not authorized to upload files"
            })));
        }

        match self.file_processor.process_multipart_upload(payload).await {
            Ok(upload_result) => {
                let file_url = self.file_processor.get_file_url(&upload_result.file_path, self.cdn_base_url.as_deref());
                let thumbnail_url = upload_result.thumbnail_path
                    .as_ref()
                    .map(|_| self.file_processor.get_thumbnail_url(&upload_result.file_path, self.cdn_base_url.as_deref()));

                let file_info = FileInfo {
                    filename: upload_result.file_path.clone(),
                    file_size: upload_result.file_size,
                    mime_type: upload_result.mime_type.clone(),
                    thumbnail_url,
                    file_url,
                };

                info!("File uploaded successfully by user {}: {}", user_id, upload_result.file_path);
                
                Ok(HttpResponse::Ok().json(FileUploadResponse {
                    message: "File uploaded successfully".to_string(),
                    file_info,
                    content_id: None,
                }))
            }
            Err(e) => {
                error!("File upload failed: {:?}", e);
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": format!("File upload failed: {}", e)
                })))
            }
        }
    }

    pub async fn upload_file_with_content(
        &self,
        pool: web::Data<MySqlPool>,
        user_id: web::Path<Uuid>,
        payload: Multipart,
    ) -> Result<HttpResponse, Error> {
        let user_id = user_id.into_inner();
        
        // Verify user permissions
        if let Err(_) = self.verify_user_permissions(&pool, user_id).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "User not authorized to upload files"
            })));
        }

        match self.file_processor.process_multipart_upload(payload).await {
            Ok(upload_result) => {
                // Determine content type based on MIME type
                let content_type = if upload_result.mime_type.starts_with("image/") {
                    ContentType::Image
                } else if upload_result.mime_type.starts_with("video/") {
                    ContentType::Video
                } else {
                    return Ok(HttpResponse::BadRequest().json(serde_json::json!({
                        "error": "Unsupported file type"
                    })));
                };

                // Create content record
                let content_request = CreateContentRequest {
                    content_type,
                    title: None, // Could be extracted from metadata if needed
                    description: None,
                    file_url: upload_result.file_path.clone(),
                    thumbnail_url: upload_result.thumbnail_path.clone(),
                    duration_seconds: upload_result.duration_seconds.map(|d| d as i32),
                    file_size: upload_result.file_size as i64,
                    is_public: true,
                };

                match self.create_content_record(&pool, user_id, &content_request).await {
                    Ok(content_id) => {
                        let file_url = self.file_processor.get_file_url(&upload_result.file_path, self.cdn_base_url.as_deref());
                        let thumbnail_url = upload_result.thumbnail_path
                            .as_ref()
                            .map(|_| self.file_processor.get_thumbnail_url(&upload_result.file_path, self.cdn_base_url.as_deref()));

                        let file_info = FileInfo {
                            filename: upload_result.file_path,
                            file_size: upload_result.file_size,
                            mime_type: upload_result.mime_type,
                            thumbnail_url,
                            file_url,
                        };

                        info!("File uploaded with content record by user {}: {}", user_id, content_id);
                        
                        Ok(HttpResponse::Created().json(FileUploadResponse {
                            message: "File uploaded and content record created successfully".to_string(),
                            file_info,
                            content_id: Some(content_id),
                        }))
                    }
                    Err(e) => {
                        error!("Failed to create content record: {:?}", e);
                        // Clean up uploaded file if content creation fails
                        let _ = self.file_processor.delete_file(&upload_result.file_path).await;
                        
                        Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                            "error": "File uploaded but failed to create content record"
                        })))
                    }
                }
            }
            Err(e) => {
                error!("File upload failed: {:?}", e);
                Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": format!("File upload failed: {}", e)
                })))
            }
        }
    }

    pub async fn batch_upload_files(
        &self,
        pool: web::Data<MySqlPool>,
        user_id: web::Path<Uuid>,
        payload: Multipart,
    ) -> Result<HttpResponse, Error> {
        let user_id = user_id.into_inner();
        
        // Verify user permissions
        if let Err(_) = self.verify_user_permissions(&pool, user_id).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "User not authorized to upload files"
            })));
        }

        let mut uploaded_files = Vec::new();
        let mut failed_uploads = Vec::new();

        // Process multiple files from the same multipart payload
        let mut payload_clone = payload;
        while let Ok(Some(mut field)) = payload_clone.try_next().await {
            if let Some(name) = field.content_disposition().get_name() {
                if name == "files" {
                    // Process individual file
                    let mut buffer = Vec::new();
                    while let Some(chunk) = field.next().await {
                        let data = chunk.map_err(|e| {
                            actix_web::error::ErrorInternalServerError(format!("Chunk error: {}", e))
                        })?;
                        buffer.extend_from_slice(&data);
                    }

                    // Create a temporary multipart payload for this single file
                    // This is a simplified approach - in production you might want to handle this differently
                    if let Ok(upload_result) = self.process_single_file_upload(&buffer).await {
                        let file_url = self.file_processor.get_file_url(&upload_result.file_path, self.cdn_base_url.as_deref());
                        let thumbnail_url = upload_result.thumbnail_path
                            .as_ref()
                            .map(|_| self.file_processor.get_thumbnail_url(&upload_result.file_path, self.cdn_base_url.as_deref()));

                        uploaded_files.push(FileInfo {
                            filename: upload_result.file_path,
                            file_size: upload_result.file_size,
                            mime_type: upload_result.mime_type,
                            thumbnail_url,
                            file_url,
                        });
                    } else {
                        failed_uploads.push("Failed to process file".to_string());
                    }
                }
            }
        }

        info!("Batch upload completed for user {}: {} successful, {} failed", 
            user_id, uploaded_files.len(), failed_uploads.len());

        Ok(HttpResponse::Ok().json(BatchUploadResponse {
            message: "Batch upload completed".to_string(),
            uploaded_files,
            failed_uploads,
        }))
    }

    pub async fn delete_file(
        &self,
        pool: web::Data<MySqlPool>,
        path: web::Path<(Uuid, String)>, // (user_id, filename)
    ) -> Result<HttpResponse, Error> {
        let (user_id, filename) = path.into_inner();
        
        // Verify user permissions
        if let Err(_) = self.verify_user_permissions(&pool, user_id).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "User not authorized to delete files"
            })));
        }

        // Check if file is associated with user's content
        if let Err(_) = self.verify_file_ownership(&pool, user_id, &filename).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "File not found or access denied"
            })));
        }

        match self.file_processor.delete_file(&filename).await {
            Ok(_) => {
                info!("File deleted successfully by user {}: {}", user_id, filename);
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "message": "File deleted successfully"
                })))
            }
            Err(e) => {
                error!("Failed to delete file: {:?}", e);
                Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "Failed to delete file"
                })))
            }
        }
    }

    pub async fn get_file_info(
        &self,
        pool: web::Data<MySqlPool>,
        path: web::Path<(Uuid, String)>, // (user_id, filename)
    ) -> Result<HttpResponse, Error> {
        let (user_id, filename) = path.into_inner();
        
        // Verify user permissions
        if let Err(_) = self.verify_user_permissions(&pool, user_id).await {
            return Ok(HttpResponse::Forbidden().json(serde_json::json!({
                "error": "User not authorized to access file info"
            })));
        }

        // Get file information from database
        match self.get_file_metadata(&pool, user_id, &filename).await {
            Ok(file_info) => {
                Ok(HttpResponse::Ok().json(file_info))
            }
            Err(_) => {
                Ok(HttpResponse::NotFound().json(serde_json::json!({
                    "error": "File not found"
                })))
            }
        }
    }

    // Helper methods
    async fn verify_user_permissions(&self, pool: &MySqlPool, user_id: Uuid) -> Result<(), sqlx::Error> {
        let user = sqlx::query!(
            "SELECT user_type, is_verified FROM users WHERE id = ?",
            user_id
        )
        .fetch_one(pool)
        .await?;

        if user.user_type.as_deref() != Some("performer") {
            return Err(sqlx::Error::RowNotFound);
        }
        if user.is_verified != Some(1) {
            return Err(sqlx::Error::RowNotFound);
        }

        Ok(())
    }

    async fn verify_file_ownership(&self, pool: &MySqlPool, user_id: Uuid, filename: &str) -> Result<(), sqlx::Error> {
        sqlx::query!(
            "SELECT id FROM content WHERE user_id = ? AND file_url = ?",
            user_id,
            filename
        )
        .fetch_one(pool)
        .await?;
        Ok(())
    }

    async fn create_content_record(
        &self,
        pool: &MySqlPool,
        user_id: Uuid,
        content_request: &CreateContentRequest,
    ) -> Result<Uuid, sqlx::Error> {
        let content_id = Uuid::new_v4();
        let now = Utc::now();

        sqlx::query!(
            "INSERT INTO content (id, user_id, content_type, title, description, file_url, thumbnail_url, duration_seconds, file_size, is_public, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
            content_id,
            user_id,
            content_request.content_type,
            content_request.title,
            content_request.description,
            content_request.file_url,
            content_request.thumbnail_url,
            content_request.duration_seconds,
            content_request.file_size,
            content_request.is_public,
            now,
            now
        )
        .execute(pool)
        .await?;

        Ok(content_id)
    }

    async fn process_single_file_upload(&self, file_bytes: &[u8]) -> Result<FileUploadResult, Box<dyn std::error::Error>> {
        // This is a simplified version for batch uploads
        // In production, you'd want more sophisticated handling
        let filename = format!("file_{}.bin", Uuid::new_v4());
        let content_type = "application/octet-stream";
        
        // Create a temporary file and process it
        let _temp_file = crate::utils::file_utils::save_temp_file(file_bytes).await?;
        
        // For now, just return a basic result
        Ok(FileUploadResult {
            file_path: filename,
            file_size: file_bytes.len() as u64,
            mime_type: content_type.to_string(),
            thumbnail_path: None,
            duration_seconds: None,
        })
    }

    async fn get_file_metadata(&self, pool: &MySqlPool, user_id: Uuid, filename: &str) -> Result<FileInfo, sqlx::Error> {
        let content = sqlx::query!(
            "SELECT * FROM content WHERE user_id = ? AND file_url = ?",
            user_id,
            filename
        )
        .fetch_one(pool)
        .await?;

        let file_url = self.file_processor.get_file_url(&content.file_url, self.cdn_base_url.as_deref());
        let thumbnail_url = content.thumbnail_url
            .as_ref()
            .map(|_| self.file_processor.get_thumbnail_url(&content.file_url, self.cdn_base_url.as_deref()));

        Ok(FileInfo {
            filename: content.file_url,
            file_size: content.file_size.unwrap_or(0) as u64,
            mime_type: "application/octet-stream".to_string(), // Could be stored in DB
            thumbnail_url,
            file_url,
        })
    }
} 