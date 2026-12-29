use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{IntoResponse, Redirect, Response},
};
use chrono::Utc;
use rand::Rng;
use std::time::Duration;
use uuid::Uuid;

use crate::{
    common::errors::{AppError, AppResult},
    infrastructure::{
        cache::{
            cache_keys,
            cached_link::{CachedLink, CachedVariant},
        },
        sqs::messages::ClickMessage,
    },
    models::{link_variant::LinkVariant, short_link::ShortLink},
    AppState,
};

pub async fn redirect(
    State(state): State<AppState>,
    Path(code): Path<String>,
    headers: HeaderMap,
    peer: Option<axum::Extension<axum::extract::ConnectInfo<std::net::SocketAddr>>>,
) -> AppResult<Response> {
    let cached: Option<CachedLink> = if state.config.use_redirect_cache {
        state.redis.get(&cache_keys::redirect_key(&code)).await?
    } else {
        None
    };

    let cached = match cached {
        Some(c) => c,
        None => hydrate_from_db(&state, &code).await?,
    };

    if !cached.is_active {
        return Err(AppError::NotFound("Link not found".to_string()));
    }

    if let Some(exp) = cached.expires_at {
        if Utc::now() > exp {
            return Ok(gone_response(&headers, "This link has expired"));
        }
    }

    if cached.variants.is_empty() {
        return Err(AppError::Internal(anyhow::anyhow!("No variants on link")));
    }
    if state.config.use_click_counters {
        let key = cache_keys::clicks_key(&code);
        let initial = state
            .redis
            .reserve_click(&key, -1, cached.max_clicks)
            .await?;
        let allowed = if initial == -1 {
            let baseline = sqlx::query_scalar::<_, i64>(
                "SELECT COUNT(*) FROM click_events WHERE short_link_id = $1",
            )
            .bind(cached.id)
            .fetch_one(&state.db)
            .await?;
            state
                .redis
                .reserve_click(&key, baseline, cached.max_clicks)
                .await?
        } else {
            initial
        };
        if allowed == 0 {
            return Ok(gone_response(
                &headers,
                "This link has reached its click limit",
            ));
        }
    }

    let (variant_id, destination_url) = if cached.is_ab_test && cached.variants.len() > 1 {
        pick_variant(&cached.variants)
    } else {
        (
            cached.variants[0].id,
            cached.variants[0].destination_url.clone(),
        )
    };

    let ip: String = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .or_else(|| {
            headers
                .get("x-real-ip")
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|v| !v.is_empty())
        })
        .map(|value| value.chars().take(45).collect())
        .unwrap_or_else(|| {
            peer.map(|info| info.0 .0.ip().to_string())
                .unwrap_or_default()
        });
    let user_agent = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let referer = headers
        .get("referer")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let click_msg = ClickMessage {
        short_link_id: cached.id,
        variant_id: Some(variant_id),
        clicked_at: Utc::now(),
        ip_address: ip,
        user_agent,
        referer,
    };

    let sqs = state.sqs.clone();
    tokio::spawn(async move {
        if let Err(e) = sqs.enqueue(&click_msg).await {
            tracing::warn!("Failed to enqueue click event: {:?}", e);
        }
    });

    Ok(Redirect::temporary(&destination_url).into_response())
}

async fn hydrate_from_db(state: &AppState, code: &str) -> AppResult<CachedLink> {
    let link: Option<ShortLink> = sqlx::query_as("SELECT * FROM short_links WHERE code = $1")
        .bind(code)
        .fetch_optional(&state.db)
        .await?;

    let link = link.ok_or_else(|| AppError::NotFound("Link not found".to_string()))?;

    let variants: Vec<LinkVariant> =
        sqlx::query_as("SELECT * FROM link_variants WHERE short_link_id = $1")
            .bind(link.id)
            .fetch_all(&state.db)
            .await?;

    let cached = CachedLink {
        id: link.id,
        code: link.code.clone(),
        is_active: link.is_active,
        is_ab_test: link.is_ab_test,
        expires_at: link.expires_at,
        max_clicks: link.max_clicks,
        variants: variants
            .into_iter()
            .map(|v| CachedVariant {
                id: v.id,
                label: v.label,
                destination_url: v.destination_url,
                traffic_percentage: v.traffic_percentage,
            })
            .collect(),
    };

    if state.config.use_redirect_cache {
        state
            .redis
            .set(
                &cache_keys::redirect_key(code),
                &cached,
                Duration::from_secs(3600),
            )
            .await?;
    }

    Ok(cached)
}

fn pick_variant(variants: &[CachedVariant]) -> (Uuid, String) {
    let roll = rand::thread_rng().gen_range(1..=100);
    let mut cumulative = 0;
    for v in variants {
        cumulative += v.traffic_percentage;
        if roll <= cumulative {
            return (v.id, v.destination_url.clone());
        }
    }
    let last = &variants[variants.len() - 1];
    (last.id, last.destination_url.clone())
}

fn gone_response(headers: &HeaderMap, message: &'static str) -> Response {
    let wants_html = headers
        .get(axum::http::header::ACCEPT)
        .and_then(|v| v.to_str().ok())
        .map_or(false, |v| {
            v.split(',')
                .any(|part| part.trim().starts_with("text/html"))
        });
    if !wants_html {
        return AppError::Gone(message.to_owned()).into_response();
    }
    let body = format!("<!doctype html><html lang='en'><head><meta charset='utf-8'><meta name='viewport' content='width=device-width, initial-scale=1'><title>Link unavailable</title></head><body style='font-family:system-ui,sans-serif;background:#f5f7fb;color:#1f2937;margin:0;display:grid;place-items:center;min-height:100vh'><main style='background:white;padding:2rem;border-radius:1rem;box-shadow:0 1px 12px #0002;max-width:32rem;margin:1rem'><h1>Link unavailable</h1><p>{message}</p></main></body></html>");
    (
        axum::http::StatusCode::GONE,
        [
            (axum::http::header::CACHE_CONTROL, "no-store"),
            (axum::http::header::VARY, "Accept"),
        ],
        axum::response::Html(body),
    )
        .into_response()
}
