use axum::{
    extract::State,
    http::{
        header::{COOKIE, SET_COOKIE},
        HeaderMap, HeaderValue, StatusCode,
    },
    Json,
};
use bcrypt::{hash, verify};
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use rand::Rng;
use sha2::{Digest, Sha256};
use std::time::Duration as StdDuration;
use uuid::Uuid;
use validator::Validate;

use super::dto::*;
use crate::{
    common::errors::{AppError, AppResult},
    infrastructure::{auth::jwt::generate_token, cache::cache_keys},
    models::{refresh_token::RefreshToken, user::User},
    AppState,
};

type HmacSha256 = Hmac<Sha256>;

const REFRESH_COOKIE_NAME: &str = "refresh_token";
const REFRESH_COOKIE_PATH: &str = "/api/auth";
const BCRYPT_COST: u32 = 12;
const MAX_OTP_ATTEMPTS: i32 = 3;

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterResponse {
    pub user_id: Uuid,
    pub message: String,
}

#[derive(Debug, serde::Serialize)]
pub struct ResendOtpResponse {
    pub success: bool,
    pub message: String,
}

struct IssuedSession {
    response: LoginResponse,
    refresh_token: String,
    refresh_expires_at: DateTime<Utc>,
}

// --------------------------------------------------
// Register
// POST /api/auth/register
// --------------------------------------------------

pub async fn register(
    State(state): State<AppState>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<RegisterResponse>)> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let username = req.username.trim().to_string();
    let email = normalize_email(&req.email);

    if username.len() < 3 || username.len() > 50 {
        return Err(AppError::BadRequest(
            "Username must be between 3 and 50 characters.".to_string(),
        ));
    }

    if req.password != req.confirm_password {
        return Err(AppError::BadRequest("Passwords do not match.".to_string()));
    }

    // BCrypt only supports passwords up to 72 bytes.
    if req.password.as_bytes().len() > 72 {
        return Err(AppError::BadRequest(
            "Password must not exceed 72 bytes.".to_string(),
        ));
    }

    let existing_user: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM users WHERE normalized_email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await?;

    if existing_user.is_some() {
        return Err(AppError::Conflict(
            "An account with this email already exists.".to_string(),
        ));
    }

    let password_hash =
        hash(&req.password, BCRYPT_COST).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

    let user_id = Uuid::new_v4();

    let mut tx = state.db.begin().await?;

    let insert_result = sqlx::query(
        r#"
        INSERT INTO users (
            id,
            username,
            email,
            normalized_email,
            password_hash,
            is_email_verified,
            created_at,
            updated_at
        )
        VALUES ($1, $2, $3, $4, $5, false, NOW(), NOW())
        "#,
    )
    .bind(user_id)
    .bind(&username)
    .bind(&email)
    .bind(&email)
    .bind(&password_hash)
    .execute(&mut *tx)
    .await;

    if let Err(error) = insert_result {
        if let sqlx::Error::Database(db_error) = &error {
            if db_error.code().as_deref() == Some("23505") {
                return Err(AppError::Conflict(
                    "An account with this email already exists.".to_string(),
                ));
            }
        }

        return Err(error.into());
    }

    // Send OTP before committing so failed email delivery rolls back user creation.
    if let Err(err) = send_otp_internal(&state, &email).await {
        let _ = tx.rollback().await;
        return Err(err);
    }

    tx.commit().await?;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            user_id,
            message: "Please check your email for the verification code.".to_string(),
        }),
    ))
}

// --------------------------------------------------
// Verify email
// POST /api/auth/verify-email
// --------------------------------------------------

pub async fn verify_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<VerifyEmailRequest>,
) -> AppResult<(StatusCode, HeaderMap, Json<LoginResponse>)> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let email = normalize_email(&req.email);
    validate_otp_or_fail(&state, &email, req.otp.trim()).await?;

    let user: Option<User> =
        sqlx::query_as("SELECT * FROM users WHERE normalized_email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await?;

    let mut user = user
        .ok_or_else(|| AppError::NotFound("No account was found for this email.".to_string()))?;

    if user.is_email_verified {
        return Err(AppError::BadRequest(
            "Email address is already verified.".to_string(),
        ));
    }

    let updated = sqlx::query(
        r#"
        UPDATE users
        SET is_email_verified = true,
            updated_at = NOW()
        WHERE id = $1
          AND is_email_verified = false
        "#,
    )
    .bind(user.id)
    .execute(&state.db)
    .await?;

    if updated.rows_affected() == 0 {
        return Err(AppError::BadRequest(
            "Email address is already verified.".to_string(),
        ));
    }

    user.is_email_verified = true;

    let ip_address = get_client_ip(&headers);
    let session = create_session(&state, &user, &ip_address).await?;

    let response_headers =
        create_refresh_cookie(&session.refresh_token, session.refresh_expires_at)?;

    Ok((StatusCode::OK, response_headers, Json(session.response)))
}

// --------------------------------------------------
// Resend OTP
// POST /api/auth/resend-otp
// --------------------------------------------------

pub async fn resend_otp(
    State(state): State<AppState>,
    Json(req): Json<ResendOtpRequest>,
) -> AppResult<Json<ResendOtpResponse>> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let email = normalize_email(&req.email);

    let user: Option<User> =
        sqlx::query_as("SELECT * FROM users WHERE normalized_email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await?;

    let user = user
        .ok_or_else(|| AppError::NotFound("No account was found for this email.".to_string()))?;

    if user.is_email_verified {
        return Err(AppError::BadRequest(
            "Email address is already verified.".to_string(),
        ));
    }

    let cooldown_key = cache_keys::otp_cooldown_key(&email);
    if let Some(remaining) = state.redis.ttl_seconds(&cooldown_key).await? {
        return Err(AppError::BadRequest(format!(
            "Please wait {} seconds before requesting another OTP.",
            remaining
        )));
    }

    let resends_key = cache_keys::otp_resends_key(&email);
    let resends = state.redis.increment(&resends_key).await?;
    if resends == 1 {
        state
            .redis
            .expire(&resends_key, StdDuration::from_secs(3600))
            .await?;
    }

    if resends > state.config.otp_max_resends_per_hour {
        return Err(AppError::RateLimitExceeded);
    }

    state
        .redis
        .set(
            &cooldown_key,
            &"1",
            StdDuration::from_secs(state.config.otp_resend_cooldown_seconds),
        )
        .await?;

    send_otp_internal(&state, &email).await?;

    Ok(Json(ResendOtpResponse {
        success: true,
        message: "A new verification code has been sent to your email address.".to_string(),
    }))
}

// --------------------------------------------------
// Login
// POST /api/auth/login
// --------------------------------------------------

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<(StatusCode, HeaderMap, Json<LoginResponse>)> {
    req.validate()
        .map_err(|e| AppError::BadRequest(e.to_string()))?;

    let email = normalize_email(&req.email);

    let user: Option<User> =
        sqlx::query_as("SELECT * FROM users WHERE normalized_email = $1 LIMIT 1")
            .bind(&email)
            .fetch_optional(&state.db)
            .await?;

    let user =
        user.ok_or_else(|| AppError::Unauthorized("Invalid email or password.".to_string()))?;

    if !user.is_email_verified {
        return Err(AppError::Forbidden(
            "Please verify your email before logging in.".to_string(),
        ));
    }

    let password_valid = verify(&req.password, &user.password_hash)
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;

    if !password_valid {
        return Err(AppError::Unauthorized(
            "Invalid email or password.".to_string(),
        ));
    }

    let ip_address = get_client_ip(&headers);
    let session = create_session(&state, &user, &ip_address).await?;

    let response_headers =
        create_refresh_cookie(&session.refresh_token, session.refresh_expires_at)?;

    Ok((StatusCode::OK, response_headers, Json(session.response)))
}

// --------------------------------------------------
// Refresh token
// POST /api/auth/refresh-token
// Reads refresh_token from HTTP-only cookie.
// --------------------------------------------------

pub async fn refresh_token(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<(StatusCode, HeaderMap, Json<LoginResponse>)> {
    let old_refresh_token = get_refresh_token_from_cookie(&headers)?;
    let old_token_hash = hash_refresh_token(&old_refresh_token);

    let old_token: Option<RefreshToken> = sqlx::query_as(
        r#"
        SELECT *
        FROM refresh_tokens
        WHERE token_hash = $1
          AND revoked_at_utc IS NULL
          AND expires_at_utc > NOW()
        LIMIT 1
        "#,
    )
    .bind(&old_token_hash)
    .fetch_optional(&state.db)
    .await?;

    let old_token = old_token
        .ok_or_else(|| AppError::Unauthorized("Invalid or expired refresh token.".to_string()))?;

    let user: Option<User> = sqlx::query_as("SELECT * FROM users WHERE id = $1 LIMIT 1")
        .bind(old_token.user_id)
        .fetch_optional(&state.db)
        .await?;

    let user = user.ok_or_else(|| AppError::Unauthorized("User not found.".to_string()))?;

    if !user.is_email_verified {
        return Err(AppError::Forbidden("Email not verified.".to_string()));
    }

    let new_access_token = generate_token(
        user.id,
        &user.email,
        user.is_email_verified,
        &state.config.jwt_secret,
        &state.config.jwt_issuer,
        &state.config.jwt_audience,
        state.config.jwt_expiry_minutes,
    )?;

    let new_refresh_token = generate_refresh_token();
    let new_refresh_hash = hash_refresh_token(&new_refresh_token);
    let ip_address = get_client_ip(&headers);

    let now = Utc::now();
    let refresh_expires_at = now + Duration::days(state.config.refresh_token_expiry_days);

    // Revoke the old token and insert the replacement atomically.
    let mut tx = state.db.begin().await?;

    let revoke_result = sqlx::query(
        r#"
        UPDATE refresh_tokens
        SET revoked_at_utc = NOW(),
            revoked_by_ip = $1,
            replaced_by_token_hash = $2
        WHERE id = $3
          AND revoked_at_utc IS NULL
          AND expires_at_utc > NOW()
        "#,
    )
    .bind(&ip_address)
    .bind(&new_refresh_hash)
    .bind(old_token.id)
    .execute(&mut *tx)
    .await?;

    if revoke_result.rows_affected() != 1 {
        tx.rollback().await?;

        return Err(AppError::Unauthorized(
            "Refresh token has already been used or expired.".to_string(),
        ));
    }

    sqlx::query(
        r#"
        INSERT INTO refresh_tokens (
            id,
            user_id,
            token_hash,
            expires_at_utc,
            created_by_ip,
            created_at
        )
        VALUES ($1, $2, $3, $4, $5, NOW())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(&new_refresh_hash)
    .bind(refresh_expires_at)
    .bind(&ip_address)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;

    let response = LoginResponse {
        access_token: new_access_token,
        access_token_expires_at_utc: now + Duration::minutes(state.config.jwt_expiry_minutes),
        user: UserInfo {
            id: user.id,
            name: user.username.clone(),
            email: user.email.clone(),
            is_email_verified: user.is_email_verified,
        },
    };

    let response_headers = create_refresh_cookie(&new_refresh_token, refresh_expires_at)?;

    Ok((StatusCode::OK, response_headers, Json(response)))
}

// --------------------------------------------------
// Logout
// POST /api/auth/logout
// Reads refresh_token from cookie and revokes it.
// --------------------------------------------------

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> AppResult<(StatusCode, HeaderMap)> {
    if let Ok(refresh_token) = get_refresh_token_from_cookie(&headers) {
        let token_hash = hash_refresh_token(&refresh_token);
        let ip_address = get_client_ip(&headers);

        sqlx::query(
            r#"
            UPDATE refresh_tokens
            SET revoked_at_utc = NOW(),
                revoked_by_ip = $1
            WHERE token_hash = $2
              AND revoked_at_utc IS NULL
            "#,
        )
        .bind(&ip_address)
        .bind(&token_hash)
        .execute(&state.db)
        .await?;
    }

    let mut response_headers = HeaderMap::new();

    let delete_cookie = format!(
        "{}=; HttpOnly; Secure; SameSite=Strict; Path={}; Max-Age=0",
        REFRESH_COOKIE_NAME, REFRESH_COOKIE_PATH
    );

    response_headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&delete_cookie)
            .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?,
    );

    Ok((StatusCode::NO_CONTENT, response_headers))
}

// --------------------------------------------------
// Shared session creation
// --------------------------------------------------

async fn create_session(
    state: &AppState,
    user: &User,
    ip_address: &str,
) -> AppResult<IssuedSession> {
    let now = Utc::now();

    let access_token = generate_token(
        user.id,
        &user.email,
        user.is_email_verified,
        &state.config.jwt_secret,
        &state.config.jwt_issuer,
        &state.config.jwt_audience,
        state.config.jwt_expiry_minutes,
    )?;

    let refresh_token = generate_refresh_token();
    let refresh_token_hash = hash_refresh_token(&refresh_token);

    let refresh_expires_at = now + Duration::days(state.config.refresh_token_expiry_days);

    sqlx::query(
        r#"
        INSERT INTO refresh_tokens (
            id,
            user_id,
            token_hash,
            expires_at_utc,
            created_by_ip,
            created_at
        )
        VALUES ($1, $2, $3, $4, $5, NOW())
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(&refresh_token_hash)
    .bind(refresh_expires_at)
    .bind(ip_address)
    .execute(&state.db)
    .await?;

    Ok(IssuedSession {
        response: LoginResponse {
            access_token,
            access_token_expires_at_utc: now + Duration::minutes(state.config.jwt_expiry_minutes),
            user: UserInfo {
                id: user.id,
                name: user.username.clone(),
                email: user.email.clone(),
                is_email_verified: user.is_email_verified,
            },
        },
        refresh_token,
        refresh_expires_at,
    })
}

// --------------------------------------------------
// OTP generation, hashing, and verification
// --------------------------------------------------

async fn send_otp_internal(state: &AppState, email: &str) -> AppResult<()> {
    let otp: String = (0..6)
        .map(|_| rand::thread_rng().gen_range(0..10).to_string())
        .collect();

    let otp_hash = compute_otp_hmac(&state.config.otp_secret, &otp)?;
    let stored = format!("{}:0", otp_hash);
    let otp_key = cache_keys::otp_key(email);

    state
        .redis
        .set(
            &otp_key,
            &stored,
            StdDuration::from_secs(state.config.otp_expiry_seconds),
        )
        .await?;

    state.ses.send_otp(email, &otp).await?;

    Ok(())
}

async fn validate_otp_or_fail(state: &AppState, email: &str, provided_otp: &str) -> AppResult<()> {
    let otp_key = cache_keys::otp_key(email);
    let stored: Option<String> = state.redis.get(&otp_key).await?;

    let stored = stored.ok_or_else(|| AppError::BadRequest("OTP expired or not found.".to_string()))?;

    let Some((stored_hash, attempts_str)) = stored.split_once(':') else {
        let _ = state.redis.delete(&otp_key).await;
        return Err(AppError::BadRequest("Invalid OTP data.".to_string()));
    };

    let Ok(attempts) = attempts_str.parse::<i32>() else {
        let _ = state.redis.delete(&otp_key).await;
        return Err(AppError::BadRequest("Invalid OTP data.".to_string()));
    };

    if attempts >= MAX_OTP_ATTEMPTS {
        let _ = state.redis.delete(&otp_key).await;
        return Err(AppError::BadRequest(
            "Maximum OTP attempts exceeded. Please request a new OTP.".to_string(),
        ));
    }

    if verify_otp_hmac(&state.config.otp_secret, provided_otp, stored_hash)? {
        state.redis.delete(&otp_key).await?;
        return Ok(());
    }

    let next_attempts = attempts + 1;
    if next_attempts >= MAX_OTP_ATTEMPTS {
        state.redis.delete(&otp_key).await?;
        return Err(AppError::BadRequest(
            "Maximum OTP attempts exceeded. Please request a new OTP.".to_string(),
        ));
    }

    let remaining_ttl = state.redis.ttl_seconds(&otp_key).await?;
    let Some(ttl_secs) = remaining_ttl else {
        return Err(AppError::BadRequest("OTP expired or not found.".to_string()));
    };

    state
        .redis
        .set(
            &otp_key,
            &format!("{}:{}", stored_hash, next_attempts),
            StdDuration::from_secs(ttl_secs as u64),
        )
        .await?;

    let remaining = MAX_OTP_ATTEMPTS - next_attempts;
    Err(AppError::BadRequest(format!(
        "Invalid OTP. {} attempt(s) remaining.",
        remaining
    )))
}

fn compute_otp_hmac(secret: &str, otp: &str) -> AppResult<String> {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
    mac.update(otp.as_bytes());
    Ok(hex::encode(mac.finalize().into_bytes()))
}

fn verify_otp_hmac(secret: &str, otp: &str, stored_hex: &str) -> AppResult<bool> {
    let Ok(expected_bytes) = hex::decode(stored_hex) else {
        return Ok(false);
    };
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes())
        .map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?;
    mac.update(otp.as_bytes());
    Ok(mac.verify_slice(&expected_bytes).is_ok())
}

// --------------------------------------------------
// Refresh token helpers
// --------------------------------------------------

fn generate_refresh_token() -> String {
    let bytes: [u8; 32] = rand::thread_rng().gen();
    hex::encode(bytes)
}

fn hash_refresh_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    hex::encode(digest)
}

// --------------------------------------------------
// Cookie helpers
// --------------------------------------------------

fn get_refresh_token_from_cookie(headers: &HeaderMap) -> AppResult<String> {
    let cookie_header = headers
        .get(COOKIE)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Refresh token is missing.".to_string()))?;

    for cookie in cookie_header.split(';') {
        let Some((name, value)) = cookie.trim().split_once('=') else {
            continue;
        };

        if name.trim() == REFRESH_COOKIE_NAME {
            let value = value.trim();

            if !value.is_empty() {
                return Ok(value.to_string());
            }
        }
    }

    Err(AppError::Unauthorized(
        "Refresh token is missing.".to_string(),
    ))
}

fn create_refresh_cookie(refresh_token: &str, expires_at: DateTime<Utc>) -> AppResult<HeaderMap> {
    let max_age = (expires_at - Utc::now()).num_seconds().max(0);

    let cookie = format!(
        "{}={}; HttpOnly; Secure; SameSite=Strict; Path={}; Max-Age={}",
        REFRESH_COOKIE_NAME, refresh_token, REFRESH_COOKIE_PATH, max_age
    );

    let mut headers = HeaderMap::new();

    headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).map_err(|e| AppError::Internal(anyhow::anyhow!(e)))?,
    );

    Ok(headers)
}

// --------------------------------------------------
// Request helpers
// --------------------------------------------------

fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

fn get_client_ip(headers: &HeaderMap) -> String {
    // Use X-Forwarded-For only when your reverse proxy is trusted
    // and configured to overwrite this header.
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(',').next())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("");

    ip.chars().take(45).collect()
}