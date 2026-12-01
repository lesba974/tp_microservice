use axum::{
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use jsonwebtoken::{decode, Algorithm, Validation};

use crate::error::{AppError, Result};
use crate::models::Claims;
use crate::AppState;

pub struct AuthUser {
    pub id: String,
    pub role: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|h| h.to_str().ok())
            .and_then(|h| h.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let data = decode::<Claims>(token, &state.jwt_key, &Validation::new(Algorithm::RS256))
            .map_err(|_| AppError::Unauthorized)?;

        Ok(AuthUser { id: data.claims.sub, role: data.claims.role })
    }
}