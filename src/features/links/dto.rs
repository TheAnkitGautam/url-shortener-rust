use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateVariantRequest {
    #[validate(length(min = 1, max = 50))]
    pub label: String,

    #[validate(url)]
    pub destination_url: String,

    #[validate(range(min = 1, max = 100))]
    pub traffic_percentage: i32,
}

#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct CreateLinkRequest {
    #[validate(url)]
    pub destination_url: Option<String>,

    pub custom_slug: Option<String>,

    pub expires_at: Option<DateTime<Utc>>,

    pub max_clicks: Option<i32>,

    #[serde(default)]
    #[validate(nested)]
    pub variants: Option<Vec<CreateVariantRequest>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkDetailsResponse {
    pub code: String,
    pub is_ab_test: bool,
    pub is_active: bool,
    pub status: i32,
    pub total_clicks: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_clicks: Option<i32>,
    pub variants: Vec<VariantDetailsResponse>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct VariantDetailsResponse {
    pub id: Uuid,
    pub label: String,
    pub destination_url: String,
    pub traffic_percentage: i32,
    pub clicks: i64,
}
#[derive(Debug, Deserialize, Validate)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLinkRequest {
    pub is_active: Option<bool>,
    pub expires_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub clear_expires_at: bool,
    pub max_clicks: Option<i32>,
    #[serde(default)]
    pub clear_max_clicks: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsQuery {
    pub days: Option<i64>,
    pub from: Option<DateTime<Utc>>,
    pub to: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantResponse {
    pub id: Uuid,
    pub label: String,
    pub destination_url: String,
    pub traffic_percentage: i32,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkResponse {
    pub id: Uuid,
    pub code: String,
    pub short_url: String,
    pub is_active: bool,
    pub is_ab_test: bool,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub max_clicks: Option<i32>,
    pub variants: Vec<VariantResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalyticsResponse {
    pub code: String,
    pub status: i32,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub total_clicks: i64,
    pub unique_visitors: i64,
    pub last_clicked_at: Option<DateTime<Utc>>,
    pub click_limit: Option<ClickLimitResponse>,
    pub clicks_by_day: Vec<DailyClickResponse>,
    pub top_referers: Vec<RefererResponse>,
    pub top_user_agents: Vec<UserAgentResponse>,
    pub variants: Vec<VariantAnalyticsResponse>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClickLimitResponse {
    pub max_clicks: i32,
    pub remaining_clicks: i32,
    pub usage_percentage: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyClickResponse {
    pub date: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RefererResponse {
    pub referer: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserAgentResponse {
    pub user_agent: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VariantAnalyticsResponse {
    pub id: Uuid,
    pub label: String,
    pub traffic_percentage: i32,
    pub clicks: i64,
    pub actual_percentage: f64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkListResponse {
    pub code: String,
    pub is_ab_test: bool,
    pub is_active: bool,
    pub status: i32,
    pub total_clicks: i64,
    pub created_at: DateTime<Utc>,
    pub expires_at: Option<DateTime<Utc>>,
    pub link_variants: Vec<VariantResponse>,
}