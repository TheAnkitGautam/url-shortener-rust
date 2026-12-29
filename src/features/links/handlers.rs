use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use rand::distributions::Alphanumeric;
use rand::Rng;
use uuid::Uuid;
use validator::Validate;

use super::dto::*;
use crate::{
    common::{
        errors::{AppError, AppResult},
        pagination::{PagedResult, PaginationParams},
    },
    infrastructure::{auth::extractor::AuthUser, cache::cache_keys},
    models::{link_variant::LinkVariant, short_link::ShortLink},
    AppState,
};

pub async fn create_link(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Json(req): Json<CreateLinkRequest>,
) -> AppResult<(StatusCode, Json<LinkResponse>)> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let supplied_variants = req.variants.unwrap_or_default();

    // A/B testing requires at least two variants.
    if supplied_variants.len() == 1 {
        return Err(AppError::BadRequest(
            "A/B testing requires at least two variants".to_string(),
        ));
    }

    let is_ab_test = supplied_variants.len() >= 2;

    // Normal links use the destination URL as their default variant.
    let variants = if is_ab_test {
        let total: i32 = supplied_variants.iter().map(|v| v.traffic_percentage).sum();

        if total != 100 {
            return Err(AppError::BadRequest(
                "Traffic percentages must sum to 100".to_string(),
            ));
        }

        supplied_variants
    } else {
        let destination_url = req.destination_url.ok_or_else(|| {
            AppError::BadRequest("Destination URL is required for a normal short link".to_string())
        })?;

        vec![CreateVariantRequest {
            label: "Default".to_string(),
            destination_url,
            traffic_percentage: 100,
        }]
    };

    let code = match &req.custom_slug {
        Some(custom_slug) => {
            let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM short_links WHERE code = $1")
                .bind(custom_slug)
                .fetch_one(&state.db)
                .await?;

            if count > 0 {
                return Err(AppError::Conflict(
                    "This custom code is already taken".to_string(),
                ));
            }

            custom_slug.clone()
        }
        None => generate_unique_code(&state).await?,
    };

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    let link_id = Uuid::new_v4();

    // Insert the link and all its variants in one transaction.
    let mut tx = state.db.begin().await?;

    sqlx::query(
        "INSERT INTO short_links
         (id, code, user_id, is_active, is_ab_test, expires_at,
          max_clicks, created_at, updated_at)
         VALUES ($1, $2, $3, true, $4, $5, $6, NOW(), NOW())",
    )
    .bind(link_id)
    .bind(&code)
    .bind(user_id)
    .bind(is_ab_test)
    .bind(req.expires_at)
    .bind(req.max_clicks)
    .execute(&mut *tx)
    .await?;

    let mut variant_responses = Vec::new();

    for variant in variants {
        let variant_id = Uuid::new_v4();

        sqlx::query(
            "INSERT INTO link_variants
             (id, short_link_id, label, destination_url,
              traffic_percentage, created_at)
             VALUES ($1, $2, $3, $4, $5, NOW())",
        )
        .bind(variant_id)
        .bind(link_id)
        .bind(&variant.label)
        .bind(&variant.destination_url)
        .bind(variant.traffic_percentage)
        .execute(&mut *tx)
        .await?;

        variant_responses.push(VariantResponse {
            id: variant_id,
            label: variant.label,
            destination_url: variant.destination_url,
            traffic_percentage: variant.traffic_percentage,
        });
    }

    tx.commit().await?;

    let short_url = format!("{}/{}", state.config.base_url, code);

    Ok((
        StatusCode::CREATED,
        Json(LinkResponse {
            id: link_id,
            code,
            short_url,
            is_active: true,
            is_ab_test,
            created_at: chrono::Utc::now(),
            expires_at: req.expires_at,
            max_clicks: req.max_clicks,
            variants: variant_responses,
        }),
    ))
}

pub async fn get_links(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Query(pagination): Query<PaginationParams>,
) -> AppResult<Json<PagedResult<LinkListResponse>>> {
    pagination.validate().map_err(AppError::BadRequest)?;

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    let offset = pagination.offset();

    // Get total number of links owned by the user.
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM short_links
         WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;

    // Fetch paginated links.
    let links: Vec<ShortLink> = sqlx::query_as(
        "SELECT *
         FROM short_links
         WHERE user_id = $1
         ORDER BY created_at DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(user_id)
    .bind(pagination.page_size)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;

    let mut responses = Vec::new();

    for link in links {
        // Get lifetime click count for this link.
        let total_clicks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM click_events
             WHERE short_link_id = $1",
        )
        .bind(link.id)
        .fetch_one(&state.db)
        .await?;

        // Fetch variants belonging to this link.
        let variants: Vec<LinkVariant> = sqlx::query_as(
            "SELECT *
             FROM link_variants
             WHERE short_link_id = $1",
        )
        .bind(link.id)
        .fetch_all(&state.db)
        .await?;

        // Calculate current link status.
        // Disabled = 0
        // Expired = 1
        // ClickLimitReached = 2
        // Active = 3
        let now = chrono::Utc::now();

        let status = if !link.is_active {
            0
        } else if link.expires_at.is_some_and(|expiry| expiry <= now) {
            1
        } else if link
            .max_clicks
            .is_some_and(|limit| total_clicks >= limit as i64)
        {
            2
        } else {
            3
        };

        // Convert database variants into API response variants.
        let link_variants = variants
            .into_iter()
            .map(|variant| VariantResponse {
                id: variant.id,
                label: variant.label,
                destination_url: variant.destination_url,
                traffic_percentage: variant.traffic_percentage,
            })
            .collect();

        responses.push(LinkListResponse {
            code: link.code,
            is_ab_test: link.is_ab_test,
            is_active: link.is_active,
            status,
            total_clicks,
            created_at: link.created_at,
            expires_at: link.expires_at,
            link_variants,
        });
    }

    Ok(Json(PagedResult::new(
        responses,
        total,
        pagination.page,
        pagination.page_size,
    )))
}

pub async fn get_link(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(code): Path<String>,
) -> AppResult<Json<LinkDetailsResponse>> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    let link: Option<ShortLink> =
        sqlx::query_as("SELECT * FROM short_links WHERE code = $1 AND user_id = $2")
            .bind(&code)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    let link = link.ok_or_else(|| AppError::NotFound("Link not found".to_string()))?;

    // Get lifetime click count.
    let total_clicks: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM click_events WHERE short_link_id = $1")
            .bind(link.id)
            .fetch_one(&state.db)
            .await?;

    let variants: Vec<LinkVariant> =
        sqlx::query_as("SELECT * FROM link_variants WHERE short_link_id = $1")
            .bind(link.id)
            .fetch_all(&state.db)
            .await?;

    let now = chrono::Utc::now();

    // Disabled=0, Expired=1, ClickLimitReached=2, Active=3.
    let status = if !link.is_active {
        0
    } else if link.expires_at.is_some_and(|expiry| expiry <= now) {
        1
    } else if link
        .max_clicks
        .is_some_and(|limit| total_clicks >= limit as i64)
    {
        2
    } else {
        3
    };

    Ok(Json(LinkDetailsResponse {
        code: link.code,
        is_ab_test: link.is_ab_test,
        is_active: link.is_active,
        status,
        total_clicks,
        created_at: link.created_at,
        expires_at: link.expires_at,
        max_clicks: link.max_clicks,
        variants: variants
            .into_iter()
            .map(|v| VariantResponse {
                id: v.id,
                label: v.label,
                destination_url: v.destination_url,
                traffic_percentage: v.traffic_percentage,
            })
            .collect(),
    }))
}

pub async fn update_link(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(code): Path<String>,
    Json(req): Json<UpdateLinkRequest>,
) -> AppResult<Json<LinkResponse>> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    let link: Option<ShortLink> =
        sqlx::query_as("SELECT * FROM short_links WHERE code = $1 AND user_id = $2")
            .bind(&code)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    let link = link.ok_or_else(|| AppError::NotFound("Link not found".to_string()))?;

    sqlx::query(
        "UPDATE short_links SET
         is_active = COALESCE($1, is_active),
         expires_at = COALESCE($2, expires_at),
         max_clicks = COALESCE($3, max_clicks),
         updated_at = NOW()
         WHERE id = $4",
    )
    .bind(req.is_active)
    .bind(req.expires_at)
    .bind(req.max_clicks)
    .bind(link.id)
    .execute(&state.db)
    .await?;

    state.redis.delete(&cache_keys::redirect_key(&code)).await?;

    let updated: ShortLink = sqlx::query_as("SELECT * FROM short_links WHERE id = $1")
        .bind(link.id)
        .fetch_one(&state.db)
        .await?;

    let variants: Vec<LinkVariant> =
        sqlx::query_as("SELECT * FROM link_variants WHERE short_link_id = $1")
            .bind(updated.id)
            .fetch_all(&state.db)
            .await?;

    let short_url = format!("{}/{}", state.config.base_url, updated.code);

    Ok(Json(link_to_response(updated, variants, &short_url)))
}

pub async fn delete_link(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(code): Path<String>,
) -> AppResult<StatusCode> {
    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    let link: Option<ShortLink> =
        sqlx::query_as("SELECT * FROM short_links WHERE code = $1 AND user_id = $2")
            .bind(&code)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    let link = link.ok_or_else(|| AppError::NotFound("Link not found".to_string()))?;

    sqlx::query("DELETE FROM link_variants WHERE short_link_id = $1")
        .bind(link.id)
        .execute(&state.db)
        .await?;

    sqlx::query("DELETE FROM short_links WHERE id = $1")
        .bind(link.id)
        .execute(&state.db)
        .await?;

    state.redis.delete(&cache_keys::redirect_key(&code)).await?;
    state.redis.delete(&cache_keys::clicks_key(&code)).await?;

    Ok(StatusCode::NO_CONTENT)
}

pub async fn get_analytics(
    State(state): State<AppState>,
    AuthUser(claims): AuthUser,
    Path(code): Path<String>,
    Query(query): Query<AnalyticsQuery>,
) -> AppResult<Json<AnalyticsResponse>> {
    use chrono::{Duration, Utc};

    let user_id = Uuid::parse_str(&claims.sub)
        .map_err(|_| AppError::Unauthorized("Invalid user ID".to_string()))?;

    // Only return analytics for links owned by this user.
    let link: Option<ShortLink> =
        sqlx::query_as("SELECT * FROM short_links WHERE code = $1 AND user_id = $2")
            .bind(&code)
            .bind(user_id)
            .fetch_optional(&state.db)
            .await?;

    let link = link.ok_or_else(|| AppError::NotFound("Link not found".to_string()))?;

    // Default to the last 30 days.
    let now = Utc::now();
    let to = query.to.unwrap_or(now);
    let from = query.from.unwrap_or_else(|| to - Duration::days(30));

    if from > to {
        return Err(AppError::BadRequest(
            "The from date must be before or equal to the to date".to_string(),
        ));
    }

    // Clicks during the selected date range.
    let total_clicks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM click_events
         WHERE short_link_id = $1
           AND clicked_at >= $2
           AND clicked_at <= $3",
    )
    .bind(link.id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.db)
    .await?;

    // Unique visitors during the selected date range.
    let unique_visitors: i64 = sqlx::query_scalar(
        "SELECT COUNT(DISTINCT ip_address)
         FROM click_events
         WHERE short_link_id = $1
           AND clicked_at >= $2
           AND clicked_at <= $3
           AND ip_address <> ''",
    )
    .bind(link.id)
    .bind(from)
    .bind(to)
    .fetch_one(&state.db)
    .await?;

    // Most recent click across the link's entire lifetime.
    let last_clicked_at: Option<chrono::DateTime<Utc>> = sqlx::query_scalar(
        "SELECT MAX(clicked_at)
             FROM click_events
             WHERE short_link_id = $1",
    )
    .bind(link.id)
    .fetch_one(&state.db)
    .await?;

    // Daily clicks. Generate dates with zero clicks too,
    // so the chart has a continuous date range.
    let daily_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT
             TO_CHAR(days.day, 'YYYY-MM-DD') AS date,
             COUNT(events.id)::BIGINT AS count
         FROM generate_series(
             $2::date,
             $3::date,
             INTERVAL '1 day'
         ) AS days(day)
         LEFT JOIN click_events events
             ON events.short_link_id = $1
             AND events.clicked_at >= days.day
             AND events.clicked_at < days.day + INTERVAL '1 day'
             AND events.clicked_at >= $2
             AND events.clicked_at <= $3
         GROUP BY days.day
         ORDER BY days.day",
    )
    .bind(link.id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.db)
    .await?;

    let clicks_by_day = daily_rows
        .into_iter()
        .map(|(date, count)| DailyClickResponse { date, count })
        .collect();

    // Top referers during the selected date range.
    let referer_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT
             CASE
                 WHEN BTRIM(referer) = '' THEN 'Direct'
                 ELSE referer
             END AS referer,
             COUNT(*)::BIGINT AS count
         FROM click_events
         WHERE short_link_id = $1
           AND clicked_at >= $2
           AND clicked_at <= $3
         GROUP BY 1
         ORDER BY count DESC
         LIMIT 5",
    )
    .bind(link.id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.db)
    .await?;

    let top_referers = referer_rows
        .into_iter()
        .map(|(referer, count)| RefererResponse { referer, count })
        .collect();

    // Top user agents during the selected date range.
    let user_agent_rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT
             CASE
                 WHEN BTRIM(user_agent) = '' THEN 'Unknown'
                 ELSE user_agent
             END AS user_agent,
             COUNT(*)::BIGINT AS count
         FROM click_events
         WHERE short_link_id = $1
           AND clicked_at >= $2
           AND clicked_at <= $3
         GROUP BY 1
         ORDER BY count DESC
         LIMIT 5",
    )
    .bind(link.id)
    .bind(from)
    .bind(to)
    .fetch_all(&state.db)
    .await?;

    let top_user_agents = user_agent_rows
        .into_iter()
        .map(|(user_agent, count)| UserAgentResponse { user_agent, count })
        .collect();

    // Variant performance during the selected date range.
    let variants: Vec<LinkVariant> =
        sqlx::query_as("SELECT * FROM link_variants WHERE short_link_id = $1")
            .bind(link.id)
            .fetch_all(&state.db)
            .await?;

    let mut variant_analytics = Vec::new();

    for variant in variants {
        let clicks: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM click_events
             WHERE variant_id = $1
               AND short_link_id = $2
               AND clicked_at >= $3
               AND clicked_at <= $4",
        )
        .bind(variant.id)
        .bind(link.id)
        .bind(from)
        .bind(to)
        .fetch_one(&state.db)
        .await?;

        let actual_percentage = if total_clicks > 0 {
            (clicks as f64 / total_clicks as f64) * 100.0
        } else {
            0.0
        };

        variant_analytics.push(VariantAnalyticsResponse {
            id: variant.id,
            label: variant.label,
            traffic_percentage: variant.traffic_percentage,
            clicks,
            actual_percentage,
        });
    }

    // Lifetime click count is used for status and click-limit usage.
    // It must not be restricted to the selected analytics date range.
    let lifetime_clicks: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM click_events
         WHERE short_link_id = $1",
    )
    .bind(link.id)
    .fetch_one(&state.db)
    .await?;

    // Disabled=0, Expired=1, ClickLimitReached=2, Active=3.
    let status = if !link.is_active {
        0
    } else if link.expires_at.is_some_and(|expiry| expiry <= now) {
        1
    } else if link
        .max_clicks
        .is_some_and(|limit| lifetime_clicks >= limit as i64)
    {
        2
    } else {
        3
    };

    let click_limit = link.max_clicks.map(|max_clicks| {
        let remaining_clicks =
            (max_clicks as i64 - lifetime_clicks).clamp(0, max_clicks as i64) as i32;

        let usage_percentage = if max_clicks > 0 {
            ((lifetime_clicks as f64 / max_clicks as f64) * 100.0).clamp(0.0, 100.0)
        } else {
            0.0
        };

        ClickLimitResponse {
            max_clicks,
            remaining_clicks,
            usage_percentage,
        }
    });

    Ok(Json(AnalyticsResponse {
        code: link.code,
        status,
        created_at: link.created_at,
        expires_at: link.expires_at,
        total_clicks,
        unique_visitors,
        last_clicked_at,
        click_limit,
        clicks_by_day,
        top_referers,
        top_user_agents,
        variants: variant_analytics,
    }))
}

fn link_to_response(link: ShortLink, variants: Vec<LinkVariant>, short_url: &str) -> LinkResponse {
    LinkResponse {
        id: link.id,
        code: link.code,
        short_url: short_url.to_string(),
        is_active: link.is_active,
        is_ab_test: link.is_ab_test,
        created_at: link.created_at,
        expires_at: link.expires_at,
        max_clicks: link.max_clicks,
        variants: variants
            .into_iter()
            .map(|v| VariantResponse {
                id: v.id,
                label: v.label,
                destination_url: v.destination_url,
                traffic_percentage: v.traffic_percentage,
            })
            .collect(),
    }
}

async fn generate_unique_code(state: &AppState) -> AppResult<String> {
    for _ in 0..10 {
        let code: String = rand::thread_rng()
            .sample_iter(&Alphanumeric)
            .take(8)
            .map(char::from)
            .collect();

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM short_links WHERE code = $1")
            .bind(&code)
            .fetch_one(&state.db)
            .await?;

        if count == 0 {
            return Ok(code);
        }
    }

    Err(AppError::Internal(anyhow::anyhow!(
        "Failed to generate unique code"
    )))
}
