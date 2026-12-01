use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

pub enum AuthError {
    BadRequest(&'static str),
    Internal,
}

impl IntoResponse for AuthError {
    fn into_response(self) -> Response {
        let (status, msg) = match self {
            AuthError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AuthError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "Erreur interne"),
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

impl From<mongodb::error::Error> for AuthError {
    fn from(e: mongodb::error::Error) -> Self { eprintln!("MongoDB : {e}"); AuthError::Internal }
}
impl From<reqwest::Error> for AuthError {
    fn from(e: reqwest::Error) -> Self { eprintln!("Google : {e}"); AuthError::Internal }
}
impl From<jsonwebtoken::errors::Error> for AuthError {
    fn from(e: jsonwebtoken::errors::Error) -> Self { eprintln!("JWT : {e}"); AuthError::Internal }
}