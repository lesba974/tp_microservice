use std::time::{SystemTime, UNIX_EPOCH};

use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Redirect,
    Json,
};
use jsonwebtoken::{encode, Algorithm, Header};
use mongodb::{bson::doc, options::ReturnDocument};
use uuid::Uuid;

use crate::error::AuthError;
use crate::models::*;
use crate::state::AppState;

#[derive(serde::Deserialize)]
pub struct DevLogin {
    #[serde(rename = "as")]
    r#as: String,
    role: Option<String>,
}

pub async fn dev_login(
    State(state): State<AppState>,
    Query(q): Query<DevLogin>,
) -> Result<Json<TokenResponse>, StatusCode> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .as_secs() as usize;

    let claims = Claims {
        sub: q.r#as,
        role: q.role.unwrap_or_else(|| "user".to_string()),
        exp: now + 3600,
    };

    let token = encode(&Header::new(Algorithm::RS256), &claims, &state.key)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(TokenResponse { token }))
}

pub async fn login(State(s): State<AppState>) -> Result<Redirect, AuthError> {
    let state = Uuid::new_v4().to_string();
    s.states.lock().map_err(|_| AuthError::Internal)?.insert(state.clone());

    let url = reqwest::Url::parse_with_params(
        "https://accounts.google.com/o/oauth2/v2/auth",
        &[
            ("client_id", s.config.client_id.as_str()),
            ("redirect_uri", s.config.redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("state", state.as_str()),
        ],
    )
    .map_err(|_| AuthError::Internal)?;

    Ok(Redirect::to(url.as_str()))
}

pub async fn callback(
    State(s): State<AppState>,
    Query(p): Query<CallbackParams>,
) -> Result<Json<TokenResponse>, AuthError> {
    if p.error.is_some() {
        return Err(AuthError::BadRequest("Connexion refusée par l'utilisateur"));
    }
    let code = p.code.ok_or(AuthError::BadRequest("Paramètre code manquant"))?;
    let state = p.state.ok_or(AuthError::BadRequest("Paramètre state manquant"))?;

    let known = s.states.lock().map_err(|_| AuthError::Internal)?.remove(&state);
    if !known {
        return Err(AuthError::BadRequest("State invalide"));
    }

    let tok: GoogleToken = s
        .http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", s.config.client_id.as_str()),
            ("client_secret", s.config.client_secret.as_str()),
            ("redirect_uri", s.config.redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send().await?
        .error_for_status()?
        .json().await?;

    let g: GoogleUser = s
        .http
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(&tok.access_token)
        .send().await?
        .error_for_status()?
        .json().await?;

    if !g.email_verified {
        return Err(AuthError::BadRequest("Email Google non vérifié"));
    }

    let user = s
        .users
        .find_one_and_update(
            doc! { "google_sub": g.sub.as_str() },
            doc! {
                "$set": { "email": g.email.as_str(), "name": g.name.clone().unwrap_or_default() },
                "$setOnInsert": { "role": "user" },
            },
        )
        .upsert(true)
        .return_document(ReturnDocument::After)
        .await?
        .ok_or(AuthError::Internal)?;

    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AuthError::Internal)?
        .as_secs() as usize;

    let claims = Claims { sub: user.id.to_hex(), role: user.role, exp: now + 3600 };
    let token = encode(&Header::new(Algorithm::RS256), &claims, &s.key)?;

    Ok(Json(TokenResponse { token }))
}