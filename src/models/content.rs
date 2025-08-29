use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Content {
    pub id: Uuid,
    pub user_id: Uuid,
    pub content_type: ContentType,
    pub title: Option<String>,
    pub description: Option<String>,
    pub file_url: String,
    pub thumbnail_url: Option<String>,
    pub duration_seconds: Option<i32>, // for videos
    pub file_size: i64,
    pub is_public: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM('video', 'image')", rename_all = "lowercase")]
pub enum ContentType {
    Video,
    Image,
}

impl Default for Content {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            content_type: ContentType::Image,
            title: None,
            description: None,
            file_url: String::new(),
            thumbnail_url: None,
            duration_seconds: None,
            file_size: 0,
            is_public: true,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

// DTOs for API requests/responses
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateContentRequest {
    pub content_type: ContentType,
    pub title: Option<String>,
    pub description: Option<String>,
    pub file_url: String,
    pub thumbnail_url: Option<String>,
    pub duration_seconds: Option<i32>,
    pub file_size: i64,
    pub is_public: bool,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateContentRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub thumbnail_url: Option<String>,
    pub is_public: Option<bool>,
} 