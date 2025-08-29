use std::env;

#[derive(Debug, Clone)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

#[derive(Debug, Clone)]
pub struct FileConfig {
    pub upload_dir: String,
    pub thumbnail_dir: String,
    pub max_file_size: u64,
    pub cdn_base_url: Option<String>,
    pub allowed_image_types: Vec<String>,
    pub allowed_video_types: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database: DatabaseConfig,
    pub file: FileConfig,
    pub jwt_secret: String,
    pub server_port: u16,
}

impl AppConfig {
    pub fn from_env() -> Self {
        Self {
            database: DatabaseConfig {
                url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
                max_connections: env::var("DATABASE_MAX_CONNECTIONS")
                    .unwrap_or_else(|_| "5".to_string())
                    .parse()
                    .expect("DATABASE_MAX_CONNECTIONS must be a valid number"),
            },
            file: FileConfig {
                upload_dir: env::var("UPLOAD_DIR").unwrap_or_else(|_| "uploads".to_string()),
                thumbnail_dir: env::var("THUMBNAIL_DIR").unwrap_or_else(|_| "thumbnails".to_string()),
                max_file_size: env::var("MAX_FILE_SIZE")
                    .unwrap_or_else(|_| "104857600".to_string()) // 100MB default
                    .parse()
                    .expect("MAX_FILE_SIZE must be a valid number"),
                cdn_base_url: env::var("CDN_BASE_URL").ok(),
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
            },
            jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            server_port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .expect("SERVER_PORT must be a valid number"),
        }
    }
}
