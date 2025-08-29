use std::path::{Path, PathBuf};
use std::fs;
use std::io::Write;
use tokio::fs as tokio_fs;
use futures::{StreamExt, TryStreamExt};
use actix_multipart::Multipart;
use actix_web::web::Bytes;
use image::{ImageFormat};
use log::info;
use uuid::Uuid;
use mime::Mime;
use mime_guess::MimeGuess;
use tempfile::NamedTempFile;
use std::collections::HashMap;

pub struct FileUploadResult {
    pub file_path: String,
    pub file_size: u64,
    pub mime_type: String,
    pub thumbnail_path: Option<String>,
    pub duration_seconds: Option<u32>,
}

pub struct FileProcessor {
    upload_dir: PathBuf,
    thumbnail_dir: PathBuf,
    max_file_size: u64,
    allowed_image_types: Vec<String>,
    allowed_video_types: Vec<String>,
}

impl FileProcessor {
    pub fn new(upload_dir: &str, thumbnail_dir: &str, max_file_size: u64) -> Self {
        let upload_path = PathBuf::from(upload_dir);
        let thumbnail_path = PathBuf::from(thumbnail_dir);
        
        // Create directories if they don't exist
        if !upload_path.exists() {
            fs::create_dir_all(&upload_path).expect("Failed to create upload directory");
        }
        if !thumbnail_path.exists() {
            fs::create_dir_all(&thumbnail_path).expect("Failed to create thumbnail directory");
        }

        Self {
            upload_dir: upload_path,
            thumbnail_dir: thumbnail_path,
            max_file_size,
            allowed_image_types: vec![
                "image/jpeg".to_string(),
                "image/jpg".to_string(),
                "image/png".to_string(),
                "image/gif".to_string(),
                "image/webp".to_string(),
            ],
            allowed_video_types: vec![
                "video/mp4".to_string(),
                "video/avi".to_string(),
                "video/mov".to_string(),
                "video/wmv".to_string(),
                "video/flv".to_string(),
                "video/webm".to_string(),
            ],
        }
    }

    pub async fn process_multipart_upload(
        &self,
        mut payload: Multipart,
    ) -> Result<FileUploadResult, Box<dyn std::error::Error>> {
        let mut file_data: Option<(String, Vec<u8>, String)> = None;
        let mut metadata: HashMap<String, String> = HashMap::new();

        while let Ok(Some(mut field)) = payload.try_next().await {
            let content_disposition = field.content_disposition();
            
            if let Some(name) = content_disposition.get_name() {
                let name_str = name.to_string();
                match name_str.as_str() {
                    "file" => {
                        let mut buffer = Vec::new();
                        let content_type = field.content_type().map(|ct| ct.to_string()).unwrap_or_default();
                        let filename = content_disposition
                            .get_filename()
                            .map(|f| f.to_string())
                            .unwrap_or_else(|| format!("file_{}.bin", Uuid::new_v4()));
                        
                        while let Some(chunk) = field.next().await {
                            let data: Bytes = chunk?;
                            buffer.extend_from_slice(&data);
                        }
                        
                        file_data = Some((filename, buffer, content_type));
                    }
                    "title" | "description" | "is_public" => {
                        let mut value = String::new();
                        while let Some(chunk) = field.next().await {
                            let data: Bytes = chunk?;
                            value.push_str(&String::from_utf8_lossy(&data));
                        }
                        metadata.insert(name_str, value);
                    }
                    _ => {}
                }
            }
        }

        if let Some((filename, file_bytes, content_type)) = file_data {
            self.process_file_upload(&filename, &file_bytes, &content_type, &metadata).await
        } else {
            Err("No file found in upload".into())
        }
    }

    async fn process_file_upload(
        &self,
        filename: &str,
        file_bytes: &[u8],
        content_type: &str,
        _metadata: &HashMap<String, String>,
    ) -> Result<FileUploadResult, Box<dyn std::error::Error>> {
        // Validate file size
        if file_bytes.len() as u64 > self.max_file_size {
            return Err(format!("File size {} exceeds maximum allowed size {}", 
                file_bytes.len(), self.max_file_size).into());
        }

        // Validate file type
        if !self.is_allowed_file_type(content_type) {
            return Err(format!("File type {} is not allowed", content_type).into());
        }

        // Generate unique filename
        let file_extension = Path::new(filename)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("bin");
        
        let unique_filename = format!("{}.{}", Uuid::new_v4(), file_extension);
        let file_path = self.upload_dir.join(&unique_filename);

        // Save file
        tokio_fs::write(&file_path, file_bytes).await?;
        let file_size = file_bytes.len() as u64;

        info!("File uploaded successfully: {} ({} bytes)", unique_filename, file_size);

        // Process file based on type
        let mut result = FileUploadResult {
            file_path: unique_filename.clone(),
            file_size,
            mime_type: content_type.to_string(),
            thumbnail_path: None,
            duration_seconds: None,
        };

        if self.is_image_type(content_type) {
            if let Ok(thumbnail_path) = self.generate_thumbnail(&file_path, &unique_filename).await {
                result.thumbnail_path = Some(thumbnail_path);
            }
        } else if self.is_video_type(content_type) {
            // For videos, we could extract duration here
            // For now, we'll just note that it's a video
            info!("Video file uploaded: {}", unique_filename);
        }

        Ok(result)
    }

    async fn generate_thumbnail(
        &self,
        file_path: &Path,
        filename: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let img = image::open(file_path)?;
        
        // Resize image to thumbnail dimensions
        let thumbnail = img.resize(300, 300, image::imageops::FilterType::Lanczos3);
        
        // Generate thumbnail filename
        let thumbnail_filename = format!("thumb_{}", filename);
        let thumbnail_path = self.thumbnail_dir.join(&thumbnail_filename);
        
        // Save thumbnail
        thumbnail.save_with_format(&thumbnail_path, ImageFormat::Jpeg)?;
        
        info!("Thumbnail generated: {}", thumbnail_filename);
        Ok(thumbnail_filename)
    }

    fn is_allowed_file_type(&self, content_type: &str) -> bool {
        self.allowed_image_types.contains(&content_type.to_string()) ||
        self.allowed_video_types.contains(&content_type.to_string())
    }

    fn is_image_type(&self, content_type: &str) -> bool {
        self.allowed_image_types.contains(&content_type.to_string())
    }

    fn is_video_type(&self, content_type: &str) -> bool {
        self.allowed_video_types.contains(&content_type.to_string())
    }

    pub async fn delete_file(&self, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
        let file_path = self.upload_dir.join(filename);
        if file_path.exists() {
            tokio_fs::remove_file(&file_path).await?;
            info!("File deleted: {}", filename);
        }

        // Also delete thumbnail if it exists
        let thumbnail_filename = format!("thumb_{}", filename);
        let thumbnail_path = self.thumbnail_dir.join(&thumbnail_filename);
        if thumbnail_path.exists() {
            tokio_fs::remove_file(&thumbnail_path).await?;
            info!("Thumbnail deleted: {}", thumbnail_filename);
        }

        Ok(())
    }

    pub fn get_file_url(&self, filename: &str, cdn_base_url: Option<&str>) -> String {
        if let Some(cdn_url) = cdn_base_url {
            format!("{}/{}", cdn_url.trim_end_matches('/'), filename)
        } else {
            format!("/files/{}", filename)
        }
    }

    pub fn get_thumbnail_url(&self, filename: &str, cdn_base_url: Option<&str>) -> String {
        let thumbnail_filename = format!("thumb_{}", filename);
        self.get_file_url(&thumbnail_filename, cdn_base_url)
    }
}

// Utility functions for file operations
pub async fn save_temp_file(data: &[u8]) -> Result<NamedTempFile, Box<dyn std::error::Error>> {
    let mut temp_file = NamedTempFile::new()?;
    temp_file.write_all(data)?;
    Ok(temp_file)
}

pub fn get_file_extension(filename: &str) -> Option<&str> {
    Path::new(filename)
        .extension()
        .and_then(|ext| ext.to_str())
}

pub fn sanitize_filename(filename: &str) -> String {
    filename
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '.' || c == '-' || c == '_' { c } else { '_' })
        .collect()
}

pub fn get_mime_type_from_filename(filename: &str) -> Mime {
    MimeGuess::from_path(filename)
        .first_or_octet_stream()
} 