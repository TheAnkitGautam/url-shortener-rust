use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct LinkVariant {
    pub id: Uuid,
    pub short_link_id: Uuid,
    pub label: String,
    pub destination_url: String,
    pub traffic_percentage: i32,
    pub created_at: DateTime<Utc>,
}
