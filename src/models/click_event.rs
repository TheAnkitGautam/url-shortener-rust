use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct ClickEvent {
    pub id: Uuid,
    pub short_link_id: Uuid,
    pub variant_id: Option<Uuid>,
    pub clicked_at: DateTime<Utc>,
    pub ip_address: String,
    pub user_agent: String,
    pub referer: String,
}
