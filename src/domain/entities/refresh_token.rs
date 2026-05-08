use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RefreshToken {
    pub id: Uuid,
    pub token: String,
    pub user_id: Uuid,
    pub expires_at: DateTime<Utc>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
    pub device_info: Option<String>,
}

impl RefreshToken {
    pub fn new(
        token: String,
        user_id: Uuid,
        expires_at: DateTime<Utc>,
        device_info: Option<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            token,
            user_id,
            expires_at,
            created_at: now,
            last_used_at: None,
            revoked_at: None,
            device_info,
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    pub fn is_revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    pub fn is_valid(&self) -> bool {
        !self.is_expired() && !self.is_revoked()
    }

    pub fn revoke(&mut self) {
        self.revoked_at = Some(Utc::now());
    }

    pub fn mark_as_used(&mut self) {
        self.last_used_at = Some(Utc::now());
    }
}