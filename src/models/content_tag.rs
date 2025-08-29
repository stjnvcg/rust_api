use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct ContentTag {
    pub content_id: Uuid,
    pub tag: String,
}

impl Default for ContentTag {
    fn default() -> Self {
        Self {
            content_id: Uuid::new_v4(),
            tag: String::new(),
        }
    }
}

// DTOs for API requests/responses
#[derive(Debug, Serialize, Deserialize)]
pub struct AddTagsRequest {
    pub tags: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemoveTagsRequest {
    pub tags: Vec<String>,
} 