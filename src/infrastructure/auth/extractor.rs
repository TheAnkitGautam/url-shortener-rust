use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{request::Parts, HeaderMap},
};
use uuid::Uuid;

use crate::{
    common::errors::AppError,
    infrastructure::auth::jwt::{validate_token, Claims},
    AppState,
};

pub struct AuthUser(pub Claims);

#[async_trait]
impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(&parts.headers)?;
        let claims = validate_token(
            &token,
            &state.config.jwt_secret,
            &state.config.jwt_issuer,
            &state.config.jwt_audience,
        )?;
        Ok(AuthUser(claims))
    }
}

fn extract_bearer_token(headers: &HeaderMap) -> Result<String, AppError> {
    let auth_header = headers
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".to_string()))?;

    auth_header
        .strip_prefix("Bearer ")
        .map(|t| t.to_string())
        .ok_or_else(|| AppError::Unauthorized("Invalid Authorization header format".to_string()))
}

impl AuthUser {
    #[allow(dead_code)]
    pub fn user_id(&self) -> Uuid {
        Uuid::parse_str(&self.0.sub).unwrap()
    }
}