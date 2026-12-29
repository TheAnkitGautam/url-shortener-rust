use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedVariant {
    pub id: Uuid,
    pub label: String,
    pub destination_url: String,
    pub traffic_percentage: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedLink {
    pub id: Uuid,
    pub code: String,
    pub is_active: bool,
    pub is_ab_test: bool,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_clicks: Option<i32>,
    pub variants: Vec<CachedVariant>,
}
