use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct RefreshToken {
    pub id: Uuid,
    pub user_id: Uuid,
    pub token_hash: String,
    pub expires_at_utc: DateTime<Utc>,
    pub revoked_at_utc: Option<DateTime<Utc>>,
    pub revoked_by_ip: Option<String>,
    pub created_by_ip: String,
    pub replaced_by_token_hash: Option<String>,
    pub created_at: DateTime<Utc>,
}

impl RefreshToken {
    #[allow(dead_code)]
    pub fn is_expired(&self) -> bool {
        Utc::now() >= self.expires_at_utc
    }

    #[allow(dead_code)]
    pub fn is_active(&self) -> bool {
        self.revoked_at_utc.is_none() && !self.is_expired()
    }
}
