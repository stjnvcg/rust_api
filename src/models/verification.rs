use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::{DateTime, Utc};

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct VerificationRequest {
    pub id: Uuid,
    pub user_id: Uuid,
    pub document_type: DocumentType,
    pub document_url: String,
    pub status: VerificationStatus,
    pub admin_notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "ENUM('id_card', 'passport', 'drivers_license')", rename_all = "snake_case")]
pub enum DocumentType {
    IdCard,
    Passport,
    DriversLicense,
}

#[derive(Debug, Serialize, Deserialize, sqlx::Type, PartialEq)]
#[sqlx(type_name = "ENUM('pending', 'approved', 'rejected')", rename_all = "lowercase")]
pub enum VerificationStatus {
    Pending,
    Approved,
    Rejected,
}

impl Default for VerificationStatus {
    fn default() -> Self {
        VerificationStatus::Pending
    }
}

impl Default for VerificationRequest {
    fn default() -> Self {
        Self {
            id: Uuid::new_v4(),
            user_id: Uuid::new_v4(),
            document_type: DocumentType::IdCard,
            document_url: String::new(),
            status: VerificationStatus::Pending,
            admin_notes: None,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }
}

// DTOs for API requests/responses
#[derive(Debug, Serialize, Deserialize)]
pub struct CreateVerificationRequest {
    pub document_type: DocumentType,
    pub document_url: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateVerificationStatus {
    pub status: VerificationStatus,
    pub admin_notes: Option<String>,
} 