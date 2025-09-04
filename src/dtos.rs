use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone)]
pub struct Capsule {
    pub id: Uuid,
    pub public_id: String,
    pub name: String,
    pub email: String,
    pub title: String,
    pub message: String,
    pub unlock_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub is_unlocked: Option<bool>,
    pub email_sent: Option<bool>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateCapsuleRequest {
    #[validate(length(min = 1, message = "Name is Required"))]
    pub name: String,

    #[validate(email(message = "Invalid Email format"))]
    pub email: String,

    #[validate(length(min = 1, message = "Title is Required"))]
    pub title: String,

    #[validate(length(min = 1, message = "Message is Required"))]
    pub message: String,

    pub unlock_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CreateCapsuleResponse {
    pub public_id: String,
    pub unlock_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct CapsuleDto {
    pub id: Uuid,
    pub public_id: String,
    pub name: String,
    pub email: String,
    pub title: String,
    pub message: String,
    pub unlock_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub is_unlocked: bool,
}

impl From<Capsule> for CapsuleDto {
    fn from(capsule: Capsule) -> Self {
        CapsuleDto {
            id: capsule.id,
            public_id: capsule.public_id,
            name: capsule.name,
            email: capsule.email,
            title: capsule.title,
            message: capsule.message,
            unlock_at: capsule.unlock_at.unwrap(),
            created_at: capsule.created_at.unwrap(),
            is_unlocked: capsule.is_unlocked.unwrap(),
        }
    }
}
